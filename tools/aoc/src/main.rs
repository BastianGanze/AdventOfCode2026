//! Vibeslopped Advent of Code helper, see `cargo aoc help`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_YEAR: i64 = 2026;
const TEMPLATE: &str = include_str!("day.rs.template");
const DEFAULT_USER_AGENT: &str = "aoc_2026 rust helper (ureq)";

fn main() -> ExitCode {
    dotenvy::dotenv().ok();
    let args = match take_year_flag(env::args().skip(1).collect()) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let rest = args.get(1..).unwrap_or_default();
    if let Err(e) = prune_missing_bins() {
        eprintln!("warning: {e}");
    }

    let result = match args.first().map(String::as_str) {
        Some("new") => cmd_new(rest),
        Some("test") => cmd_cargo("test", rest),
        Some("run") => cmd_cargo("run", rest),
        Some("bench") => cmd_cargo("bench", rest),
        Some("submit") => cmd_submit(rest),
        None | Some("help" | "-h" | "--help") => {
            print_help();
            Ok(())
        }
        Some(other) => Err(format!("unknown command `{other}` (try `cargo aoc help`)")),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    let year = year();
    println!(
        "Advent of Code {year} helper

USAGE (day defaults to today; add `--year 2025` / `-y 2025` for older events):
    cargo aoc new [day]                     Create src/bin/<year>/DD/ from the template, download
                                            input.txt and the first example (example.txt).
                                            Re-running only fetches what is missing.
    cargo aoc test [day] [filter...]        Run the example tests (cargo test)
    cargo aoc run [day]                     Run on the real input, release mode, with timings
    cargo aoc bench [day] [filter...]       Benchmark parse / part 1 / part 2 (cargo bench)
    cargo aoc submit [day] [part] [answer]  Submit an answer. Without a part it picks the first
                                            unsolved one; without an answer the day is run and
                                            its `Part N:` output is used.

Put your session cookie in .env as AOC_SESSION=... (see .env.example).
AOC_YEAR=2025 in the environment or .env works like --year 2025."
    );
}

// ---------------------------------------------------------------- new

fn cmd_new(args: &[String]) -> Result<(), String> {
    let year = year();
    let day = day_arg(args.first())?;
    let dir = day_dir(day);
    let session = session();

    fs::create_dir_all(&dir).map_err(|e| format!("creating {}: {e}", dir.display()))?;

    let example_txt = dir.join("example.txt");
    if non_empty_file(&example_txt) {
        println!("{} already exists", example_txt.display());
    } else {
        match fetch_example(day, session.as_deref()) {
            Ok(example) => {
                write(&example_txt, &example)?;
                println!("Fetched {} ({} lines)", example_txt.display(), example.lines().count());
            }
            Err(e) => {
                write(&example_txt, "")?;
                eprintln!("warning: could not fetch example: {e}");
                eprintln!("         paste it into {} yourself", example_txt.display());
            }
        }
    }

    let input_txt = dir.join("input.txt");
    if non_empty_file(&input_txt) {
        println!("{} already exists", input_txt.display());
    } else {
        let input = match &session {
            None => Err("no AOC_SESSION set in .env".to_string()),
            Some(s) => http_get(&format!("https://adventofcode.com/{year}/day/{day}/input"), Some(s)),
        };
        match input {
            Ok(input) => {
                write(&input_txt, &input)?;
                println!("Downloaded {}", input_txt.display());
            }
            Err(e) => {
                // An empty file keeps `include_str!` compiling; re-run later to fill it.
                write(&input_txt, "")?;
                eprintln!("warning: could not download input: {e}");
                eprintln!("         created an empty {}, re-run `cargo aoc new {day}` later", input_txt.display());
            }
        }
    }

    let main_rs = dir.join("main.rs");
    if main_rs.exists() {
        println!("{} already exists, leaving it alone", main_rs.display());
    } else {
        let code = TEMPLATE
            .replace("{{DAY}}", &format!("{day:02}"))
            .replace("{{DAY_NUM}}", &day.to_string())
            .replace("{{YEAR}}", &year.to_string())
            .replace("{{INPUT_LINES}}", &fs::read_to_string(&input_txt).map_or(0, |s| s.lines().count()).to_string());
        write(&main_rs, &code)?;
        println!("Created {}", main_rs.display());
    }

    register_bin(day)?;

    println!();
    println!("Puzzle: https://adventofcode.com/{year}/day/{day}");
    println!("Code:   {}", main_rs.display());
    let y = year_flag();
    println!("Test:   cargo aoc test {day}{y}");
    println!("Run:    cargo aoc run {day}{y}");
    println!("Bench:  cargo aoc bench {day}{y}");
    println!("Submit: cargo aoc submit {day}{y}");
    Ok(())
}

/// The first `<pre><code>` block on the puzzle page, which is usually the example input.
fn fetch_example(day: u8, session: Option<&str>) -> Result<String, String> {
    let year = year();
    let page = http_get(&format!("https://adventofcode.com/{year}/day/{day}"), session)?;
    let start = page.find("<pre><code>").ok_or("no <pre><code> block on the puzzle page")? + "<pre><code>".len();
    let end = page[start..].find("</code></pre>").ok_or("unterminated <pre><code> block")?;
    let text = decode_entities(&strip_tags(&page[start..start + end]));
    Ok(text.trim_end_matches('\n').to_string())
}

// ---------------------------------------------------------------- test / run / bench

/// `cargo aoc test|run|bench [day] [extra args...]` -> the matching cargo command for that day.
fn cmd_cargo(command: &str, args: &[String]) -> Result<(), String> {
    let (day, extra) = match args.first() {
        Some(first) if first.chars().all(|c| c.is_ascii_digit()) => (day_arg(Some(first))?, &args[1..]),
        _ => (day_arg(None)?, args),
    };
    if !day_dir(day).join("main.rs").exists() {
        return Err(format!("{} doesn't exist yet, run `cargo aoc new {day}{}`", day_rel_dir(day), year_flag()));
    }
    let bin = bin_name(day);
    let mut cargo_args = vec![command, "--bin", &bin];
    if command == "run" {
        cargo_args.extend(["--release", "--quiet", "--"]);
    }
    let status = cargo()
        .args(cargo_args)
        .args(extra)
        .status()
        .map_err(|e| format!("running cargo: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("cargo {command} --bin {bin} failed")) }
}

fn cargo() -> Command {
    let mut cmd = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.current_dir(root());
    cmd
}

/// The repository root (this tool lives in tools/aoc).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// ---------------------------------------------------------------- submit

fn cmd_submit(args: &[String]) -> Result<(), String> {
    let year = year();
    let day = day_arg(args.first())?;
    let session = session().ok_or("no AOC_SESSION set in .env")?;
    let part: u8 = match args.get(1).map(String::as_str) {
        Some("1") => 1,
        Some("2") => 2,
        Some(other) => return Err(format!("`{other}` is not a part (1 or 2)")),
        None => match solved_parts(day, &session)? {
            0 => 1,
            1 => 2,
            _ => {
                println!("Day {day} ({year}) is already fully solved.");
                return Ok(());
            }
        },
    };

    let answer = match args.get(2) {
        Some(answer) => answer.clone(),
        None => {
            let answer = run_solution(day, part)?;
            if answer == "0" {
                return Err("solution printed 0, looks like it isn't implemented yet \
                            (pass the answer explicitly to submit it anyway)"
                    .into());
            }
            answer
        }
    };

    println!("Submitting day {day} part {part}: {answer}");
    let page = http_post_form(
        &format!("https://adventofcode.com/{year}/day/{day}/answer"),
        &session,
        &[("level", &part.to_string()), ("answer", &answer)],
    )?;

    let message = page
        .split_once("<article>")
        .and_then(|(_, rest)| rest.split_once("</article>"))
        .map(|(article, _)| article)
        .unwrap_or(&page);
    let message = decode_entities(&strip_tags(message));
    let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
    println!();
    println!("{message}");
    Ok(())
}

/// Each solved part shows "Your puzzle answer was" on the puzzle page.
fn solved_parts(day: u8, session: &str) -> Result<usize, String> {
    let page = http_get(&format!("https://adventofcode.com/{}/day/{day}", year()), Some(session))?;
    Ok(page.matches("Your puzzle answer was").count())
}

fn run_solution(day: u8, part: u8) -> Result<String, String> {
    if !day_dir(day).join("main.rs").exists() {
        return Err(format!("day {day} doesn't exist yet, run `cargo aoc new {day}{}`", year_flag()));
    }
    let bin = bin_name(day);
    println!("Running {bin} in release mode...");
    let output = cargo()
        .args(["run", "--release", "--quiet", "--bin", &bin])
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| format!("running cargo: {e}"))?;
    if !output.status.success() {
        return Err(format!("{bin} failed ({})", output.status));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    print!("{stdout}");
    let prefix = format!("Part {part}: ");
    stdout
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .map(|a| a.rsplit_once("   (").map_or(a, |(answer, _)| answer).trim().to_string())
        .filter(|a| !a.is_empty())
        .ok_or_else(|| format!("no `{prefix}` line in the output"))
}

// ---------------------------------------------------------------- helpers

fn day_arg(arg: Option<&String>) -> Result<u8, String> {
    let year = year();
    match arg {
        Some(s) => match s.trim_start_matches('0').parse::<u8>() {
            Ok(d @ 1..=25) => Ok(d),
            _ => Err(format!("`{s}` is not a valid day (1-25)")),
        },
        None => {
            let (y, m, d) = today_in_aoc_timezone();
            if y == year && m == 12 && d <= 25 {
                Ok(d as u8)
            } else {
                Err(format!("no day given and today ({y}-{m:02}-{d:02}) is not an AoC {year} day"))
            }
        }
    }
}

/// ` -y 2025` when not on the default year, for printing commands to copy.
fn year_flag() -> String {
    match year() {
        DEFAULT_YEAR => String::new(),
        year => format!(" -y {year}"),
    }
}

static YEAR: OnceLock<i64> = OnceLock::new();

/// `--year 2025` / `-y 2025`, then AOC_YEAR (env or .env), then DEFAULT_YEAR.
fn year() -> i64 {
    *YEAR.get_or_init(|| {
        env::var("AOC_YEAR").ok().and_then(|y| y.trim().parse().ok()).unwrap_or(DEFAULT_YEAR)
    })
}

/// Removes `--year N` / `-y N` (anywhere in the args) and remembers the year.
fn take_year_flag(mut args: Vec<String>) -> Result<Vec<String>, String> {
    if let Some(i) = args.iter().position(|a| a == "--year" || a == "-y") {
        let value = args.get(i + 1).ok_or("--year needs a value, e.g. --year 2025")?;
        let year: i64 = value.parse().map_err(|_| format!("`{value}` is not a year"))?;
        YEAR.set(year).ok();
        args.drain(i..=i + 1);
    }
    Ok(args)
}

/// Bin name: `03` for the default year, `2025_03` for other years so events don't collide.
fn bin_name(day: u8) -> String {
    match year() {
        DEFAULT_YEAR => format!("{day:02}"),
        year => format!("{year}_{day:02}"),
    }
}

/// `src/bin/<year>/<day>/`, relative to the crate root.
fn day_rel_dir(day: u8) -> String {
    format!("src/bin/{}/{day:02}", year())
}

fn day_dir(day: u8) -> PathBuf {
    root().join(day_rel_dir(day))
}

/// Drops `[[bin]]` entries whose main.rs was deleted, so cargo doesn't refuse to build.
fn prune_missing_bins() -> Result<(), String> {
    let cargo_toml = root().join("Cargo.toml");
    let manifest = fs::read_to_string(&cargo_toml).map_err(|e| format!("reading Cargo.toml: {e}"))?;
    let mut removed = Vec::new();
    let blocks: Vec<&str> = manifest.split("\n[[bin]]\n").collect();
    let mut kept = blocks[0].to_string();
    for block in &blocks[1..] {
        let path = block
            .lines()
            .find_map(|l| l.strip_prefix("path = \""))
            .and_then(|p| p.strip_suffix('"'));
        match path {
            Some(path) if !root().join(path).exists() => removed.push(path.to_string()),
            _ => {
                kept.push_str("\n[[bin]]\n");
                kept.push_str(block);
            }
        }
    }
    if !removed.is_empty() {
        write(&cargo_toml, &kept)?;
        for path in removed {
            println!("Removed [[bin]] for deleted {path} from Cargo.toml");
        }
    }
    Ok(())
}

/// Cargo only auto-discovers `src/bin/<name>/main.rs`, so nested days get a `[[bin]]` entry.
fn register_bin(day: u8) -> Result<(), String> {
    let cargo_toml = root().join("Cargo.toml");
    let mut manifest = fs::read_to_string(&cargo_toml).map_err(|e| format!("reading Cargo.toml: {e}"))?;
    let path = format!("{}/main.rs", day_rel_dir(day));
    if manifest.contains(&format!("path = \"{path}\"")) {
        return Ok(());
    }
    if !manifest.ends_with('\n') {
        manifest.push('\n');
    }
    manifest.push_str(&format!("\n[[bin]]\nname = \"{}\"\npath = \"{path}\"\n", bin_name(day)));
    write(&cargo_toml, &manifest)?;
    println!("Registered bin `{}` in Cargo.toml", bin_name(day));
    Ok(())
}

fn session() -> Option<String> {
    env::var("AOC_SESSION")
        .or_else(|_| env::var("SESSION"))
        .ok()
        .map(|s| s.trim().trim_start_matches("session=").to_string())
        .filter(|s| !s.is_empty())
}

fn user_agent() -> String {
    env::var("AOC_USER_AGENT").unwrap_or_else(|_| DEFAULT_USER_AGENT.into())
}

fn non_empty_file(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|s| !s.trim().is_empty())
}

fn write(path: &Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|e| format!("writing {}: {e}", path.display()))
}

fn http_get(url: &str, session: Option<&str>) -> Result<String, String> {
    let mut req = ureq::get(url).header("User-Agent", user_agent());
    if let Some(s) = session {
        req = req.header("Cookie", format!("session={s}"));
    }
    let mut resp = req.call().map_err(http_error)?;
    resp.body_mut().read_to_string().map_err(|e| e.to_string())
}

fn http_post_form(url: &str, session: &str, form: &[(&str, &str)]) -> Result<String, String> {
    let mut resp = ureq::post(url)
        .header("User-Agent", user_agent())
        .header("Cookie", format!("session={session}"))
        .send_form(form.iter().copied())
        .map_err(http_error)?;
    resp.body_mut().read_to_string().map_err(|e| e.to_string())
}

fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::StatusCode(404) => "404: puzzle not unlocked yet?".into(),
        ureq::Error::StatusCode(code @ (400 | 500)) => {
            format!("{code}: session cookie missing, wrong or expired?")
        }
        e => e.to_string(),
    }
}

fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn decode_entities(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Current date in US Eastern Standard Time (UTC-5), when AoC puzzles unlock.
fn today_in_aoc_timezone() -> (i64, u32, u32) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    civil_from_days((secs - 5 * 3600).div_euclid(86_400))
}

/// Days since 1970-01-01 -> (year, month, day). Howard Hinnant's algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_788), (2026, 12, 1));
    }

    #[test]
    fn html_cleanup() {
        assert_eq!(decode_entities(&strip_tags("<em>1</em> &lt; 2 &amp;&amp; x")), "1 < 2 && x");
    }
}
