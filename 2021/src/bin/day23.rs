use Amphipod::*;
use advent_lib::{
    builder::with,
    parsing::*,
    search::{SearchGraph, SearchGraphWithGoal, a_star_search},
    *,
};
use smallvec::SmallVec;

#[parse_from(delimited(("#############", newline), (
    delimited("#", many_array(), ("#", newline)),
    map(
        many_array_with(delimited((space0, many1("#")), separated_array("#"), (many1("#"), newline))),
        |lines: [[Amphipod; 4]; D]| {
            with([[Empty; D]; 4], |rooms| {
                for (room_ix, room) in rooms.iter_mut().enumerate() {
                    for (depth_ix, room_spot) in room.iter_mut().enumerate() {
                        *room_spot = lines[depth_ix][room_ix];
                    }
                }
            })
        },
    )),
"  #########"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Maze<const D: usize> {
    hallway: [Amphipod; 11],
    rooms: [[Amphipod; D]; 4],
}

#[derive(Default, FromRepr, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
#[getter(cost, u64)]
#[getter(room_ix, usize)]
enum Amphipod {
    #[default]
    #[cost = 0]
    #[room_ix = unreachable!("Empty should never be moved")]
    Empty = b'.',
    #[cost = 1]
    #[room_ix = 0]
    Amber = b'A',
    #[cost = 10]
    #[room_ix = 1]
    Bronze = b'B',
    #[cost = 100]
    #[room_ix = 2]
    Copper = b'C',
    #[cost = 1000]
    #[room_ix = 3]
    Desert = b'D',
}

struct ExploreMaze<const D: usize> {}

impl<const D: usize> SearchGraph for ExploreMaze<D> {
    type Node = Maze<D>;
    type Score = u64;

    fn neighbours(&self, maze: &Self::Node) -> impl IntoIterator<Item = (Self::Node, Self::Score)> {
        with(SmallVec::new(), |results| {
            find_moves_from_hallway_into_rooms(results, maze);
            if results.is_empty() {
                find_moves_from_rooms_into_hallway(results, maze);
            }
        })
    }

    fn expected_state_size(&self) -> usize {
        25usize.pow(4)
    }
}

type Neighbours<const D: usize> = SmallVec<[(Maze<D>, u64); 12]>;

fn find_moves_from_hallway_into_rooms<const D: usize>(results: &mut Neighbours<D>, maze: &Maze<D>) {
    for (hallway_ix, amphipod) in maze
        .hallway
        .into_iter()
        .enumerate()
        .filter(|&(_, a)| a != Empty)
    {
        let room_ix = amphipod.get_room_ix();
        let hallway_ix_above_room = room_ix * 2 + 2;
        let hallway_move_ixs = if hallway_ix_above_room > hallway_ix {
            (hallway_ix + 1)..(hallway_ix_above_room + 1)
        } else {
            hallway_ix_above_room..hallway_ix
        };

        if maze.hallway[hallway_move_ixs.clone()]
            .iter()
            .all(|a| *a == Empty)
        {
            for in_room_ix in (0..D).rev() {
                match maze.rooms[room_ix][in_room_ix] {
                    Empty => {
                        // Found an empty space in the room; move the amphipod into it
                        let mut next_maze = *maze;
                        next_maze.rooms[room_ix][in_room_ix] = amphipod;
                        next_maze.hallway[hallway_ix] = Empty;
                        let cost =
                            (hallway_move_ixs.len() + in_room_ix + 1) as u64 * amphipod.get_cost();
                        results.push((next_maze, cost));
                        break;
                    }
                    found if found != amphipod => break, // Room still contains a wrong type, can't move into the room
                    _ => continue,
                }
            }
        }
    }
}

fn find_moves_from_rooms_into_hallway<const D: usize>(results: &mut Neighbours<D>, maze: &Maze<D>) {
    for (room_ix, wanted_amphipod) in [(0, Amber), (1, Bronze), (2, Copper), (3, Desert)] {
        let mut room_iter = maze.rooms[room_ix]
            .iter()
            .enumerate()
            .skip_while(|&(_, &p)| p == Empty);
        if let Some((in_room_ix, &ap)) = room_iter.next()
            && (ap != wanted_amphipod || room_iter.any(|(_, &ap)| ap != wanted_amphipod))
        {
            let above_room_ix = room_ix * 2 + 2;

            let mut generate_next_maze = |hallway_ix: usize| {
                let mut next_maze = *maze;
                next_maze.rooms[room_ix][in_room_ix] = Empty;
                next_maze.hallway[hallway_ix] = ap;
                results.push((
                    next_maze,
                    ((in_room_ix + 1 + hallway_ix.abs_diff(above_room_ix)) as u64 * ap.get_cost()),
                ));
            };

            (0..above_room_ix)
                .rev()
                .take_while(|&ix| maze.hallway[ix] == Empty)
                .filter(|ix| ![2, 4, 6].contains(ix))
                .for_each(&mut generate_next_maze);

            (above_room_ix + 1..11)
                .take_while(|&ix| maze.hallway[ix] == Empty)
                .filter(|ix| ![4, 6, 8].contains(ix))
                .for_each(&mut generate_next_maze);
        }
    }
}

impl<const D: usize> SearchGraphWithGoal for ExploreMaze<D> {
    fn is_goal(&self, maze: &Self::Node) -> bool {
        maze.hallway.iter().all(|p| *p == Empty)
            && maze.rooms[0].iter().all(|p| *p == Amber)
            && maze.rooms[1].iter().all(|p| *p == Bronze)
            && maze.rooms[2].iter().all(|p| *p == Copper)
            && maze.rooms[3].iter().all(|p| *p == Desert)
    }

    fn heuristic(&self, maze: &Self::Node) -> Self::Score {
        let mut score = 0u64;
        for (room_ix, wanted_amphipod) in [(0, Amber), (1, Bronze), (2, Copper), (3, Desert)] {
            for (depth, amphipod) in maze.rooms[room_ix].iter().enumerate() {
                if *amphipod != wanted_amphipod {
                    score += (depth + 4) as u64 * amphipod.get_cost();
                }
            }
        }
        for amphipod in maze.hallway.iter() {
            score += 2 * amphipod.get_cost();
        }
        score
    }
}

fn calculate<const D: usize>(input: &Maze<D>) -> u64 {
    let path = a_star_search(&ExploreMaze::<D> {}, *input).expect("Did not find a path");
    path.first().expect("Steps").1
}

fn calculate_part1(input: &Maze<2>) -> u64 {
    calculate(input)
}

fn calculate_part2(input: &Maze<2>) -> u64 {
    calculate(&Maze {
        hallway: input.hallway,
        rooms: [
            [input.rooms[0][0], Desert, Desert, input.rooms[0][1]],
            [input.rooms[1][0], Copper, Bronze, input.rooms[1][1]],
            [input.rooms[2][0], Bronze, Amber, input.rooms[2][1]],
            [input.rooms[3][0], Amber, Copper, input.rooms[3][1]],
        ],
    })
}

day_main!(Maze<2>);

day_test!( 23, example => 12521, 44169 );
day_test!( 23 => 15538, 47258 );
