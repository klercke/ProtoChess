//! Integration tests for the `perft` subcommand.

use std::process::{Command, Output};

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

/// Runs the `protochess` binary with `args` and returns its output.
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_protochess"))
        .args(args)
        .output()
        .expect("failed to run protochess")
}

/// Returns `output`'s stdout and stderr as strings.
fn streams(output: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Returns the `move: count` lines from perft output, in the order they were printed.
fn divide_lines(stdout: &str) -> Vec<(String, u64)> {
    stdout
        .lines()
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let (mv, count) = line
                .split_once(": ")
                .unwrap_or_else(|| panic!("bad divide line: {line}"));
            (mv.to_owned(), count.parse().expect("count is not a number"))
        })
        .collect()
}

/// Returns the total from the `Nodes searched` line of perft output.
fn nodes_searched(stdout: &str) -> u64 {
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("Nodes searched: "))
        .expect("no `Nodes searched` line")
        .parse()
        .expect("total is not a number")
}

#[test]
fn perft_defaults_to_startpos() {
    let output = run(&["perft", "2"]);
    let (stdout, stderr) = streams(&output);

    assert!(output.status.success(), "{stderr}");

    let lines = divide_lines(&stdout);
    assert_eq!(lines.len(), 20);
    assert!(lines.iter().all(|(_, count)| *count == 20), "{stdout}");
    assert_eq!(nodes_searched(&stdout), 400);
}

#[test]
fn perft_with_fen() {
    let output = run(&["perft", "3", KIWIPETE]);
    let (stdout, stderr) = streams(&output);

    assert!(output.status.success(), "{stderr}");
    assert_eq!(divide_lines(&stdout).len(), 48);
    assert_eq!(nodes_searched(&stdout), 97_862);
}

#[test]
fn perft_total_matches_divide() {
    let output = run(&["perft", "3", KIWIPETE]);
    let (stdout, stderr) = streams(&output);

    assert!(output.status.success(), "{stderr}");

    let sum: u64 = divide_lines(&stdout).iter().map(|(_, count)| count).sum();
    assert_eq!(sum, nodes_searched(&stdout));
}

#[test]
fn perft_output_is_sorted() {
    let output = run(&["perft", "1"]);
    let (stdout, stderr) = streams(&output);

    assert!(output.status.success(), "{stderr}");

    let moves: Vec<String> = divide_lines(&stdout)
        .into_iter()
        .map(|(mv, _)| mv)
        .collect();
    let mut sorted = moves.clone();
    sorted.sort();
    assert_eq!(moves, sorted);
}

#[test]
fn perft_bad_fen_fails() {
    let output = run(&["perft", "1", "8x/8/8/8/8/8/8/8 w - - 0 1"]);
    let (stdout, stderr) = streams(&output);

    assert!(!output.status.success());
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("'x' is not a valid piece character or digit"),
        "{stderr}"
    );
}

#[test]
fn perft_depth_zero_fails() {
    let output = run(&["perft", "0"]);
    let (stdout, _) = streams(&output);

    assert!(!output.status.success());
    assert_eq!(stdout, "");
}

#[test]
fn perft_missing_depth_fails() {
    let output = run(&["perft"]);

    assert!(!output.status.success());
}
