use advent_lib::direction::Direction;
use advent_lib::geometry::{Point, point2};
use advent_lib::grid::Grid;
use advent_lib::parsing::single_digit;
use advent_lib::search::{SearchGraph, SearchGraphWithGoal, a_star_search};
use advent_lib::*;

#[parse_from(map(single_digit(), |b: u8| b - b'0'))]
struct Digit(u8);

struct Target<'a> {
    grid: &'a Grid<Digit>,
    min_steps: i32,
    max_steps: i32,
}

impl Target<'_> {
    fn goal(&self) -> Point<2, i32> {
        point2(self.grid.width() - 1, self.grid.height() - 1)
    }

    fn calc_path_cost(&self, path: &[(Person, i32)]) -> usize {
        path.iter()
            .filter_map(
                |(Person { loc, .. }, _)| {
                    if loc.x() == 0 && loc.y() == 0 { None } else { self.grid.get(*loc) }
                },
            )
            .map(|b| b.0 as usize)
            .sum()
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
struct Person {
    loc: Point<2, i32>,
    dir: Direction,
    straight_steps: i32,
}

impl Person {
    const START: Self = Self { loc: point2(0, 0), dir: Direction::East, straight_steps: 0 };

    fn turn(&self, dir: Direction) -> Person {
        Person { loc: self.loc + dir.as_vec(), dir, straight_steps: 1 }
    }

    fn straight_step(&self) -> Person {
        Person {
            loc: self.loc + self.dir.as_vec(),
            dir: self.dir,
            straight_steps: self.straight_steps + 1,
        }
    }
}

impl SearchGraph for Target<'_> {
    type Node = Person;
    type Score = i32;

    fn neighbours(
        &self,
        person: &Self::Node,
    ) -> impl IntoIterator<Item = (Self::Node, Self::Score)> {
        let mut neighbours = Vec::with_capacity(3);

        if person.straight_steps >= self.min_steps || person.straight_steps == 0 {
            let left_person = person.turn(person.dir.turn_left());
            if let Some(cell) = self.grid.get(left_person.loc) {
                neighbours.push((left_person, cell.0 as i32));
            }

            let right_person = person.turn(person.dir.turn_right());
            if let Some(cell) = self.grid.get(right_person.loc) {
                neighbours.push((right_person, cell.0 as i32));
            }
        }

        if person.straight_steps < self.max_steps {
            let straight_person = person.straight_step();
            if let Some(cell) = self.grid.get(straight_person.loc) {
                neighbours.push((straight_person, cell.0 as i32));
            }
        }

        neighbours
    }
}

impl SearchGraphWithGoal for Target<'_> {
    fn is_goal(&self, node: &Self::Node) -> bool {
        self.goal() == node.loc && node.straight_steps >= self.min_steps
    }

    fn heuristic(&self, node: &Self::Node) -> Self::Score {
        (self.goal() - node.loc).euler()
    }
}

fn calculate_part1(grid: &Grid<Digit>) -> usize {
    let target = &Target { grid, min_steps: 1, max_steps: 3 };
    let path = a_star_search(target, Person::START).unwrap();
    target.calc_path_cost(&path)
}

fn calculate_part2(grid: &Grid<Digit>) -> usize {
    let target = &Target { grid, min_steps: 4, max_steps: 10 };
    let path = a_star_search(target, Person::START).unwrap();
    target.calc_path_cost(&path)
}

day_main!(Grid<Digit>);
day_test!( 17, example => 102, 94 );
day_test!( 17 => 866, 1010 );
