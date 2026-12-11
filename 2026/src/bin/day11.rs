use advent_lib::*;
use std::ops::RangeInclusive;

#[parse_from]
#[derive(Debug)]
enum Calculation {
    #[format(preceded("acc = acc + ", ({}, {})))]
    Add(i64, IfStatement),
    #[format(preceded("acc = ", separated_pair({}, " - acc", {})))]
    SubFrom(i64, IfStatement),
}

#[parse_from]
#[derive(Debug)]
enum IfStatement {
    #[format(preceded(" if acc < ", {}))]
    LessThan(i64),
    #[format(preceded(" if acc > ", {}))]
    GreaterThan(i64),
    #[format("")]
    True,
}

impl IfStatement {
    fn is_true(&self, acc: i64) -> bool {
        match *self {
            IfStatement::LessThan(nr) => acc < nr,
            IfStatement::GreaterThan(nr) => acc > nr,
            IfStatement::True => true,
        }
    }
}

fn calculate_part1(input: &[Calculation]) -> i64 {
    let mut acc = 2026;
    for calc in input {
        match calc {
            Calculation::Add(nr, if_statement) => {
                if if_statement.is_true(acc) {
                    acc = acc + nr;
                }
            }
            Calculation::SubFrom(nr, if_statement) => {
                if if_statement.is_true(acc) {
                    acc = nr - acc;
                }
            }
        }
    }
    acc
}

fn optimize(mut input: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    input.sort_unstable_by_key(|range| *range.start());

    let mut save_ix = 0;
    let mut left_ix = 0;
    let mut right_ix = left_ix + 1;
    while right_ix < input.len() {
        let a = &input[left_ix];
        let b = &input[right_ix];

        if b.is_empty() {
            right_ix += 1;
        } else if *b.start() <= *a.end() + 1 {
            let new_range = *a.start()..=((*a.end()).max(*b.end()));
            *input.get_mut(left_ix).unwrap() = new_range;
            right_ix += 1;
        } else {
            if save_ix < left_ix {
                input[save_ix] = input[left_ix].clone();
            }
            save_ix += 1;
            left_ix = right_ix;
            right_ix = left_ix + 1;
        }
    }
    if save_ix < left_ix {
        input[save_ix] = input[left_ix].clone();
    }
    save_ix += 1;
    unsafe { input.set_len(save_ix) };

    input
}

fn calculate_part2(input: &[Calculation]) -> usize {
    let mut working_segments = vec![2026..=2026];

    for calc in input.iter().rev() {
        let mut new_segments = Vec::with_capacity(working_segments.len() * 2);
        let if_statement = match calc {
            Calculation::Add(nr, st) => {
                for segment in working_segments.iter() {
                    new_segments.push((*segment.start() - *nr)..=(*segment.end() - *nr))
                }
                st
            }
            Calculation::SubFrom(nr, st) => {
                for segment in working_segments.iter().rev() {
                    new_segments.push((*nr - *segment.end())..=(*nr - *segment.start()))
                }
                st
            }
        };

        if let IfStatement::LessThan(limit) = if_statement {
            new_segments.retain_mut(|segment| {
                *segment = *segment.start()..=(*segment.end()).min(*limit - 1);
                !segment.is_empty()
            });

            for segment in &working_segments {
                if segment.end() >= limit {
                    new_segments.push((*segment.start()).max(*limit)..=*segment.end());
                }
            }
        } else if let IfStatement::GreaterThan(limit) = if_statement {
            new_segments.retain_mut(|segment| {
                *segment = (*segment.start()).max(*limit + 1)..=*segment.end();
                !segment.is_empty()
            });

            for segment in &working_segments {
                if segment.start() <= limit {
                    new_segments.push(*segment.start()..=(*segment.end()).min(*limit));
                }
            }
        }

        working_segments = optimize(new_segments);
    }

    working_segments.into_iter().map(|seg| seg.count()).sum()
}

day_main!(Vec<Calculation>);

day_test!( 11, example => 3545, 40 );
day_test!( 11 => 5477127, 121508139197538 );
