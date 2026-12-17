use crate::{PieceKind, Position, Square};

pub enum MoveKind {
    Quiet,
    DoublePush,
    Capture,
    EnPassant,
    Castle,
}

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

impl Move {
    pub fn from_uci(s: &str, position: &Position) -> Result<Self, UciMoveError> {
        if !matches!(s.len(), 4 | 5) {
            return Err(UciMoveError::WrongLength(s.len()));
        }

        let from = s.get(0..2).and_then(|t| t.parse().ok()).ok_or(/* bad from square */)?;
        let to = s.get(2..4).and_then(|t| t.parse().ok()).ok_or(/* bad to square */)?;
        let promotion = match s.get(4..) {
            Some("") => None,
            Some(p) => Some(/* parse `p` as a promotion letter */),
            None => return Err(/* not valid text */),
        };
    }
}
