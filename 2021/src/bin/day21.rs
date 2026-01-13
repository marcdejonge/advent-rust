#![feature(test)]

use advent_lib::*;
use fxhash::FxHashMap;
use nom_parse_macros::parse_from;

#[parse_from(match "Player 1 starting position: {}\nPlayer 2 starting position: {}")]
struct Input {
    player1_start: u32,
    player2_start: u32,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Player {
    position: u32,
    score: u32,
}

impl Player {
    fn new(start_pos: u32) -> Player {
        Player {
            position: start_pos,
            score: 0,
        }
    }

    fn step(&self, steps: u32) -> Player {
        let mut position = self.position + steps % 10;
        if position > 10 {
            position -= 10;
        }
        let score = self.score + position;
        Player { position, score }
    }

    fn throw_dice(&self, dice: &mut Dice) -> Player {
        self.step(dice.next() + dice.next() + dice.next())
    }
}

#[derive(Default, Clone, Copy)]
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 += 1;
        if self.0 > 100 {
            self.0 -= 100;
        }
        self.0
    }
}

fn calculate_part1(input: &Input) -> u32 {
    let mut p1 = Player::new(input.player1_start);
    let mut p2 = Player::new(input.player2_start);
    let mut dice = Dice::default();

    let mut rolls = 0;

    loop {
        p1 = p1.throw_dice(&mut dice);
        rolls += 1;

        if p1.score >= 1000 {
            return p2.score * rolls * 3;
        }

        p2 = p2.throw_dice(&mut dice);
        rolls += 1;

        if p2.score >= 1000 {
            return p1.score * rolls * 3;
        }
    }
}

struct Universes(FxHashMap<(Player, Player), (u64, u64)>);

impl Universes {
    fn new() -> Self {
        Universes(FxHashMap::default())
    }

    fn calc(&mut self, p1: Player, p2: Player) -> (u64, u64) {
        if p1.score >= 21 {
            return (1, 0);
        } else if p2.score >= 21 {
            return (0, 1);
        } else if let Some(result) = self.0.get(&(p1, p2)) {
            return *result;
        }

        // This is to represent all possible throws of 3 3-sided dice
        const OPTIONS: usize = 7;
        const THROWS: [u32; OPTIONS] = [3, 4, 5, 6, 7, 8, 9];
        const MULTIPLYER: [u64; OPTIONS] = [1, 3, 6, 7, 6, 3, 1];

        let mut total_universes = (0, 0);
        for ix in 0..OPTIONS {
            let next_p1 = p1.step(THROWS[ix]);
            let (p2_s, p1_s) = self.calc(p2, next_p1);
            total_universes.0 += MULTIPLYER[ix] * p1_s;
            total_universes.1 += MULTIPLYER[ix] * p2_s;
        }

        self.0.insert((p1, p2), total_universes);
        total_universes
    }
}

fn calculate_part2(input: &Input) -> u64 {
    let mut universes = Universes::new();
    let (p1_s, p2_s) = universes.calc(
        Player::new(input.player1_start),
        Player::new(input.player2_start),
    );
    p1_s.max(p2_s)
}

day_main!(Input);

day_test!( 21, example => 739785, 444356092776315 );
day_test!( 21 => 1004670, 492043106122795 );
