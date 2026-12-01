// Advent of Code 2026 - Day 01
// https://adventofcode.com/2026/day/1
#![cfg_attr(test, feature(test))]

use std::collections::HashMap;
#[allow(unused_imports)]
use utils::*;

type Solution = u64;
pub type ParseOutput = Vec<Solution>;
const MAIN_INPUT: &str = include_str!("input.txt");

pub fn parse(file: &str) -> ParseOutput {
    file.lines().map(|l| l.parse().unwrap()).collect()
}

fn part_1(input: &ParseOutput) -> Solution {
    let mut map: HashMap<Solution, Solution> = HashMap::new();
    for i in input {
        let e = map.entry(*i).or_insert(0);
        *e = *e + 1;
    }
    let mut o: Vec<(&Solution, &Solution)> = map.iter().map(|(k, v)| (v, k)).collect();
    o.sort();
    o.reverse();
    *o.get(0).unwrap().1 * *o.get(1).unwrap().1 * *o.get(2).unwrap().1
}

fn part_2(input: &ParseOutput) -> Solution {
    let mut map: HashMap<Solution, Solution> = HashMap::new();
    for i in input {
        let e = map.entry(*i).or_insert(0);
        *e = *e + 1;
    }
    let mut o: Vec<(&Solution, &Solution)> = map.iter().map(|(k, v)| (v, k)).collect();
    o.sort();
    *o.get(0).unwrap().1 * *o.get(1).unwrap().1 * *o.get(2).unwrap().1
}

fn main() {
    run(MAIN_INPUT, parse, part_1, part_2);
}

test_and_bench! {
    TEST_INPUT == include_str!("example.txt");
    for tests: {
        part_1: { TEST_INPUT => 186276 },
        part_2: { TEST_INPUT => 193050 },
    },
    bench1 == 66505852,
    bench2 == 192262290,
    bench_parse: |v: ParseOutput| v.len() => 1977,
}
