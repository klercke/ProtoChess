//! The main CLI interface for ProtoChess.

use std::process::ExitCode;

use clap::{Parser, Subcommand};
use protochess_core::Position;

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
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Show { fen } => {
            let result = fen.map_or_else(|| Ok(Position::startpos()), |s| s.parse::<Position>());

            match result {
                Ok(position) => println!("{}", position.board()),
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
    }

    ExitCode::SUCCESS
}
