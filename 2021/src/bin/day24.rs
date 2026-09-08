use advent_lib::*;

#[derive(Debug, Clone)]
#[parse_from]
enum Instruction {
    #[format(preceded("inp ", {}))]
    Input(Variable),
    #[format(preceded("add ", separated_pair({}, space1, {})))]
    Add(Variable, Number),
    #[format(preceded("mul ", separated_pair({}, space1, {})))]
    Mul(Variable, Number),
    #[format(preceded("div ", separated_pair({}, space1, {})))]
    Div(Variable, Number),
    #[format(preceded("mod ", separated_pair({}, space1, {})))]
    Mod(Variable, Number),
    #[format(preceded("eql ", separated_pair({}, space1, {})))]
    Eql(Variable, Number),
}

#[derive(Debug, Clone, Copy)]
#[parse_from]
enum Variable {
    #[format("w")]
    W,
    #[format("x")]
    X,
    #[format("y")]
    Y,
    #[format("z")]
    Z,
}

#[derive(Debug, Clone, Copy)]
#[parse_from]
enum Number {
    #[format({})]
    Int(i64),
    #[format({})]
    Var(Variable),
}

mod compiler {
    use super::{Instruction, Instruction::*, Number, Variable};
    use cranelift::codegen::{ir::types::I64, ir::*, settings::Flags};
    use cranelift::frontend::Variable as CodeVar;
    use cranelift::prelude::*;
    use cranelift_jit::*;
    use cranelift_module::{Linkage::Export, Module, default_libcall_names};

    pub type FunctionBlock = fn(i64, i64) -> i64;
    type BuildFunc = fn(&mut FunctionBuilder, Value, Value) -> Value;

    pub struct Compiler(JITModule);

    impl Default for Compiler {
        fn default() -> Self {
            let mut flag_builder = cranelift::codegen::settings::builder();
            flag_builder.set("use_colocated_libcalls", "false").unwrap();
            flag_builder.set("is_pic", "false").unwrap();
            let isa_builder = cranelift_native::builder()
                .unwrap_or_else(|msg| panic!("host machine is not supported: {}", msg));
            let isa = isa_builder.finish(Flags::new(flag_builder)).unwrap();
            let builder = JITBuilder::with_isa(isa, default_libcall_names());

            Compiler(JITModule::new(builder))
        }
    }

    impl Compiler {
        pub fn compile(&mut self, name: &str, instructions: &[Instruction]) -> FunctionBlock {
            let mut builder_ctx = FunctionBuilderContext::default();
            let mut ctx = self.0.make_context();

            let mut fg = FunctionGenerator::new(&mut ctx.func, &mut builder_ctx);
            fg.read_param(Variable::W, 0);
            fg.read_param(Variable::Z, 1);

            for instruction in instructions {
                match instruction {
                    Input(_) => {}
                    Add(var, nr) => fg.compile_expr(var, nr, |b, l, r| b.ins().iadd(l, r)),
                    Mul(var, nr) => fg.compile_expr(var, nr, |b, l, r| b.ins().imul(l, r)),
                    Div(var, nr) => fg.compile_expr(var, nr, |b, l, r| b.ins().sdiv(l, r)),
                    Mod(var, nr) => fg.compile_expr(var, nr, |b, l, r| b.ins().srem(l, r)),
                    Eql(var, nr) => {
                        fg.compile_expr(var, nr, |b, left, right| {
                            let bool = b.ins().icmp(IntCC::Equal, left, right);
                            b.ins().sextend(I64, bool)
                        });
                    }
                }
            }

            fg.finalize(Variable::Z, self.0.target_config());

            let signature = &ctx.func.signature;
            let id = self.0.declare_function(name, Export, signature).unwrap();
            self.0.define_function(id, &mut ctx).unwrap();
            self.0.finalize_definitions().unwrap();
            let pointer = self.0.get_finalized_function(id);
            ctx.clear();

            unsafe { std::mem::transmute::<*const u8, fn(i64, i64) -> i64>(pointer) }
        }
    }

