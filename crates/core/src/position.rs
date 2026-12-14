//! A representation of a chess position.

use crate::{Board, Color, Square};

/// A bitflag type representing which castling rights each side still has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CastlingRights(u8);

impl CastlingRights {
    /// White can castle kingside.
    pub const WHITE_KINGSIDE: Self = Self(0b0001);
    /// White can castle queenside.
    pub const WHITE_QUEENSIDE: Self = Self(0b0010);
    /// Black can castle kingside.
    pub const BLACK_KINGSIDE: Self = Self(0b0100);
    /// Black can castle queenside.
    pub const BLACK_QUEENSIDE: Self = Self(0b1000);

    /// White can castle on both sides.
    pub const WHITE: Self = Self(0b0011);
    /// Black can castle on both sides.
    pub const BLACK: Self = Self(0b1100);

    /// Nobody can castle.
    pub const NONE: Self = Self(0b0000);
    /// All castling rights are still held.
    pub const ALL: Self = Self(0b1111);

    /// Returns `true` if every castling right in `rights` is held.
    #[must_use]
    pub const fn contains(self, rights: Self) -> bool {
        self.0 & rights.0 == rights.0
    }

    /// Returns a copy of `self` with all rights in `rights` added.
    #[must_use]
    pub const fn with(self, rights: Self) -> Self {
        Self(self.0 | rights.0)
    }

    /// Returns a copy of `self` with all rights in `rights` removed.
    #[must_use]
    pub const fn without(self, rights: Self) -> Self {
        Self(self.0 & !rights.0)
    }
}

/// Represents a chess position, including all FEN fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    board: Board,
    side_to_move: Color,
    castling_rights: CastlingRights,
    en_passant_target: Option<Square>,
    halfmove_clock: u16,
    fullmove_number: u16,
}

impl Position {
    /// Creates a `Position` from its parts.
    pub(crate) const fn new(
        board: Board,
        side_to_move: Color,
        castling_rights: CastlingRights,
        en_passant_target: Option<Square>,
        halfmove_clock: u16,
        fullmove_number: u16,
    ) -> Self {
        Self {
            board,
            side_to_move,
            castling_rights,
            en_passant_target,
            halfmove_clock,
            fullmove_number,
        }
    }

    /// Returns a reference to `self`'s `Board`.
    #[must_use]
    pub const fn board(&self) -> &Board {
        &self.board
    }

    /// Returns the `Color` whose turn it is to move next.
    #[must_use]
    pub const fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    /// Returns `self`'s `CastlingRights`.
    #[must_use]
    pub const fn castling_rights(&self) -> CastlingRights {
        self.castling_rights
    }

    /// Returns `self`'s en passant target `Square`, if any.
    #[must_use]
    pub const fn en_passant_target(&self) -> Option<Square> {
        self.en_passant_target
    }

    /// Returns `self`'s halfmove clock
    /// (the number of halfmoves since the last capture or pawn move).
    #[must_use]
    pub const fn halfmove_clock(&self) -> u16 {
        self.halfmove_clock
    }

    /// Returns `self`'s fullmove number
    /// (the current move number, starting at 1 and incrementing after Black moves).
    #[must_use]
    pub const fn fullmove_number(&self) -> u16 {
        self.fullmove_number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SINGLES: [CastlingRights; 4] = [
        CastlingRights::WHITE_KINGSIDE,
        CastlingRights::WHITE_QUEENSIDE,
        CastlingRights::BLACK_KINGSIDE,
        CastlingRights::BLACK_QUEENSIDE,
    ];

    #[test]
    fn single_rights_are_distinct() {
        for (i, a) in SINGLES.iter().enumerate() {
            assert_eq!(a.0.count_ones(), 1, "{a:?}");
            for b in &SINGLES[i + 1..] {
                assert_eq!(a.0 & b.0, 0, "{a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn combined_consts_match_singles() {
        assert_eq!(
            CastlingRights::WHITE_KINGSIDE.with(CastlingRights::WHITE_QUEENSIDE),
            CastlingRights::WHITE
        );
        assert_eq!(
            CastlingRights::BLACK_KINGSIDE.with(CastlingRights::BLACK_QUEENSIDE),
            CastlingRights::BLACK
        );
        assert_eq!(
            CastlingRights::WHITE.with(CastlingRights::BLACK),
            CastlingRights::ALL
        );
        assert_eq!(CastlingRights::default(), CastlingRights::NONE);
    }

    #[test]
    fn contains_requires_all_rights() {
        for right in SINGLES {
            assert!(CastlingRights::ALL.contains(right));
        }
        assert!(CastlingRights::ALL.contains(CastlingRights::WHITE));
        assert!(CastlingRights::ALL.contains(CastlingRights::BLACK));

        assert!(CastlingRights::WHITE.contains(CastlingRights::WHITE_KINGSIDE));
        assert!(!CastlingRights::WHITE.contains(CastlingRights::ALL));
        assert!(!CastlingRights::WHITE.contains(CastlingRights::BLACK_KINGSIDE));

        assert!(CastlingRights::NONE.contains(CastlingRights::NONE));
        for right in SINGLES {
            assert!(!CastlingRights::NONE.contains(right));
        }
    }

    #[test]
    fn with_adds_rights() {
        let mut rights = CastlingRights::NONE;

        for right in SINGLES {
            assert!(!rights.contains(right));
            rights = rights.with(right);
            assert!(rights.contains(right));
            assert_eq!(rights.with(right), rights);
        }

        assert_eq!(rights, CastlingRights::ALL);
    }

    #[test]
    fn without_removes_rights() {
        assert_eq!(
            CastlingRights::ALL.without(CastlingRights::WHITE),
            CastlingRights::BLACK
        );

        for right in SINGLES {
            let rest = CastlingRights::ALL.without(right);
            assert!(!rest.contains(right));
            assert_eq!(rest.0.count_ones(), 3);
            assert_eq!(rest.without(right), rest);
        }

        assert_eq!(
            CastlingRights::NONE.without(CastlingRights::WHITE),
            CastlingRights::NONE
        );
    }
}
