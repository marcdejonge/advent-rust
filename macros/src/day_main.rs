use proc_macro2::TokenStream;
use syn::*;

pub struct DayMainArgs(syn::Type, u32);

impl parse::Parse for DayMainArgs {
    fn parse(input: parse::ParseStream<'_>) -> syn::Result<Self> {
        let parsed_type = input.parse()?;
        let day = if let Ok(literal) = input.parse::<LitInt>() {
            literal.base10_parse::<u32>()?
        } else {
            2
        };
        Ok(Self(parsed_type, day))
    }
}

pub fn generate_from(args: DayMainArgs) -> Result<TokenStream> {
    let DayMainArgs(parsed_type, days) = args;

    let functions: Vec<_> = (1..=days)
        .into_iter()
        .map(|nr| {
            (
                format!("Part {}", nr),
                parse_str::<Path>(&format!("crate::calculate_part{}", nr)).unwrap(),
            )
        })
        .collect();

    let benchmarks = functions.iter().map(|(name, f)| {
        quote! {
            advent_lib::day::day_benchmark(#name, ||{ #f(&input); });
        }
    });

    let runs = functions.iter().map(|(name, f)| {
        quote! {{
            let start = std::time::Instant::now();
            let output = #f(&input);
            println!(
                " ├── {} calculated \x1b[3min {}µs\x1b[0m: \x1b[1m{}\x1b[0m",
                #name,
                advent_lib::day::format_time(start),
                output
            );
        }}
    });

    Ok(quote! {
        type ParsedInput = #parsed_type;

        fn main() {
            let args: advent_lib::day::ProgramArguments = advent_lib::ClapParse::parse();

            let before = std::time::Instant::now();
            let input: ParsedInput = advent_lib::day::parse_input(args.input.as_ref());

            if args.benchmark {
                #(#benchmarks)*
                println!( " └── done benchmarking" );
            } else {
                #(#runs)*
                println!(
                    " └── Total time: \x1b[3m{}µs\x1b[0m",
                    advent_lib::day::format_time(before)
                );
            }

            println!();
        }
    })
}
