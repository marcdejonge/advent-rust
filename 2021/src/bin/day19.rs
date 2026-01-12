#![feature(test)]

use advent_lib::*;
use advent_lib::{geometry::vector3, iter_utils::IteratorUtils};
use fxhash::{FxHashMap, FxHashSet};
use nom_parse_macros::parse_from;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

type Vector = advent_lib::geometry::Vector<3, i32>;

#[derive(Debug, Clone)]
#[parse_from(terminated(separated_pair(delimited("--- scanner ", (), " ---"), line_ending, ()), opt(line_ending)))]
struct Scanner {
    id: u32,
    beacons: Vec<Vector>,
}

struct AbsoluteScanner {
    offset: Vector,
    beacons: Vec<Vector>,
}

const ROTATIONS: [fn(v: &Vector) -> Vector; 24] = [
    |v| vector3(v.x(), v.y(), v.z()),
    |v| vector3(v.x(), -v.y(), -v.z()),
    |v| vector3(v.x(), v.z(), -v.y()),
    |v| vector3(v.x(), -v.z(), v.y()),
    |v| vector3(-v.x(), v.y(), -v.z()),
    |v| vector3(-v.x(), -v.y(), v.z()),
    |v| vector3(-v.x(), v.z(), v.y()),
    |v| vector3(-v.x(), -v.z(), -v.y()),
    |v| vector3(v.y(), v.x(), -v.z()),
    |v| vector3(v.y(), -v.x(), v.z()),
    |v| vector3(v.y(), v.z(), v.x()),
    |v| vector3(v.y(), -v.z(), -v.x()),
    |v| vector3(-v.y(), v.x(), v.z()),
    |v| vector3(-v.y(), -v.x(), -v.z()),
    |v| vector3(-v.y(), v.z(), -v.x()),
    |v| vector3(-v.y(), -v.z(), v.x()),
    |v| vector3(v.z(), v.x(), v.y()),
    |v| vector3(v.z(), -v.x(), -v.y()),
    |v| vector3(v.z(), v.y(), -v.x()),
    |v| vector3(v.z(), -v.y(), v.x()),
    |v| vector3(-v.z(), v.x(), -v.y()),
    |v| vector3(-v.z(), -v.x(), v.y()),
    |v| vector3(-v.z(), v.y(), v.x()),
    |v| vector3(-v.z(), -v.y(), -v.x()),
];

impl Scanner {
    fn absolute(&self) -> AbsoluteScanner {
        AbsoluteScanner {
            offset: vector3(0, 0, 0),
            beacons: self.beacons.clone(),
        }
    }
}

impl AbsoluteScanner {
    fn try_map_scanner(&self, other: &Scanner) -> Option<AbsoluteScanner> {
        ROTATIONS
            .par_iter()
            .flat_map_iter(|rotation| {
                let mut other_beacons: Vec<_> = other.beacons.iter().map(rotation).collect();

                let mut offset_counted: FxHashMap<Vector, usize> =
                    FxHashMap::with_capacity_and_hasher(
                        self.beacons.len() * other.beacons.len(),
                        Default::default(),
                    );
                for f_beacon in &self.beacons {
                    for s_beacon in &other_beacons {
                        let offset = *f_beacon - *s_beacon;
                        let count = offset_counted.entry(offset).or_default();
                        *count += 1;

                        if *count >= 12 {
                            other_beacons.iter_mut().for_each(|v| *v = *v + offset);
                            return Some(AbsoluteScanner {
                                offset,
                                beacons: other_beacons,
                            });
                        }
                    }
                }

                None
            })
            .find_any(|_| true)
    }
}

fn map_scanners(scanners: &[Scanner]) -> Vec<AbsoluteScanner> {
    let first_scanner = scanners.first().unwrap();
    let mut mapped_scanner_beacons = vec![first_scanner.absolute()];
    let mut detected_scanner_ids =
        FxHashSet::with_capacity_and_hasher(scanners.len(), Default::default());
    detected_scanner_ids.insert(first_scanner.id);

    let mut ix = 0;
    while mapped_scanner_beacons.len() < scanners.len() && ix < mapped_scanner_beacons.len() {
        for scanner in scanners {
            if detected_scanner_ids.contains(&scanner.id) {
                continue; // Already found
            }

            let from = &mapped_scanner_beacons.get(ix).unwrap();
            if let Some(found) = from.try_map_scanner(scanner) {
                mapped_scanner_beacons.push(found);
                detected_scanner_ids.insert(scanner.id);
            }
        }

        ix += 1;
    }

    mapped_scanner_beacons
}

fn calculate_part1(scanners: &[Scanner]) -> usize {
    map_scanners(scanners)
        .into_iter()
        .flat_map(|s| s.beacons)
        .collect::<FxHashSet<_>>()
        .len()
}

fn calculate_part2(scanners: &[Scanner]) -> i32 {
    map_scanners(scanners)
        .iter()
        .map(|s| s.offset)
        .combinations()
        .map(|[a, b]| (b - a).euler())
        .max()
        .unwrap()
}

day_main!(Vec<Scanner>);

day_test!( 19, example => 79, 3621 );
day_test!( 19 => 398, 10965 );
