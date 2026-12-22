//! The ways a game of chess can end.

use crate::{Color, Position, legal_moves};

/// The result of a finished game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// One side won.
    Win {
        /// The color that won.
        winner: Color,
        /// How the game was won.
        reason: WinReason,
    },
    /// The game was drawn, for the given reason.
    Draw(DrawReason),
}

/// How a game was won.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinReason {
    /// The losing side is in check and has no legal moves.
    Checkmate,
}

/// Why a game ended in a draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawReason {
    /// The side to move has no legal moves and is not in check.
    Stalemate,
}

/// Given a `Position`, returns the `Outcome` of it, if any.
#[must_use]
pub fn outcome_of(position: &Position) -> Option<Outcome> {
    // This is a naive approach.
    // It would be slightly faster to return early if no_legal_moves is false, but I think this is
    // more readable.
    // I will test later to see how much of a difference this really makes.
    let no_legal_moves = legal_moves(position).is_empty();
    let in_check = position.in_check();

    match (no_legal_moves, in_check) {
        (true, true) => Some(Outcome::Win {
            winner: position.side_to_move().opposite(),
            reason: WinReason::Checkmate,
        }),
        (true, false) => Some(Outcome::Draw(DrawReason::Stalemate)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the outcome of the position in `fen`.
    fn outcome(fen: &str) -> Option<Outcome> {
        let position: Position = fen.parse().unwrap();
        outcome_of(&position)
    }

    #[test]
    fn startpos_has_no_outcome() {
        let fen = crate::STARTPOS;

        assert_eq!(outcome(fen), None);
    }

    #[test]
    fn white_wins_by_checkmate() {
        let fen = "R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1";

        assert_eq!(
            outcome(fen),
            Some(Outcome::Win {
                winner: Color::White,
                reason: WinReason::Checkmate
            })
        );
    }

    #[test]
    fn black_wins_by_checkmate() {
        let fen = "6k1/8/8/8/8/8/5PPP/r5K1 w - - 0 1";

        assert_eq!(
            outcome(fen),
            Some(Outcome::Win {
                winner: Color::Black,
                reason: WinReason::Checkmate
            })
        );
    }

    #[test]
    fn stalemate_is_a_draw() {
        let fen = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";

        assert_eq!(outcome(fen), Some(Outcome::Draw(DrawReason::Stalemate)));
    }

    #[test]
    fn check_with_escapes_has_no_outcome() {
        let fen = "R3k3/8/8/8/8/8/8/4K3 b - - 0 1";

        assert_eq!(outcome(fen), None);
    }
}
