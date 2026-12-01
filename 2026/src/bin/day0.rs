use advent_lib::*;
use std::{mem, ops::*};

/// From: https://gathering.tweakers.net/forum/list_message/86647696#86647696

struct Section {
    range: Range<i64>,
    next: Option<Box<Section>>,
}

impl Default for Section {
    fn default() -> Self {
        return Section { range: 0..i64::MAX, next: Option::None };
    }
}

impl Section {
    fn remove(&mut self, ix: i64) -> char {
        let count = self.range.end - self.range.start;
        if ix >= count {
            self.next.as_mut().unwrap().remove(ix - count)
        } else {
            let character = (((self.range.start + ix) % 26) as u8 + 65u8) as char;

            let mut next = Box::new(Section {
                range: (self.range.start + ix + 1)..self.range.end,
                next: Option::None,
            });
            self.range.end = self.range.start + ix;

            if next.range.is_empty() {
                // Don't insert an empty range
            } else if self.range.is_empty() {
                // If we're empty, just accept the next range as the block
                self.range = next.range;
            } else {
                mem::swap(&mut next.next, &mut self.next);
                self.next = Some(next);
            }

            character
        }
    }
}

fn calculate(steps: &[i64], limit: usize) -> String {
    let mut start = Section::default();
    let mut ix = 0;
    let mut result = String::with_capacity(steps.len());
    for step in steps.iter().take(limit) {
        ix += step;
        result.push(start.remove(ix));
    }
    sha256::digest(result)
}

fn calculate_part1(steps: &[i64]) -> String {
    calculate(steps, 32)
}

fn calculate_part2(steps: &[i64]) -> String {
    calculate(steps, usize::MAX)
}

day_main!(Vec<i64>);

day_test!( 0, example => "e59a34bd720f2c35ac37cfebbd23fa81a0aff9e613c8a6517c96d6ab2ade7b43", "e59a34bd720f2c35ac37cfebbd23fa81a0aff9e613c8a6517c96d6ab2ade7b43" );
day_test!( 0 => "4bb9ffe8928b3cfa913336b238fd210e824fde681c205d73e94a301f01f9bc80", "d93801e79cfa9bd23f0402a6cb475cecc7a5a2c3d8b256daf8227bff465fae26" );
