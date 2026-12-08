use advent_lib::{parsing::*, *};

#[parse_from((
    delimited("Seed: ", parser_to_string(take_while(AsChar::is_alpha)), newline),
    delimited("Password start: ", map(u32, |nr| nr as usize), newline),
    preceded("Password length: ", map(u32, |nr| nr as usize))
))]
struct Input {
    seed: String,
    start: usize,
    len: usize,
}

impl Input {
    fn calc(&self, ix: usize) -> char {
        if ix <= self.seed.len() {
            self.seed.chars().nth(ix - 1).unwrap()
        } else {
            // len after n steps = seed.len + n*(n+1)/2 (Triangle number sequence)
            let mut step = ((ix - self.seed.len()) * 2).isqrt();
            let mut size = self.seed.len() + step * (step + 1) / 2;
            // This backwards calculation is approximate, we might undershoot by 1
            if ix > size {
                step += 1;
                size += step;
            }

            self.calc(step + (size - ix))
        }
    }
}

fn calculate_part1(input: &Input) -> String {
    (input.start..).take(input.len).map(|ix| input.calc(ix)).collect()
}

fn calculate_part2(input: &Input) -> String {
    const ADD: usize = 100000000000000;
    (input.start + ADD..).take(input.len).map(|ix| input.calc(ix)).collect()
}

day_main!(Input);

day_test!( 8, example => "dceacbed", "edebcaac" );
day_test!( 8 => "sjgdckfjgdpsdcsj", "psgcdpskfjjscdps" );