    struct FunctionGenerator<'a> {
        builder: cranelift::frontend::FunctionBuilder<'a>,
        vars: [CodeVar; 4],
        main_block: cranelift::codegen::ir::Block,
    }

    impl<'a> FunctionGenerator<'a> {
        fn new(func: &'a mut Function, builder_ctx: &'a mut FunctionBuilderContext) -> Self {
            func.signature.params.push(AbiParam::new(I64));
            func.signature.params.push(AbiParam::new(I64));
            func.signature.returns.push(AbiParam::new(I64));

            let mut builder = FunctionBuilder::new(func, builder_ctx);
            let vars: [CodeVar; 4] = std::array::from_fn(|_| builder.declare_var(I64));

            let main_block = builder.create_block();
            builder.append_block_params_for_function_params(main_block);
            builder.switch_to_block(main_block);
            builder.seal_block(main_block);

            Self {
                builder,
                vars,
                main_block,
            }
        }

        fn finalize(mut self, var: Variable, tc: isa::TargetFrontendConfig) {
            let result = self.get_var(var);
            self.builder.ins().return_(&[result]);
            self.builder.finalize(tc);
        }

        fn var(&self, var: Variable) -> CodeVar {
            match var {
                Variable::W => self.vars[0],
                Variable::X => self.vars[1],
                Variable::Y => self.vars[2],
                Variable::Z => self.vars[3],
            }
        }

        fn set_var(&mut self, var: Variable, val: Value) {
            self.builder.def_var(self.var(var), val);
        }

        fn get_var(&mut self, var: Variable) -> Value {
            self.builder.use_var(self.var(var))
        }

        fn get_nr(&mut self, nr: Number) -> Value {
            match nr {
                Number::Int(val) => self.builder.ins().iconst(I64, val),
                Number::Var(var) => self.get_var(var),
            }
        }

        fn read_param(&mut self, var: Variable, index: usize) {
            self.set_var(var, self.builder.block_params(self.main_block)[index]);
        }

        fn compile_expr(&mut self, var: &Variable, nr: &Number, func: BuildFunc) {
            let left = self.get_var(*var);
            let right = self.get_nr(*nr);
            let result = func(&mut self.builder, left, right);
            self.set_var(*var, result);
        }
    }
}

#[derive(Clone)]
struct ModelNumberFinder {
    functions: Vec<compiler::FunctionBlock>,
    already_failed: fxhash::FxHashSet<(usize, i64)>,
}

impl ModelNumberFinder {
    fn new(instructions: &[Instruction]) -> ModelNumberFinder {
        let blocks: Vec<std::rc::Rc<[Instruction]>> = instructions
            .split(|instr| matches!(instr, Instruction::Input(Variable::W)))
            .filter(|instructions| !instructions.is_empty())
            .map(|block| block.to_vec().into())
            .collect();

        let mut jit = compiler::Compiler::default();
        let functions = blocks
            .iter()
            .enumerate()
            .map(|(ix, block)| jit.compile(&format!("block_{ix}"), block))
            .collect();

        Self {
            functions,
            already_failed: Default::default(),
        }
    }

    fn find(&mut self, ws: &[i64]) -> u64 {
        self.find_recur(0, 0, ws, 0).unwrap()
    }

    fn find_recur(&mut self, accum: u64, z: i64, ws: &[i64], depth: usize) -> Option<u64> {
        let Some(&function) = self.functions.get(depth) else {
            return Some(accum).take_if(|_| z == 0);
        };
        if self.already_failed.contains(&(depth, z)) {
            return None;
        }

        ws.iter()
            .flat_map(|&w| self.find_recur(accum * 10 + (w as u64), function(w, z), ws, depth + 1))
            .next()
            .or_else(|| {
                self.already_failed.insert((depth, z));
                None
            })
    }
}

fn calculate_part1(input: &[Instruction]) -> u64 {
    ModelNumberFinder::new(input).find(&[9, 8, 7, 6, 5, 4, 3, 2, 1])
}

fn calculate_part2(input: &[Instruction]) -> u64 {
    ModelNumberFinder::new(input).find(&[1, 2, 3, 4, 5, 6, 7, 8, 9])
}

day_main!(Vec<Instruction>);

day_test!( 24 => 91398299697996, 41171183141291 );
