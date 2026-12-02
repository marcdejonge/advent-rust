use advent_lib::{iter_utils::IteratorUtils, *};

fn product(nrs: [(usize, &u32); 3]) -> u32 {
    nrs[0].1 * nrs[1].1 * nrs[2].1
}

fn calculate_part1(nrs: &[u32]) -> u32 {
    product(nrs.counts_fx().flip_pairs().max_n())
}

fn calculate_part2(nrs: &[u32]) -> u32 {
    product(nrs.counts_fx().flip_pairs().min_n())
}

day_main!(Vec<u32>);

day_test!( 1, example => 186276, 193050 );
day_test!( 1 => 182499840, 138043584 );
