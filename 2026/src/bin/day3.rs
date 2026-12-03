use advent_lib::{grid::FillField::*, *};

type Grid = advent_lib::grid::Grid<advent_lib::grid::FillField>;

fn calculate_part1(grid: &Grid) -> usize {
    let width = grid.width();
    let height = grid.height();
    grid.entries()
        .filter(|(_, f)| f == &&Filled)
        .map(|(p, _)| {
            let max = std::cmp::min(width - p.x(), height - p.y());
            (1..max)
                .filter(|&size| {
                    grid[p + (size, 0)] == Filled
                        && grid[p + (size, size)] == Filled
                        && grid[p + (0, size)] == Filled
                })
                .count()
        })
        .sum()
}

fn calculate_part2(grid: &Grid) -> usize {
    let width = grid.width();
    grid.entries()
        .filter(|(_, f)| f == &&Filled)
        .map(|(p, _)| {
            (0..=p.y())
                .map(|dy| {
                    (1..width - p.x())
                        .filter(|&dx| {
                            grid.get(p + (dx, -dy)) == Some(&Filled)
                                && grid.get(p + (dy, dx)) == Some(&Filled)
                                && grid.get(p + (dx + dy, dx - dy)) == Some(&Filled)
                        })
                        .count()
                })
                .sum::<usize>()
        })
        .sum()
}

day_main!(Grid);

day_test!( 3, example1 => 1, 5 );
day_test!( 3, example2 => 2, 3 );
day_test!( 3, example3 => 30, 50 );
day_test!( 3, example4 => 0, 1 );
day_test!( 3, example5 => 0, 6 );
day_test!( 3, example6 => 91, 196 );
day_test!( 3 => 300, 1219 );
