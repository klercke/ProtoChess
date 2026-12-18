//! A custom type to represent a single chess move.

use std::{error, fmt};

use crate::{PieceKind, Position, Square};

/// All of the unique move types that can occur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveKind {
    /// A normal move.
    Quiet,
    /// A pawn moving two spaces on its first move.
    DoublePush,
    /// A normal piece capture.
    Capture,
    /// An en passant capture.
    EnPassant,
    /// A castle (kingside or queenside).
    Castle,
}

/// A single move, including the starting square, target, and result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub kind: MoveKind,
    pub promotion: Option<PieceKind>,
}

/// An error returned when parsing an invalid UCI move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UciMoveError {
    /// The move was not 4 or 5 characters long.
    WrongLength(usize),
    /// The move contained characters that are not ASCII.
    NotAscii,
    /// A square in the move was not valid.
    InvalidSquare(String),
    /// The promotion letter was not `n`, `b`, `r`, or `q`.
    InvalidPromotion(String),
    /// There was no piece on the move's from square.
    EmptySquare(Square),
}

impl fmt::Display for UciMoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongLength(count) => {
                write!(f, "expected either 4 or 5 characters, found {count}")
            }
            Self::NotAscii => {
                write!(f, "uci move was not valid ASCII")
            }
            Self::InvalidSquare(field) => {
                write!(f, "could not parse '{field}' as square")
            }
            Self::InvalidPromotion(field) => {
                write!(f, "could not parse promotion target from '{field}'")
            }
            Self::EmptySquare(square) => {
                write!(f, "could not move from empty square {square}")
            }
        }
    }
}

impl error::Error for UciMoveError {}

impl Move {
    /// Parses a UCI move such as `e2e4` or `e7e8q`, using `position` to work out its kind.
    ///
    /// # Errors
    ///
    /// Returns a `UciMoveError` if `s` is malformed or there is no piece on its from square.
    pub fn from_uci(s: &str, position: &Position) -> Result<Self, UciMoveError> {
        // Fast fail if the input isn't ASCII (guarantees splitting works).
        if !s.is_ascii() {
            return Err(UciMoveError::NotAscii);
        }

        // Make sure all "fields" are present.
        if !matches!(s.len(), 4 | 5) {
            return Err(UciMoveError::WrongLength(s.len()));
        }

        // Get the origin square.
        let from_text = &s[0..2];
        let from: Square = from_text
            .parse()
            .map_err(|_| UciMoveError::InvalidSquare(from_text.to_string()))?;

        // Get the destination square.
        let to_text = &s[2..4];
        let to: Square = to_text
            .parse()
            .map_err(|_| UciMoveError::InvalidSquare(to_text.to_string()))?;

        // Get the promotion type.
        let promotion = match &s[4..] {
            "" => None,
            "n" => Some(PieceKind::Knight),
            "b" => Some(PieceKind::Bishop),
            "r" => Some(PieceKind::Rook),
            "q" => Some(PieceKind::Queen),
            other => return Err(UciMoveError::InvalidPromotion(other.to_string())),
        };

        // Get the piece that is actually moving.
        let piece = position
            .board()
            .piece_at(from)
            .ok_or(UciMoveError::EmptySquare(from))?;

        // Determine the distance it's moving on each axis.
        // Move kind can be determined from this and `piece` alone.
        let file_distance = from.file().to_index().abs_diff(to.file().to_index());
        let rank_distance = from.rank().to_index().abs_diff(to.rank().to_index());

        let kind = match piece.kind {
            // Pawns moving two spaces forward is the definition of a double push.
            PieceKind::Pawn if rank_distance == 2 => MoveKind::DoublePush,
            // Pawns changing files onto the en passant target is naturally en passant.
            PieceKind::Pawn if file_distance == 1 && position.en_passant_target() == Some(to) => {
                MoveKind::EnPassant
            }
            // A king can only move 2 files in a castle.
            PieceKind::King if file_distance == 2 => MoveKind::Castle,
            // If there's already a piece on the target square, it's being captured.
            _ if position.board().occupied().contains(to) => MoveKind::Capture,
            // ... otherwise, it's a normal move.
            _ => MoveKind::Quiet,
        };

        Ok(Self {
            from,
            to,
            kind,
            promotion,
        })
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.from, self.to)?;

        if let Some(kind) = self.promotion {
            write!(f, "{}", kind.to_char())?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_writes_uci() {
        let cases = [
            (Square::E2, Square::E4, MoveKind::DoublePush, None, "e2e4"),
            (Square::G1, Square::F3, MoveKind::Quiet, None, "g1f3"),
            (Square::E1, Square::G1, MoveKind::Castle, None, "e1g1"),
            (
                Square::E7,
                Square::E8,
                MoveKind::Quiet,
                Some(PieceKind::Queen),
                "e7e8q",
            ),
            (
                Square::B7,
                Square::A8,
                MoveKind::Capture,
                Some(PieceKind::Knight),
                "b7a8n",
            ),
        ];

        for (from, to, kind, promotion, expected) in cases {
            let mv = Move {
                from,
                to,
                kind,
                promotion,
            };
            assert_eq!(mv.to_string(), expected);
        }
    }

    #[test]
    fn from_uci_detects_kind_and_round_trips() {
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
        let cases = [
            (crate::STARTPOS, "e2e4", MoveKind::DoublePush),
            (crate::STARTPOS, "g1f3", MoveKind::Quiet),
            (
                "rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2",
                "e4d5",
                MoveKind::Capture,
            ),
            (
                "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
                "e5f6",
                MoveKind::EnPassant,
            ),
            (kiwipete, "e1g1", MoveKind::Castle),
            (kiwipete, "e1c1", MoveKind::Castle),
            ("8/4P3/8/8/8/8/8/k6K w - - 0 1", "e7e8q", MoveKind::Quiet),
            (
                "3r4/4P3/8/8/8/8/8/k6K w - - 0 1",
                "e7d8n",
                MoveKind::Capture,
            ),
        ];

        for (fen, uci, expected) in cases {
            let position: Position = fen.parse().unwrap();
            let mv = Move::from_uci(uci, &position).unwrap();

            assert_eq!(mv.kind, expected, "{uci}");
            assert_eq!(mv.to_string(), uci);
        }
    }

    #[test]
    fn from_uci_rejects_bad_input() {
        let position = Position::startpos();
        let cases = [
            ("e2e", UciMoveError::WrongLength(3)),
            ("é2e4", UciMoveError::NotAscii),
            ("z2e4", UciMoveError::InvalidSquare("z2".to_string())),
            ("e2e9", UciMoveError::InvalidSquare("e9".to_string())),
            ("e7e8k", UciMoveError::InvalidPromotion("k".to_string())),
            ("e4e5", UciMoveError::EmptySquare(Square::E4)),
        ];

        for (uci, expected) in cases {
            assert_eq!(Move::from_uci(uci, &position), Err(expected), "{uci}");
        }
    }
}
