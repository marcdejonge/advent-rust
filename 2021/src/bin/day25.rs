use advent_lib::{
    geometry::{Vector, vector2},
    grid::Grid,
    *,
};

#[derive(FromRepr, Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Direction {
    None = b'.',
    East = b'>',
    South = b'v',
}

impl From<Direction> for Vector<2, i32> {
    fn from(value: Direction) -> Self {
        match value {
            Direction::None => vector2(0, 0),
            Direction::East => vector2(1, 0),
            Direction::South => vector2(0, 1),
        }
    }
}

fn apply_moves(grid: &Grid<Direction>, expect: Direction) -> (usize, Grid<Direction>) {
    let mut next = Grid::new_default(Direction::None, grid.width(), grid.height());
    let mut changes = 0;
    for loc in grid.locations() {
        let next_loc = loc + expect;
        let curr = *grid.get_infinite(loc);
        if curr == expect && grid.get_infinite(next_loc) == &Direction::None {
            *next.get_infinite_mut(next_loc) = curr;
            changes += 1;
        } else if curr != Direction::None {
            *next.get_infinite_mut(loc) = curr;
        }
    }
    (changes, next)
}

fn calculate_part1(grid: &Grid<Direction>) -> usize {
    let mut grid = grid.clone();
    let mut step = 0;

    loop {
        let (east_changes, next) = apply_moves(&grid, Direction::East);
        let (south_changes, next) = apply_moves(&next, Direction::South);
        grid = next;
        step += 1;

        #[cfg(feature = "render_image")]
        println!("After {step} steps:\n{grid:?}");
        if east_changes == 0 && south_changes == 0 {
            return step;
        }
    }
}

day_main!(Grid<Direction> 1);

day_test!( 25, example => 58 );
day_test!( 25 => 374 );
