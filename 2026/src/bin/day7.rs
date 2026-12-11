use advent_lib::{builder::*, geometry::*, key::Key, linear_solver::*, *};
use fxhash::FxHashMap;
use smallvec::*;

#[parse_from]
#[derive(Debug, Clone)]
enum Direction {
    #[format(preceded(" is at ", ()))]
    IsAt(Vector<2, i32>),
    #[format(preceded(" is between ", separated_pair((), " and ", ())))]
    IsBetween(Key, Key),
    #[format(preceded(" is ", separated_pair((), " from ", ())))]
    IsRelative(Vector<2, i32>, Key),
}

#[parse_from(separated_list1(newline, ((), ())))]
struct Directions(Vec<(Key, Direction)>);

impl Direction {
    fn as_linear_equation(&self, key: Key) -> (SmallVec<[(Key, f64); 3]>, Vector<2, f64>) {
        match self {
            Direction::IsAt(p) => (smallvec![(key, 1.)], p.cast()),
            Direction::IsRelative(v, other) => (smallvec![(key, 1.), (*other, -1.)], v.cast()),
            Direction::IsBetween(l, r) => (
                smallvec![(key, 2.), (*l, -1.), (*r, -1.)],
                Vector::default(),
            ),
        }
    }
}

const MAX_UNKNOWNS: usize = 1024;

impl Directions {
    fn search_result(&self, source: Key) -> Option<Vector<2, i32>> {
        let equations: Vec<_> = self
            .0
            .iter()
            .map(|(key, direction)| direction.as_linear_equation(*key))
            .collect();

        let columns = with_default(|columns: &mut FxHashMap<Key, usize>| {
            for (key, _) in equations.iter().flat_map(|(terms, _)| terms) {
                let next = columns.len();
                columns.entry(*key).or_insert(next);
            }
        });

        let equations = equations
            .into_iter()
            .map(|(terms, constant)| {
                let mut params = vec![0.; columns.len()];
                for (key, coef) in terms {
                    params[columns[&key]] = coef;
                }
                LinearEquation::<MAX_UNKNOWNS, f64, Vector<2, f64>>::new(&params, constant)
            })
            .collect();

        Some({
            let vector = LinearEquationSet::new(equations).solve_for(*columns.get(&source)?)?;
            vector.map(|nr| nr.round_ties_even() as i32)
        })
    }
}

fn calculate_part1(directions: &Directions) -> Vector<2, i32> {
    const START: Key = Key::fixed(b"SHOVEL");
    directions.search_result(START).expect("Couldn't find SHOVEL")
}

fn calculate_part2(directions: &Directions) -> Vector<2, i32> {
    const START: Key = Key::fixed(b"X");
    directions.search_result(START).expect("Couldn't find X")
}

day_main!(Directions);

day_test!( 7, example => (10185, 13797).into() );
day_test!( 7 => (17803, 19883).into(), (15163, 11709).into() );
