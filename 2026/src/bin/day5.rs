use advent_lib::{builder::*, *};
use bit_set::BitSet;

pub fn single_digit<I: nom::AsBytes + nom::Input, E: nom::error::ParseError<I>>()
-> impl nom::Parser<I, Output = u32, Error = E> {
    nom::combinator::map(
        advent_lib::parsing::single_match(|b| b.is_ascii_digit()),
        |b| (b - b'0') as u32,
    )
}

#[parse_from]
#[derive(Debug, Clone, Copy)]
enum Action {
    #[format(delimited("[", separated_pair(single_digit(), "->", single_digit()), "]"))]
    Replace(u32, u32),
    #[format(delimited("[", single_digit(), "]"))]
    AddDigit(u32),
    #[format(delimited("[*", (), "]"))]
    Multiply(u32),
    #[format(delimited("[/", (), "]"))]
    Divide(u32),
    #[format("[oct]")]
    ToOct,
    #[format("[bksp]")]
    Backspace,
}

#[parse_from(separated_list1(space1, ()))]
struct Input(Vec<Action>);

impl Action {
    fn apply(&self, mut input: u32) -> Option<u32> {
        let next = match self {
            &Action::Replace(to_replace, replaced) => with_default(|result| {
                let mut mult = 1;
                while input != 0 || mult == 1 {
                    let rest = input % 10;
                    if rest == to_replace {
                        *result += replaced * mult;
                    } else {
                        *result += rest * mult;
                    }
                    mult *= 10;
                    input /= 10;
                }
            }),
            Action::AddDigit(digit) => input * 10 + digit,
            Action::Multiply(nr) => input * nr,
            Action::Divide(nr) => input / nr,
            Action::ToOct => with_default(|result| {
                let mut mult = 1;
                while input != 0 {
                    *result += (input % 8) * mult;
                    mult *= 10;
                    input /= 8;
                }
            }),
            Action::Backspace => input / 10,
        };
        if next >= 10_000 { None } else { Some(next) }
    }
}

fn calculate_part1(input: &Input) -> usize {
    find_with_max_depth(input, 3)
}

fn calculate_part2(input: &Input) -> usize {
    find_with_max_depth(input, usize::MAX)
}

fn find_with_max_depth(input: &Input, max_depth: usize) -> usize {
    let mut found = BitSet::<usize>::with_capacity_general(10_000);
    found.insert(0);

    for _ in 0..max_depth {
        let mut next_found = found.clone();
        let mut found_some = false;
        for curr in &found {
            for action in &input.0 {
                if let Some(next) = action.apply(curr as u32) {
                    found_some |= next_found.insert(next as usize);
                }
            }
        }
        if !found_some {
            break;
        }
        found = next_found;
    }

    return found.iter().sum();
}

day_main!(Input);

day_test!( 5, example => 4268, 35332647 );
day_test!( 5 => 22743, 42939414 );
