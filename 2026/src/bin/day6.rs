use advent_lib::{builder::*, direction::Direction::*, geometry::*, grid::*, parsing::*, *};
use fxhash::{FxHashMap, FxHashSet};

type ID = u16;
type Graph = FxHashMap<ID, FxHashSet<ID>>;

#[parse_from(map(separated_map1(newline, separated_pair((), "-", separated_list1(",", ()))), complete_graph))]
struct TangledLights(Graph);

#[parse_from(map((), |tangled_lights: TangledLights| tangled_lights.untangle()))]
struct Input(Grid<ID>);

fn complete_graph(input: FxHashMap<u16, Vec<u16>>) -> Graph {
    with_default(|output: &mut Graph| {
        for (from, to) in input.iter() {
            for to in to {
                output.entry(*from).or_default().insert(*to);
                output.entry(*to).or_default().insert(*from);
            }
        }
    })
}

impl TangledLights {
    fn remove_link(&mut self, from: u16, to: u16) {
        self.0.get_mut(&from).unwrap().remove(&to);
        self.0.get_mut(&to).unwrap().remove(&from);
    }

    fn untangle(mut self) -> Grid<ID> {
        let size = self.0.len().isqrt() as i32; // We just assume that it's square and it fits
        let mut grid = Grid::new_empty(size, size);
        grid[(0, 0)] = *self.0.iter().find(|(_, to)| to.len() == 2).unwrap().0; // Pick a random corner

        let mut todo = std::collections::VecDeque::<Location>::new();
        todo.push_back(point2(0, 1));
        todo.push_back(point2(1, 0));

        while let Some(loc) = todo.pop_front() {
            if grid.get(loc).is_some() {
                match (
                    grid.get(loc + North).copied(),
                    grid.get(loc + West).copied(),
                ) {
                    (Some(nid), Some(wid)) => {
                        // If both exist, we should be able to find the ID by the overlap
                        let next_id = *self.0[&nid].intersection(&self.0[&wid]).next().unwrap();
                        grid[loc] = next_id;
                        self.remove_link(next_id, nid);
                        self.remove_link(next_id, wid);
                        todo.push_back(loc + East);
                    }
                    (Some(nid), None) => {
                        let next_id = *self.0[&nid].iter().next().unwrap();
                        grid[loc] = next_id;
                        self.remove_link(next_id, nid);
                        todo.push_back(loc + East);
                        todo.push_back(loc + South);
                    }
                    (None, Some(wid)) => {
                        let next_id = *self.0[&wid].iter().next().unwrap();
                        grid[loc] = next_id;
                        self.remove_link(next_id, wid);
                        todo.push_back(loc + East);
                    }
                    _ => unreachable!(), // It should always have something to base it on
                }
            }
        }

        grid
    }
}

fn calculate_part1(input: &Input) -> u16 {
    let grid = &input.0;
    grid[(grid.width() / 2, grid.height() / 2)]
}

const TARGET_LOCATIONS_TEST: [Location; 3] = [point2(11, 20), point2(10, 22), point2(12, 20)];
const TARGET_ID_TEST: ID = 7;

const TARGET_LOCATIONS_REAL: [Location; 3] = [point2(47, 30), point2(29, 59), point2(56, 35)];
const TARGET_ID_REAL: ID = 2026;

fn calculate_part2(input: &Input) -> Location {
    let (target_locations, target_id) = if input.0.width() == 3 {
        (TARGET_LOCATIONS_TEST, TARGET_ID_TEST)
    } else {
        (TARGET_LOCATIONS_REAL, TARGET_ID_REAL)
    };

    // Calculate the fix points relative to the original one
    let fix_1: Vector<2, f64> = (target_locations[1] - target_locations[0]).cast();
    let fix_2: Vector<2, f64> = (target_locations[2] - target_locations[0]).cast();

    // Now create the inverse matrix to put fix_1 at 0,1 and fix_2 at 1,0
    let determinant = fix_2.cross(fix_1);
    let inverse_matrix = vector2(
        vector2(fix_2.y(), -fix_1.y()) / determinant,
        vector2(-fix_2.x(), fix_1.x()) / determinant,
    );

    // Use the current locations to determine the rotation matrix
    let curr_locations = [1, 2, 3].map(|id| input.0.find(|&cell| cell == id).unwrap());
    let curr_1: Vector<2, f64> = (curr_locations[1] - curr_locations[0]).cast();
    let curr_2: Vector<2, f64> = (curr_locations[2] - curr_locations[0]).cast();
    let rotate_matrix = vector2(inverse_matrix * curr_1, inverse_matrix * curr_2);

    // Now find the target relative to current zero and calculate back
    let target = (input.0.find(|&cell| cell == target_id).unwrap() - curr_locations[0]).cast();
    target_locations[0] + (rotate_matrix * target).map(|v| v.round() as i32)
}

day_main!(Input);

day_test!( 6, example => 6, (12, 22).into() );
day_test!( 6 => 1625, (27,54).into() );
