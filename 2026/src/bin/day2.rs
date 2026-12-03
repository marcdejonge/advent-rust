use advent_lib::*;

#[parse_from(many1(map(one_of("roygbv"), |c| {
    match c {
        'r' => 6u8,
        'o' => 1u8,
        'y' => 2u8,
        'g' => 3u8,
        'b' => 4u8,
        'v' => 5u8,
        _ => unreachable!(),
    }
})))]
struct Input(Vec<u8>);

fn calculate_part1(input: &[Input]) -> usize {
    input
        .iter()
        .map(|input| {
            input.0.iter().fold(0, |current, color| {
                current + ((*color as usize) + 5 - (current % 6)) % 6 + 1
            })
        })
        .sum()
}

fn calculate_part2(input: &[Input]) -> usize {
    input
        .iter()
        .map(|input| 6 * (input.0.len() - 1) + (*input.0.iter().min().unwrap() as usize))
        .sum()
}

day_main!(Vec<Input>);

day_test!( 2, example1 => 11 );
day_test!( 2, example2 => 30 );
day_test!( 2, example3 => 35 );
day_test!( 2, example4 => 16, 32 );
day_test!( 2, example5 => 21, 33 );
day_test!( 2, example6 => 37, 55 );
day_test!( 2, example7 => 23, 103 );
day_test!( 2 => 3559, 5833 );
