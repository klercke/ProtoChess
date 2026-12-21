//! The main CLI interface for ProtoChess.

use std::{num::NonZeroU32, process::ExitCode, time::Instant};

use clap::{Parser, Subcommand};
use protochess_core::{FenError, Position, divide};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Shows the board that is built from a FEN string.
    /// If no FEN is provided, shows the starting position.
    Show {
        /// The FEN string to parse.
        fen: Option<String>,
    },
    /// Prints the `perft` results for each legal move from the position in the given FEN string.
    /// If no FEN is provided, uses the starting position.
    Perft {
        /// The number of plies to search in the move tree.
        depth: NonZeroU32,
        /// The FEN string to parse.
        fen: Option<String>,
    },
}

/// Tries to build a `Position` from a FEN string, returning the `Result`.
/// If no FEN string is provided, returns the default starting position.
fn build_position(fen: Option<&str>) -> Result<Position, FenError> {
    fen.map_or_else(|| Ok(Position::startpos()), str::parse)
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Show { fen } => match build_position(fen.as_deref()) {
            Ok(position) => println!("{}", position.board()),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        },
        Commands::Perft { depth, fen } => {
            // Get the initial position.
            let position = match build_position(fen.as_deref()) {
                Ok(position) => position,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };

            // Get the start time for runtime calculations.
            let start = Instant::now();

            // Get the `divide()` results and sort lexicographically so the output is stable.
            // Stop the timer before the sort so the time reflects perft performance.
            let mut results = divide(&position, depth);
            let runtime = start.elapsed();
            results.sort_by_cached_key(|(mv, _)| mv.to_string());

            // Print the results.
            let mut total_count = 0;
            for (mv, count) in results {
                println!("{mv}: {count}");
                total_count += count;
            }
            println!();
            println!("Nodes searched: {total_count}");
            println!();
            println!("Total runtime: {:.3}s", runtime.as_secs_f64());

            #[expect(
                clippy::cast_precision_loss,
                reason = "the u64 to f64 cast is done only for a display, where an f64 is plenty precise enough"
            )]
            let nps = total_count as f64 / runtime.as_secs_f64();
            println!("Nodes per second: {nps:.0}");
        }
    }

    ExitCode::SUCCESS
}
