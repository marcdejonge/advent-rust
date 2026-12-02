use advent_lib::{builder::with_default, iter_utils::IteratorUtils, *};

#[parse_from(many1(()))]
struct Input(Vec<Color>);

#[repr(u8)]
#[derive(FromRepr, Debug, Hash, Eq, PartialEq, Clone, Copy)]
enum Color {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
}

fn calculate_part1(input: &Input) -> usize {
    with_default(|position| {
        for color in &input.0 {
            let color_pos = match color {
                Color::Red => 0,
                Color::Orange => 1,
                Color::Yellow => 2,
                Color::Green => 3,
                Color::Blue => 4,
                Color::Violet => 5,
            };
            let rel_pos = *position % 6;
            if color_pos > rel_pos {
                *position += color_pos - rel_pos;
            } else {
                *position += color_pos + 6 - rel_pos;
            }
        }
    })
}

fn calculate_part2(input: &Input) -> usize {
    let counts = input.0.iter().counts_fx();
    let mut steps = 0;
    let mut stepback = 0;
    for color in [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ] {
        if let Some(c) = counts.get(&color) {
            steps += 6 * c - stepback;
            stepback = 1;
        } else {
            stepback += 1;
        }
    }
    steps
}

day_main!(Input);

day_test!( 2, example1 => 11 );
day_test!( 2, example2 => 30 );
day_test!( 2, example3 => 35 );
day_test!( 2, example4 => 16, 32 );
day_test!( 2, example5 => 21, 33 );
day_test!( 2, example6 => 37, 55 );
day_test!( 2, example7 => 23, 103 );
day_test!( 2 => 3559, 5833 );
