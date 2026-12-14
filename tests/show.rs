//! Integration tests for the `show` subcommand.

use std::process::{Command, Output};

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";

const STARTPOS_BOARD: &str = "\
8 r n b q k b n r
7 p p p p p p p p
6 . . . . . . . .
5 . . . . . . . .
4 . . . . . . . .
3 . . . . . . . .
2 P P P P P P P P
1 R N B Q K B N R
  a b c d e f g h
";

const KIWIPETE_BOARD: &str = "\
8 r . . . k . . r
7 p . p p q p b .
6 b n . . p n p .
5 . . . P N . . .
4 . p . . P . . .
3 . . N . . Q . p
2 P P P B B P P P
1 R . . . K . . R
  a b c d e f g h
";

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

#[test]
fn show_startpos() {
    let output = run(&["show", STARTPOS]);
    let (stdout, stderr) = streams(&output);

    assert!(output.status.success(), "{stderr}");
    assert_eq!(stdout, STARTPOS_BOARD);
}

#[test]
fn show_defaults_to_startpos() {
    let output = run(&["show"]);
    let (stdout, stderr) = streams(&output);

    assert!(output.status.success(), "{stderr}");
    assert_eq!(stdout, STARTPOS_BOARD);
}

#[test]
fn show_kiwipete() {
    let output = run(&["show", KIWIPETE]);
    let (stdout, stderr) = streams(&output);

    assert!(output.status.success(), "{stderr}");
    assert_eq!(stdout, KIWIPETE_BOARD);
}

#[test]
fn show_bad_fen_fails() {
    let output = run(&["show", "8x/8/8/8/8/8/8/8 w - - 0 1"]);
    let (stdout, stderr) = streams(&output);

    assert!(!output.status.success());
    assert!(stdout.is_empty(), "{stdout}");
    assert!(
        stderr.contains("'x' is not a valid piece character or digit"),
        "{stderr}"
    );
}

#[test]
fn missing_subcommand_fails() {
    let output = run(&[]);

    assert!(!output.status.success());
}
