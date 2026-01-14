#![feature(test)]
#![feature(linked_list_cursors)]
#![feature(push_mut)]

use advent_lib::*;
use nom_parse_macros::parse_from;
use std::collections::LinkedList;

#[parse_from(separated_pair(alt(value(true, "on"), value(false, "off")), space1, {}))]
struct Command {
    turn_on: bool,
    cuboid: Cuboid,
}

#[derive(Clone, Copy, Debug)]
#[parse_from(match "x={},y={},z={}")]
struct Cuboid {
    x: Range,
    y: Range,
    z: Range,
}

impl Cuboid {
    fn overlaps_with(&self, other: &Cuboid) -> bool {
        self.x.overlaps_with(&other.x)
            && self.y.overlaps_with(&other.y)
            && self.z.overlaps_with(&other.z)
    }

    fn size(&self) -> u64 {
        (self.x.to - self.x.from + 1) as u64
            * (self.y.to - self.y.from + 1) as u64
            * (self.z.to - self.z.from + 1) as u64
    }
}

#[derive(Clone, Copy, Debug)]
#[parse_from(match "{}..{}")]
struct Range {
    from: i32,
    to: i32,
}

impl Range {
    fn overlaps_with(&self, other: &Range) -> bool {
        self.from <= other.to && other.from <= self.to
    }
}

/// This contains all non-overlapping cuboids and will split cuboids if needed
struct Cuboids(LinkedList<Cuboid>);

impl Cuboids {
    fn new() -> Self {
        Cuboids(Default::default())
    }

    fn insert(&mut self, adding: Cuboid) {
        self.remove(adding); // First remove everything covered by this block, to guarantee there is no overlap
        self.0.push_back(adding);
    }

    fn remove(&mut self, removing: Cuboid) {
        let mut cursor = self.0.cursor_front_mut();
        while let Some(curr) = cursor.current() {
            if curr.overlaps_with(&removing) {
                let mut overlapped = cursor.remove_current().unwrap();

                macro_rules! cut_off {
                    ($id:ident) => {
                        if removing.$id.from > overlapped.$id.from {
                            let mut split_off = overlapped;
                            split_off.$id.to = removing.$id.from - 1;
                            overlapped.$id.from = removing.$id.from;
                            self.0.push_back(split_off);
                        }
                        if removing.$id.to < overlapped.$id.to {
                            let mut split_off = overlapped;
                            split_off.$id.from = removing.$id.to + 1;
                            overlapped.$id.to = removing.$id.to;
                            self.0.push_back(split_off);
                        }
                    };
                }

                cut_off!(x);
                cut_off!(y);
                cut_off!(z);

                // The overlapped can now be thrown away
                let _ = overlapped;
                // Calling the remove function again to make sure there are no other overlaps
                self.remove(removing);
                return;
            } else {
                cursor.move_next();
            }
        }
    }

    fn size(&self) -> u64 {
        self.0.iter().map(|c| c.size()).sum()
    }
}

impl<'a, T> From<T> for Cuboids
where
    T: IntoIterator<Item = &'a Command>,
{
    fn from(value: T) -> Self {
        let mut cuboids = Cuboids::new();
        for command in value {
            if command.turn_on {
                cuboids.insert(command.cuboid);
            } else {
                cuboids.remove(command.cuboid);
            }
        }

        cuboids
    }
}

fn calculate_part1(commands: &[Command]) -> u64 {
    let limited_range = Range { from: -50, to: 50 };
    let selected_range = Cuboid {
        x: limited_range,
        y: limited_range,
        z: limited_range,
    };
    Cuboids::from(
        commands
            .iter()
            .filter(|c| c.cuboid.overlaps_with(&selected_range)),
    )
    .size()
}

fn calculate_part2(commands: &[Command]) -> u64 {
    Cuboids::from(commands).size()
}

day_main!(Vec<Command>);

day_test!( 22, example => 590784, 39769202357779 );
day_test!( 22, example2 => 474140, 2758514936282235 );
day_test!( 22 => 581108, 1325473814582641 );

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_test_cube(from: i32, to: i32) -> Cuboid {
        let r = Range { from, to };
        Cuboid { x: r, y: r, z: r }
    }

    #[test]
    fn verify_removal() {
        let mut cuboids = Cuboids::new();

        cuboids.insert(generate_test_cube(10, 12));
        assert_eq!(1, cuboids.0.len());
        assert_eq!(27, cuboids.size());

        cuboids.insert(generate_test_cube(11, 13));
        assert_eq!(4, cuboids.0.len());
        assert_eq!(27 + 19, cuboids.size());

        cuboids.remove(generate_test_cube(9, 11));
        assert_eq!(9, cuboids.0.len());
        assert_eq!(27 + 19 - 8, cuboids.size());

        cuboids.insert(generate_test_cube(10, 10));
        assert_eq!(10, cuboids.0.len());
        assert_eq!(39, cuboids.size());
    }
}
