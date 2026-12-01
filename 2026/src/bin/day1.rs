use advent_lib::{builder::with_default, iter_utils::IteratorUtils, *};
use std::collections::HashMap;

#[parse_from(map((), |input: Vec<u32>| {
    with_default(|map: &mut HashMap<u32, u32>| input.iter().for_each(|item| *map.entry(*item).or_insert(0) += 1))
}))]
struct Counter(HashMap<u32, u32>);

impl Counter {
    fn id_counters(&self) -> impl Iterator<Item = (u32, u32)> {
        self.0.iter().map(|(k, v)| (*v, *k))
    }
}

fn calculate_part1(counter: &Counter) -> u32 {
    counter.id_counters().max_n::<3>().iter().map(|(_, id)| *id).product()
}

fn calculate_part2(counter: &Counter) -> u32 {
    counter.id_counters().min_n::<3>().iter().map(|(_, id)| *id).product()
}

day_main!(Counter);

day_test!( 1, example => 186276, 193050 );
day_test!( 1 => 182499840, 138043584 );
