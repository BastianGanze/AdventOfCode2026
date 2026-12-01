# Advent of Code 2026 — Rust

Uses a pinned nightly (`rust-toolchain.toml`) for `#[bench]`; rustup installs it automatically.

## Setup (once)

```sh
cp .env.example .env   # paste your adventofcode.com `session` cookie into AOC_SESSION
```

Cookie: log in on adventofcode.com → DevTools → Application/Storage → Cookies → `session`.

## Daily loop

Every command takes an optional day (default: today) and `-y <year>` for older events.

```sh
cargo aoc new          # scaffold today's day (or: cargo aoc new 3)
cargo aoc test         # example tests (example.txt), println! output visible
cargo aoc run          # real input, release mode, with timings
cargo aoc bench        # benchmarks (parse, part 1, part 2)
cargo aoc submit 3 1   # run + submit part 1 (or: cargo aoc submit 3 1 <answer>)
```

Extra arguments are passed on, e.g. `cargo aoc test 3 part_1` runs only part 1's tests.

`cargo aoc new <day>` creates and registers (`[[bin]]` in Cargo.toml):

```
src/bin/2026/03/
├── main.rs       # from src/bin/aoc/day.rs.template, uses test_and_bench!
├── input.txt     # your puzzle input (gitignored)
└── example.txt   # first example block from the puzzle page
```

Re-running it never overwrites `main.rs`; it only fills `input.txt` / `example.txt` if they are empty
(e.g. after cloning, since inputs are not committed). Delete a day's folder and the next `cargo aoc`
call removes its `[[bin]]` entry. The CLI itself lives in `tools/aoc`.

## test_and_bench!

```rust
test_and_bench! {
    TEST_INPUT == include_str!("example.txt"),
    TEST_INPUT_2 == "inline\nexample";
    for tests: {
        part_1: { TEST_INPUT => 11 },
        part_2: { TEST_INPUT_2 => 31 },
    },
    bench1 == 1341714,      // real answers, asserted while benchmarking
    bench2 == 27384707,
    bench_parse: |v: ParseOutput| v.len() => 1000,
}
```

Note the `;` after the input list. Shared helpers (`run`, `ints`, `grid`, `DIRS_4`, `DIRS_8`,
`gcd`, `lcm`, `Itertools`) live in `src/lib.rs`.

## Older events (practice)

```sh
cargo aoc new 1 -y 2025      # -> src/bin/2025/01/ (bin 2025_01)
cargo aoc test 1 -y 2025
cargo aoc submit 1 1 -y 2025
```

Or put `AOC_YEAR=2025` in `.env` to make it the default.
