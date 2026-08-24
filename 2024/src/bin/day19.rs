use advent_lib::parsing::{double_line_ending, many_1_n};
use advent_lib::*;
use advent_macros::FromRepr;
use rayon::prelude::*;
use smallvec::SmallVec;

#[derive(Debug)]
#[parse_from(separated_pair(
    map(separated_list1(", ", many_1_n(Color::parse)), Node::generate_nodes),
    double_line_ending,
    separated_list1(line_ending, many1(Color::parse)),
))]
struct Input {
    nodes: Vec<Node>,
    towels: Vec<Vec<Color>>,
}

#[repr(u8)]
#[derive(FromRepr, Debug, PartialEq, Eq, Ord, PartialOrd, Hash, Copy, Clone)]
#[getter(index, usize)]
enum Color {
    #[index = 0]
    White = b'w',
    #[index = 1]
    Blue = b'u',
    #[index = 2]
    Black = b'b',
    #[index = 3]
    Red = b'r',
    #[index = 4]
    Green = b'g',
}

#[derive(Debug)]
struct Node {
    next: [Option<usize>; 5],
    is_end: bool,
}

impl Node {
    fn new() -> Self {
        Node { next: [None; 5], is_end: false }
    }

    fn next(&self, color: Color) -> &Option<usize> {
        unsafe { self.next.get_unchecked(color.get_index()) }
    }

    fn next_mut(&mut self, color: Color) -> &mut Option<usize> {
        unsafe { self.next.get_unchecked_mut(color.get_index()) }
    }

    fn generate_nodes(available_patterns: Vec<SmallVec<[Color; 8]>>) -> Vec<Node> {
        let mut result = vec![Node::new()];

        for pattern in available_patterns {
            let mut current_ix = 0;
            for color in pattern {
                let next_generated_ix = result.len();
                let current_node = result.get_mut(current_ix).unwrap();
                let next_ix = current_node.next(color);
                if let Some(next_ix) = next_ix {
                    current_ix = *next_ix;
                } else {
                    *current_node.next_mut(color) = Some(next_generated_ix);
                    current_ix = next_generated_ix;
                    result.push(Node::new());
                }
            }
            result.get_mut(current_ix).unwrap().is_end = true;
        }

        result
    }
}

impl Input {
    fn can_make(&self, towel: &Vec<Color>) -> usize {
        let mut tracker = vec![0usize; self.nodes.len()];
        tracker[0] = 1;

        for &color in towel {
            let mut new_tracker = vec![0; self.nodes.len()];
            for (node_ix, &count) in tracker.iter().enumerate() {
                if count > 0 {
                    let node = self.nodes.get(node_ix).unwrap();
                    if let Some(next_ix) = node.next(color) {
                        new_tracker[*next_ix] += count;
                        if self.nodes.get(*next_ix).unwrap().is_end {
                            new_tracker[0] += count;
                        }
                    }
                }
            }
            tracker = new_tracker;
        }

        tracker[0]
    }
}

fn calculate_part1(input: &Input) -> usize {
    input.towels.par_iter().filter(|&towel| input.can_make(towel) > 0).count()
}
fn calculate_part2(input: &Input) -> usize {
    input.towels.par_iter().map(|towel| input.can_make(towel)).sum()
}

day_main!(Input);
day_test!( 19, example1 => 6, 16 );
day_test!( 19 => 272, 1041529704688380 );
