use advent_lib::direction::Direction::*;
use advent_lib::{builder::*, geometry::*, grid::*, iter_utils::*, parsing::*, *};
use fxhash::{FxHashMap, FxHashSet};

type ID = u16;

#[parse_from(map(separated_map1(newline, separated_pair((), "-", separated_list1(",", ()))), complete_graph))]
struct TangledLights(FxHashMap<ID, FxHashSet<ID>>);

#[parse_from(map((), |tangled_lights: TangledLights| tangled_lights.untangle()))]
struct Input(Grid<ID>);

fn complete_graph(input: FxHashMap<u16, Vec<u16>>) -> FxHashMap<ID, FxHashSet<ID>> {
    with_default(|output: &mut FxHashMap<ID, FxHashSet<ID>>| {
        for (from, to) in input.iter() {
            for to in to {
                output.entry(*from).or_default().insert(*to);
                output.entry(*to).or_default().insert(*from);
            }
        }
    })
}

impl TangledLights {
    fn remove_link(&mut self, from: u16, to: Option<u16>) {
        if let Some(to) = to {
            self.0.get_mut(&from).unwrap().remove(&to);
            self.0.get_mut(&to).unwrap().remove(&from);
        }
    }

    fn untangle(mut self) -> Grid<ID> {
        let size = self.0.len().isqrt() as i32; // We just assume that it's square and it fits
        with(Grid::new_empty(size, size), |grid| {
            grid[(0, 0)] = *self.0.iter().find(|(_, to)| to.len() == 2).unwrap().0; // Pick a random corner

            let mut todo = std::collections::VecDeque::<Location>::new();
            todo.push_back(point2(0, 1));
            todo.push_back(point2(1, 0));

            while let Some(loc) = todo.pop_front() {
                if grid.get(loc).is_some() {
                    let north_id = grid.get(loc + North).copied();
                    let west_id = grid.get(loc + West).copied();
                    todo.push_back(loc + East);

                    let next_id = if let Some(north_id) = north_id {
                        if let Some(west_id) = west_id {
                            *self.0[&north_id].intersection(&self.0[&west_id]).unwrap_single()
                        } else {
                            todo.push_back(loc + South); // On the left side, make sure we also explore next lines
                            *(&self.0[&north_id]).unwrap_next() // This will pick a random one for the first
                        }
                    } else {
                        *(&self.0[&west_id.unwrap()]).unwrap_single()
                    };

                    grid[loc] = next_id;
                    self.remove_link(next_id, north_id);
                    self.remove_link(next_id, west_id);
                }
            }
        })
    }
}

fn calculate_part1(input: &Input) -> u16 {
    let grid = &input.0;
    grid[(grid.width() / 2, grid.height() / 2)]
}

fn calculate_part2(input: &Input) -> Location {
    let (target_locations, target_id) = if input.0.width() == 3 {
        ([point2(11, 20), point2(10, 22), point2(12, 20)], 7)
    } else {
        ([point2(47, 30), point2(29, 59), point2(56, 35)], 2026)
    };

    let rel_target_1: Vector<2, f64> = (target_locations[1] - target_locations[0]).cast();
    let rel_target_2: Vector<2, f64> = (target_locations[2] - target_locations[0]).cast();
    let determinant = rel_target_2.cross(rel_target_1);
    let inverse_matrix = vector2(
        vector2(rel_target_2.y(), -rel_target_1.y()) / determinant,
        vector2(-rel_target_2.x(), rel_target_1.x()) / determinant,
    );

    let curr_locations = [1, 2, 3].map(|id| input.0.find(|&cell| cell == id).unwrap());
    let rel_curr_1: Vector<2, f64> = (curr_locations[1] - curr_locations[0]).cast();
    let rel_curr_2: Vector<2, f64> = (curr_locations[2] - curr_locations[0]).cast();
    let rotate_matrix = vector2(inverse_matrix * rel_curr_1, inverse_matrix * rel_curr_2);

    let rel_target = (input.0.find(|&cell| cell == target_id).unwrap() - curr_locations[0]).cast();
    target_locations[0] + (rotate_matrix * rel_target).map(|v| v.round() as i32)
}

day_main!(Input);

day_test!( 6, example => 6, (12, 22).into() );
day_test!( 6 => 1625, (27,54).into() );
