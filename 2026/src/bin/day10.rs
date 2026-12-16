use advent_lib::{direction::Direction, grid::*, parsing::*, search::*, *};
use rayon::prelude::*;
use smallvec::SmallVec;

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

struct SearchGridSingle<'a>(&'a Grid<Field>);

impl<'a> SearchGraph for SearchGridSingle<'a> {
    type Node = Location;
    type Score = usize;

    fn neighbours(&self, node: &Self::Node) -> impl IntoIterator<Item = (Self::Node, Self::Score)> {
        node.neighbours()
            .iter()
            .filter_map(|&loc| if is_open(self.0.get(loc)) { Some((loc, 1)) } else { None })
            .collect::<SmallVec<[_; 4]>>()
    }
}

impl<'a> SearchGraphWithGoal for SearchGridSingle<'a> {
    fn is_goal(&self, node: &Self::Node) -> bool {
        self.0.get(*node) == Some(&Field::Shelter)
    }
}

#[parse_from(separated_list1(double_line_ending, ()))]
struct Input(Vec<Grid<Field>>);

fn calculate_part1(input: &Input) -> usize {
    input
        .0
        .iter()
        .map(|grid| {
            grid.locations_where(|field| field == &Field::Robot)
                .map(|start| a_star_search(&SearchGridSingle(grid), start).unwrap().len() - 1)
                .sum::<usize>()
        })
        .product::<usize>()
}

struct SearchGridMulti<'a> {
    grid: &'a Grid<Field>,
    targets: SmallVec<[Location; 12]>,
}

impl<'a> SearchGridMulti<'a> {
    fn new(grid: &'a Grid<Field>) -> Self {
        let targets = grid.locations_where(|field| field == &Field::Shelter).collect();
        Self { grid, targets }
    }
}

impl<'a> SearchGraph for SearchGridMulti<'a> {
    type Node = SmallVec<[Location; 12]>;
    type Score = usize;

    fn neighbours(&self, node: &Self::Node) -> impl IntoIterator<Item = (Self::Node, Self::Score)> {
        Direction::ALL.iter().filter_map(move |&dir| {
            let next = node
                .iter()
                .map(|&curr| {
                    let next = curr + dir;
                    if is_open(self.grid.get(next)) { next } else { curr }
                })
                .collect();
            if &next != node { Some((next, 1)) } else { None }
        })
    }
}

impl<'a> SearchGraphWithGoal for SearchGridMulti<'a> {
    fn is_goal(&self, node: &Self::Node) -> bool {
        node == &self.targets
    }

    fn heuristic(&self, node: &Self::Node) -> Self::Score {
        (0..node.len())
            .map(|ix| (node[ix] - self.targets[ix]).euler() as usize)
            .max() // The furthest away determines the minimum steps needed
            .unwrap()
    }
}

fn calculate_part2(input: &Input) -> usize {
    input
        .0
        .par_iter()
        .map(|grid| {
            let initial = grid.locations_where(|field| field == &Field::Robot).collect();
            a_star_search(&SearchGridMulti::new(grid), initial).unwrap().len() - 1
        })
        .product::<usize>()
}

day_main!(Input);

day_test!( 10, example => 48384, 21 * 16 * 34 );
day_test!( 10 => 41844940800, 837496800 );
