// Advent of Code 2026 - Day 02
// https://adventofcode.com/2026/day/2
#![cfg_attr(test, feature(test))]

use std::collections::HashMap;
#[allow(unused_imports)]
use utils::*;

type Solution = u64;
pub type ParseOutput = String;
const MAIN_INPUT: &str = include_str!("input.txt");
const DISTANCE_TO_NEXT: [[Solution; 6]; 6] = [
[6_u64, 1_u64, 2_u64, 3_u64, 4_u64, 5_u64], // r
[5_u64, 6_u64, 1_u64, 2_u64, 3_u64, 4_u64], // o
[4_u64, 5_u64, 6_u64, 1_u64, 2_u64, 3_u64], // y
[3_u64, 4_u64, 5_u64, 6_u64, 1_u64, 2_u64], // g
[2_u64, 3_u64, 4_u64, 5_u64, 6_u64, 1_u64], // b
[1_u64, 2_u64, 3_u64, 4_u64, 5_u64, 6_u64], // v
];

pub fn parse(file: &str) -> ParseOutput {
    file.to_string()
}

fn part_1(input: &ParseOutput) -> Solution {
    let mut current_pos = 0;
    let mut total_distance = 0;
    for next_instruction_char in input.chars() {
        let next_instruction = color_to_index(next_instruction_char);
        total_distance = total_distance + DISTANCE_TO_NEXT[current_pos][next_instruction];
        current_pos = next_instruction;
    }
    total_distance
}

fn color_to_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        oh_no => panic!("Undefined char! %{}", oh_no)
    }
}

fn part_2(input: &ParseOutput) -> Solution {
    let mut remaining_instructions: HashMap<usize, Solution> = HashMap::new();
    let mut total_distance = 0;
    for next_instruction_char in input.chars() {
        *remaining_instructions.entry(color_to_index(next_instruction_char)).or_insert(0) += 1
    }
    let mut current_pos = 0_usize;
    for _ in input.chars() {
        if let Some(next_instruction) = get_next_best_distance_instruction_from_set(&mut remaining_instructions, current_pos) {
            total_distance = total_distance + DISTANCE_TO_NEXT[current_pos][next_instruction];
            current_pos = next_instruction;
        }
    }
    total_distance
}

fn get_next_best_distance_instruction_from_set(remaining_instructions: &mut HashMap<usize, Solution>, current_instruction: usize) -> Option<usize> {
    let mut best_guess = current_instruction;
    let mut best_option = None;
    while best_option.is_none() {
        if let Some(ins) = remaining_instructions.get(&best_guess) {
            if *ins > 0 {
                best_option = Some(best_guess);
                break;
            }
        }
        best_guess = if best_guess == 0 {5} else {best_guess - 1};
    }
    if let Some(best_guess) = best_option {
        *remaining_instructions.entry(best_guess).or_insert(0) -= 1;
    }
    best_option
}

fn main() {
    run(MAIN_INPUT, parse, part_1, part_2);
}

test_and_bench! {
    TEST_INPUT == include_str!("example.txt");
    for tests: {
        part_1: { TEST_INPUT => 16 },
        part_2: { TEST_INPUT => 32 },
    },
    bench1 == 3544,
    bench2 == 5683,
    bench_parse: |_| 1 => 1,
}
