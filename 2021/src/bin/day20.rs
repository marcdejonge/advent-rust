#![feature(test)]

use advent_lib::grid::FillField as Field;
use advent_lib::{geometry::vector2, grid::Grid, parsing::double_line_ending, *};
use nom_parse_macros::parse_from;

#[parse_from(separated_pair((), double_line_ending, ()))]
struct Input {
    mapping: Mapping,
    image: Image,
}

#[parse_from(many1(()))]
struct Mapping(Vec<Field>);

#[derive(Clone)]
#[parse_from]
struct Image {
    grid: Grid<Field>,
    #[derived(Field::Empty)]
    outside: Field,
}

impl Image {
    fn next(&self, mapping: &Mapping) -> Image {
        let mut next_grid = Grid::new_empty(self.grid.width() + 2, self.grid.height() + 2);

        next_grid.entries_mut().for_each(|(loc, v)| {
            let mut ix = 0;
            let mut check_field = |x: i32, y: i32| {
                let field = self
                    .grid
                    .get(loc + vector2(x - 1, y - 1))
                    .copied()
                    .unwrap_or(self.outside);
                if field == Field::Filled {
                    let shift = (1 - y) * 3 + (1 - x);
                    ix |= 1 << shift;
                }
            };
            for y in [-1, 0, 1] {
                for x in [-1, 0, 1] {
                    check_field(x, y);
                }
            }

            *v = mapping.0.get(ix).copied().unwrap_or_default();
        });

        Image {
            grid: next_grid,
            outside: if self.outside == Field::Empty {
                mapping.0[0]
            } else {
                mapping.0[511]
            },
        }
    }

    fn lit_count(&self) -> usize {
        self.grid
            .entries()
            .filter(|(_, v)| v == &&Field::Filled)
            .count()
    }
}

fn calculate_part1(input: &Input) -> usize {
    let image = input.image.next(&input.mapping);
    let image = image.next(&input.mapping);
    image.lit_count()
}

fn calculate_part2(input: &Input) -> usize {
    let mut image = input.image.clone();

    #[cfg(not(feature = "render_image"))]
    for _ in 1..=50 {
        image = image.next(&input.mapping);
    }

    #[cfg(feature = "render_image")]
    for step in 1..=50 {
        image = image.next(&input.mapping);

        image
            .grid
            .render_to_image(&format!("day20_step_{}.png", step), |v| match v {
                Field::Empty => [0, 0, 0, 0],
                Field::Filled => [255, 255, 255, 255],
            });
    }

    image.lit_count()
}

day_main!(Input);

day_test!( 20, example => 35, 3351 );
day_test!( 20 => 5461, 18226 );
