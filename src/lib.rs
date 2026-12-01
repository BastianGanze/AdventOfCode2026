pub use itertools::Itertools;

use std::fmt::Display;
use std::time::{Duration, Instant};

pub fn run<P, A: Display, B: Display>(
    input: &str,
    parse: impl Fn(&str) -> P,
    part_1: impl Fn(&P) -> A,
    part_2: impl Fn(&P) -> B,
) {
    if input.trim().is_empty() {
        eprintln!("warning: input.txt is empty, run `cargo aoc new <day>` to download it");
    }

    let (parsed, parse_time) = timed(|| parse(input));
    println!("Parse     ({})", format_duration(parse_time));

    let (answer, time) = timed(|| part_1(&parsed));
    println!("Part 1: {answer}   ({})", format_duration(time));

    let (answer, time) = timed(|| part_2(&parsed));
    println!("Part 2: {answer}   ({})", format_duration(time));
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let value = f();
    (value, start.elapsed())
}

fn format_duration(d: Duration) -> String {
    let micros = d.as_secs_f64() * 1e6;
    match micros {
        m if m < 1_000.0 => format!("{m:.1}µs"),
        m if m < 1_000_000.0 => format!("{:.2}ms", m / 1_000.0),
        m => format!("{:.3}s", m / 1_000_000.0),
    }
}

pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

pub fn lcm(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 { 0 } else { a / gcd(a, b) * b }
}

pub fn ints(s: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let mut current: Option<i64> = None;
    let mut negative = false;
    let mut prev = '\0';
    for c in s.chars() {
        if let Some(digit) = c.to_digit(10) {
            if current.is_none() {
                negative = prev == '-';
            }
            current = Some(current.unwrap_or(0) * 10 + digit as i64);
        } else if let Some(n) = current.take() {
            out.push(if negative { -n } else { n });
        }
        prev = c;
    }
    if let Some(n) = current {
        out.push(if negative { -n } else { n });
    }
    out
}

pub fn grid(s: &str) -> Vec<Vec<u8>> {
    s.lines().map(|l| l.bytes().collect()).collect()
}

pub const DIRS_4: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

pub const DIRS_8: [(isize, isize); 8] = [
    (-1, -1), (-1, 0), (-1, 1),
    (0, -1),           (0, 1),
    (1, -1),  (1, 0),  (1, 1),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcd_lcm() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(0, 12), 12);
        assert_eq!(lcm(4, 6), 12);
    }

    #[test]
    fn ints_parses_signs() {
        assert_eq!(ints("x=3, y=-12 z=a-4b5"), vec![3, -12, -4, 5]);
        assert_eq!(ints("no numbers"), Vec::<i64>::new());
    }
}

#[doc(hidden)]
pub use paste as __paste;

// Taken from https://git.kageru.moe/kageru/advent-of-code/src/branch/master/2024/src/teststuff.rs
#[macro_export]
macro_rules! test_and_bench {
    (
        $($tin: ident == $ti: expr),+;
        for tests: {
            $($part: ident: { $($tpi: expr $(,$ati: expr)* => $to: expr),+$(,)? }),*$(,)?
        },
        $(unittests: {
            $($unittest: ident: { $($($utpi: expr),+ => $uto: expr),+$(,)? }),*$(,)?
        },)?
        bench1$(($bi1: literal))? == $b1: expr,
        bench2$(($bi2: literal))? == $b2: expr,
        bench_parse: $input_fn: expr => $it: expr$(,)?
    ) => {
        #[cfg(test)]
        mod tests {
            extern crate test;
            use super::*;

            $(
            const $tin: &str = $ti;
            )+

            $($($($crate::__paste::paste! {
                #[test]
                fn [<$unittest _test_ $uto:lower>]() {
                    assert_eq!($unittest($($utpi),+), $uto);
                }
            })+)*)?
            $($($crate::__paste::paste! {
                #[test]
                fn [<$part _test_ $to:lower>]() {
                    let input = parse($tpi);
                    assert_eq!($part(&input, $($ati),*), $to);
                }
            })+)*
            $crate::bench!(part_1($($bi1)?) == $b1);
            $crate::bench!(part_2($($bi2)?) == $b2);
            #[cfg(not(debug_assertions))]
            #[bench]
            fn bench_input_parsing(b: &mut test::Bencher) {
                b.iter(|| assert_eq!($input_fn(parse(test::black_box(&MAIN_INPUT))), $it));
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! bench {
    ($part: ident($($bi: literal)?) == $expected:expr) => {
        $crate::__paste::paste! {
            #[cfg(not(debug_assertions))]
            #[bench]
            fn [<$part _bench>](b: &mut test::Bencher) {
                let input = parse(&MAIN_INPUT);
                b.iter(|| assert_eq!($part(test::black_box(&input)$(, $bi)?), $expected));
            }
        }
    };
}
