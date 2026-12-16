use advent_lib::{direction::Direction::*, direction::*, grid::*, *};
use std::ops::{Index, IndexMut};

#[repr(u8)]
#[derive(FromRepr, PartialEq, Clone, Copy)]
#[getter(directions, Option<[Direction; 2]>)]
enum Tile {
    #[directions=None]
    Blocked = b'#',
    #[directions=None]
    Damaged = b'.',
    #[directions=Some([North, South])]
    Vertical = b'|',
    #[directions=Some([East, West])]
    Horizontal = b'-',
    #[directions=Some([South, East])]
    SouthEast = b'F',
    #[directions=Some([South, West])]
    SouthWest = b'7',
    #[directions=Some([North, East])]
    NorthEast = b'L',
    #[directions=Some([North, West])]
    NorthWest = b'J',
}

impl Tile {
    /// Whether this (undamaged) trace connects in the given direction.
    fn connects(self, dir: Direction) -> Edge {
        if self.get_directions().is_some_and(|dirs| dirs.contains(&dir)) {
            Edge::On
        } else {
            Edge::Off
        }
    }
}

#[parse_from]
struct Input(Grid<Tile>);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Edge {
    Unknown,
    On,
    Off,
}

/// The four edges of a cell, indexed by direction.
#[derive(Clone, Copy)]
struct Edges([Edge; 4]);

impl Index<Direction> for Edges {
    type Output = Edge;

    fn index(&self, index: Direction) -> &Self::Output {
        &self.0[index as usize]
    }
}

impl IndexMut<Direction> for Edges {
    fn index_mut(&mut self, index: Direction) -> &mut Self::Output {
        &mut self.0[index as usize]
    }
}

impl Edges {
    fn count(&self, edge: Edge) -> usize {
        self.0.iter().filter(|&&e| e == edge).count()
    }

    fn directions(&self, edge: Edge) -> impl Iterator<Item = Direction> + '_ {
        Direction::ALL.into_iter().filter(move |&dir| self[dir] == edge)
    }

    fn get_print_cost(&self) -> Option<u64> {
        let on = |dir| self[dir] == Edge::On;
        match (on(North), on(East), on(South), on(West)) {
            (true, false, true, false) => Some(2),  // |
            (false, true, false, true) => Some(3),  // -
            (false, true, true, false) => Some(5),  // F
            (false, false, true, true) => Some(7),  // 7
            (true, true, false, false) => Some(11), // L
            (true, false, false, true) => Some(13), // J
            _ => None,
        }
    }
}

struct Contradiction;
type Res<T = ()> = Result<T, Contradiction>;

/// The mainboard: which tiles hold a trace, and what we know about each connection.
#[derive(Clone)]
struct Board {
    /// The edges for each tile; blocked tiles and the board border only have Off edges.
    edges: Grid<Edges>,
    /// The number of open tiles in the input, which all need to be part of the loop.
    open_count: usize,
}

impl Board {
    /// The board from the input: edges of the traces we have are known, the rest is unknown.
    fn new(tiles: &Grid<Tile>) -> Self {
        let tile = |loc| tiles.get(loc).copied().unwrap_or(Tile::Blocked);
        let edge = |loc, dir: Direction| match (tile(loc), tile(loc + dir)) {
            (Tile::Blocked, _) | (_, Tile::Blocked) => Edge::Off,
            (Tile::Damaged, Tile::Damaged) => Edge::Unknown,
            (Tile::Damaged, there) => there.connects(-dir),
            (here, _) => here.connects(dir),
        };
        Board {
            edges: tiles.map_entries(|loc, _| Edges(Direction::ALL.map(|dir| edge(loc, dir)))),
            open_count: tiles.values().filter(|&&t| t != Tile::Blocked).count(),
        }
    }

    /// The most constrained undecided edge: on the tile with the fewest unknown edges.
    fn edge_to_guess(&self) -> Option<(Location, Direction)> {
        let loc = self
            .edges
            .locations()
            .filter(|&loc| self.edges[loc].count(Edge::Unknown) > 0)
            .min_by_key(|&loc| self.edges[loc].count(Edge::Unknown))?;
        Some((loc, self.edges[loc].directions(Edge::Unknown).next()?))
    }

    /// Follows the trace from `start` in direction `dir` (which must be On) until it reaches a
    /// loose end, or comes back to `start` when the trace is a loop.
    /// Returns where it ended and how many connections it followed.
    fn follow(&self, start: Location, dir: Direction) -> (Location, usize) {
        let (mut loc, mut came_from, mut steps) = (start + dir, -dir, 1);
        while loc != start {
            let Some(next) = self.edges[loc].directions(Edge::On).find(|&d| d != came_from) else {
                break; // A loose end
            };
            loc = loc + next;
            came_from = -next;
            steps += 1;
        }
        (loc, steps)
    }

