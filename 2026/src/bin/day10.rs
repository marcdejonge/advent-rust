use advent_lib::{builder::*, direction::*, grid::*, parsing::*, search::*, *};
use rayon::prelude::*;
use smallvec::SmallVec;
use std::collections::VecDeque;

#[repr(u8)]
#[derive(FromRepr, PartialEq, Clone, Copy)]
enum Field {
    Blocked = b'#',
    Open = b'.',
    Robot = b'@',
    Shelter = b'S',
}

fn is_open(field: Option<&Field>) -> bool {
    if let Some(&field) = field { field != Field::Blocked } else { false }
}

#[parse_from(separated_list1(double_line_ending, ()))]
struct Input(Vec<Grid<Field>>);

struct SearchGrid {
    distances: Grid<usize>,
}

const UNREACHABLE: usize = usize::MAX;

impl SearchGrid {
    fn new(grid: &Grid<Field>) -> Self {
        Self {
            distances: with(
                Grid::new_default(UNREACHABLE, grid.width(), grid.height()),
                |distance| {
                    let mut queue: VecDeque<_> = grid
                        .locations_where_eq(&Field::Shelter)
                        .inspect(|&loc| distance[loc] = 0)
                        .collect();
                    while let Some(curr) = queue.pop_front() {
                        let next_distance = distance[curr] + 1;
                        for next in curr.neighbours() {
                            if is_open(grid.get(next)) && distance[next] == UNREACHABLE {
                                distance[next] = next_distance;
                                queue.push_back(next);
                            }
                        }
                    }
                },
            ),
        }
    }
}

impl SearchGraph for SearchGrid {
    type Node = SmallVec<[Location; 12]>; // 12 is the max amount of robots in the real input
    type Score = usize;

    fn neighbours(&self, node: &Self::Node) -> impl IntoIterator<Item = (Self::Node, Self::Score)> {
        Direction::ALL.iter().filter_map(move |&dir| {
            let next = node
                .iter()
                .map(|&curr| {
                    let next = curr + dir;
                    if self.distances[next] != UNREACHABLE { next } else { curr }
                })
                .collect();
            if &next != node { Some((next, 1)) } else { None }
        })
    }
}

impl<'a> SearchGraphWithGoal for SearchGrid {
    fn is_goal(&self, node: &Self::Node) -> bool {
        self.heuristic(node) == 0 // The heuristic is very acurate and only return 0 when the goal is reached
    }

    fn heuristic(&self, node: &Self::Node) -> Self::Score {
        node.iter().map(|&loc| self.distances[loc]).max().unwrap()
    }
}

impl Input {
    fn calc(&self, mapping: impl Fn(&Grid<Field>) -> usize + Sync + Send) -> usize {
        self.0.par_iter().map(mapping).product()
    }
}

fn calculate_part1(input: &Input) -> usize {
    input.calc(|grid| {
        let search_grid = SearchGrid::new(grid);
        grid.locations_where_eq(&Field::Robot)
            .map(|start| search_grid.distances[start])
            .sum()
    })
}

fn calculate_part2(input: &Input) -> usize {
    input.calc(|grid| {
        let initial = grid.locations_where_eq(&Field::Robot).collect();
        a_star_search(&SearchGrid::new(grid), initial).unwrap().len() - 1
    })
}

day_main!(Input);

day_test!( 10, example => 48384, 21 * 16 * 34 );
day_test!( 10 => 41844940800, 837496800 );
