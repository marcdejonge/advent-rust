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
    for left_ix in 0..input.len() {
        let mut right_ix = left_ix + 1;
        while right_ix < input.len() {
            let a = &input[left_ix];
            let b = &input[right_ix];

            if *a.start() <= *b.end() + 1 && *b.start() <= *a.end() + 1 {
                let new_range = (*a.start()).min(*b.start())..=((*a.end()).max(*b.end()));
                input.swap_remove(right_ix);
                *input.get_mut(left_ix).unwrap() = new_range;
            } else {
                right_ix += 1;
            }
        }
    }

    input
}

fn calculate_part2(input: &[Calculation]) -> usize {
    let mut working_segments = vec![2026..=2026];

    for (ix, calc) in input.iter().enumerate().rev() {
        println!(
            "{} steps left, currently have {} segments",
            ix + 1,
            working_segments.len()
        );

        let mut new_segments = Vec::with_capacity(working_segments.len() * 2);
        let if_statement = match calc {
            Calculation::Add(nr, st) => {
                for segment in &working_segments {
                    new_segments.push((*segment.start() - *nr)..=(*segment.end() - *nr))
                }
                st
            }
            Calculation::SubFrom(nr, st) => {
                for segment in &working_segments {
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
