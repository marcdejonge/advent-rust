use advent_lib::{parsing::*, *};

#[parse_from((
    delimited("Seed: ", parser_to_string(take_while(AsChar::is_alpha)), newline),
    delimited("Password start: ", map(u32, |nr| nr as usize), newline),
    delimited("Password length: ", map(u32, |nr| nr as usize), newline)
))]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl Input {
    fn calculate_back(&self, ix: usize) -> char {
        if ix <= self.seed.len() {
            self.seed.chars().nth(ix - 1).unwrap()
        } else {
            // ix is coming from the triangle number added to the seed
            // len after n steps = seed.len + n*(n+1)/2
            let mut step = ((ix - self.seed.len()) * 2).isqrt();
            let mut size = self.seed.len() + step * (step + 1) / 2;
            while ix > size {
                step += 1;
                size = self.seed.len() + step * (step + 1) / 2;
            }

            self.calculate_back(step + (size - ix))
        }
    }
}

fn calculate_part1(input: &Input) -> String {
    (input.start..).take(input.length).map(|ix| input.calculate_back(ix)).collect()
}

fn calculate_part2(input: &Input) -> String {
    (input.start + 100000000000000..)
        .take(input.length)
        .map(|ix| input.calculate_back(ix))
        .collect()
}

day_main!(Input);

day_test!( 8, example => "dceacbed", "edebcaac" );
day_test!( 8 => "sjgdckfjgdpsdcsj", "" );