    fn print_time(&self) -> u64 {
        self.edges
            .locations()
            .filter_map(|loc| {
                let cost = self.edges[loc].get_print_cost()?;
                Some(cost * (1 + loc.y() as u64 + 1000 * loc.x() as u64))
            })
            .sum()
    }
}

/// Tiles that changed, and should be checked again by the rules.
type Worklist = Vec<Location>;

/// A deduction rule that looks at a single tile and may decide some of its edges.
type Rule = fn(&mut Board, Location, &mut Worklist) -> Res;

const PART1_RULES: &[Rule] = &[Board::degree_rule];
const PART2_RULES: &[Rule] = &[Board::degree_rule, Board::no_small_loop_rule];

/// Deductions: every edge that gets set puts the affected tiles on the worklist, and
/// `run` keeps applying the rules to those tiles until nothing changes anymore.
impl Board {
    /// Sets an edge. Fails if that conflicts with what we already know, would give a tile
    /// more than two connections, or would close a loop that isn't the full one.
    fn set_edge(
        &mut self,
        a: Location,
        dir: Direction,
        value: Edge,
        worklist: &mut Worklist,
    ) -> Res {
        let current = self.edges[a][dir];
        if current == value {
            return Ok(());
        }
        if current != Edge::Unknown {
            return Err(Contradiction);
        }
        let b = a + dir;
        if value == Edge::On
            && (self.edges[a].count(Edge::On) >= 2 || self.edges[b].count(Edge::On) >= 2)
        {
            return Err(Contradiction);
        }
        self.edges[a][dir] = value;
        self.edges[b][-dir] = value;
        worklist.extend([a, b]);
        if value == Edge::On {
            let (end, steps) = self.follow(a, dir);
            if end != a {
                // The trace got longer, so both of its loose ends need to be checked again
                worklist.extend([end, self.follow(b, -dir).0]);
            } else if steps != self.open_count {
                return Err(Contradiction); // We closed a loop that isn't the full one
            }
        }
        Ok(())
    }

    fn run(&mut self, rules: &[Rule], mut worklist: Worklist) -> Res {
        while let Some(loc) = worklist.pop() {
            for rule in rules {
                rule(self, loc, &mut worklist)?;
            }
        }
        Ok(())
    }

    /// Every trace connects in exactly two directions.
    fn degree_rule(&mut self, loc: Location, worklist: &mut Worklist) -> Res {
        let edges = self.edges[loc];
        let on = edges.count(Edge::On);
        let possible = on + edges.count(Edge::Unknown);
        if on > 2 || possible < 2 {
            return Err(Contradiction);
        }
        let value = match (on, possible) {
            (2, _) => Edge::Off,
            (_, 2) => Edge::On,
            _ => return Ok(()),
        };
        for dir in edges.directions(Edge::Unknown) {
            self.set_edge(loc, dir, value, worklist)?;
        }
        Ok(())
    }

    /// A loose end can't connect back to its own piece, as that would close a small loop.
    fn no_small_loop_rule(&mut self, loc: Location, worklist: &mut Worklist) -> Res {
        let edges = self.edges[loc];
        let mut on = edges.directions(Edge::On);
        let (Some(dir), None) = (on.next(), on.next()) else {
            return Ok(()); // Not a loose end
        };
        let (other_end, steps) = self.follow(loc, dir);
        if steps + 1 == self.open_count {
            return Ok(()); // The trace covers all tiles, so closing it makes the full loop
        }
        for dir in edges.directions(Edge::Unknown) {
            if loc + dir == other_end {
                self.set_edge(loc, dir, Edge::Off, worklist)?;
            }
        }
        Ok(())
    }
}

/// The board as far as it can be deduced from the input with the given rules.
fn deduce(tiles: &Grid<Tile>, rules: &[Rule]) -> Res<Board> {
    let mut board = Board::new(tiles);
    board.run(rules, tiles.locations_where_eq(&Tile::Damaged).collect())?;
    Ok(board)
}

/// Completes the board into one big loop, guessing an edge whenever the rules get stuck.
fn solve(board: Board) -> Option<Board> {
    let Some((loc, dir)) = board.edge_to_guess() else {
        return Some(board); // Everything is decided
    };
    [Edge::On, Edge::Off].into_iter().find_map(|value| {
        let mut branch = board.clone();
        let mut worklist = Worklist::new();
        branch.set_edge(loc, dir, value, &mut worklist).ok()?;
        branch.run(PART2_RULES, worklist).ok()?;
        solve(branch)
    })
}

fn calculate_part1(input: &Input) -> u64 {
    let board = deduce(&input.0, PART1_RULES).ok().expect("Contradiction in input");
    board.print_time()
}

fn calculate_part2(input: &Input) -> u64 {
    let board = deduce(&input.0, PART2_RULES).ok().expect("Contradiction in input");
    solve(board).expect("No solution found").print_time()
}

day_main!(Input);

day_test!( 9, example => 1853455, 2663193 );
day_test!( 9 => 7954081123, 8755180881 );
