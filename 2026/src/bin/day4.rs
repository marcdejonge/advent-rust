use advent_lib::*;
use rayon::prelude::*;

#[repr(u8)]
#[derive(FromRepr, Clone, Copy, PartialEq, Debug)]
enum Color {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
    Unknown = b'?',
}

#[parse_from(many1(()))]
struct Line(Vec<Color>);

fn find_biggest_match(line: &[Color]) -> usize {
    (1..=line.len())
        .into_par_iter()
        .find_first(|&length| does_length_match(&line, length))
        .unwrap()
}

fn does_length_match(line: &[Color], length: usize) -> bool {
    (0..length).all(|start_ix| {
        let mut found = Color::Unknown;
        line.iter().skip(start_ix).step_by(length).all(|&line_color| {
            if line_color == Color::Unknown || line_color == found {
                true
            } else if found == Color::Unknown {
                found = line_color;
                true
            } else {
                false
            }
        })
    })
}

fn calculate_part1(input: &[Line]) -> usize {
    input.iter().map(|line| find_biggest_match(&line.0)).sum()
}

fn calculate_part2(input: &[Line]) -> usize {
    let line: Vec<Color> = input.iter().flat_map(|line| &line.0).copied().collect();
    find_biggest_match(&line)
}

day_main!(Vec<Line>);

day_test!( 4, example1 => 16, 29 );
day_test!( 4, example2 => 31, 16 );
day_test!( 4 => 7947, 1759 );
