//! The Bitboard type and associated functions.

use std::{fmt, iter, ops};

use crate::{File, Rank, Square};

/// A set of squares, one bit per square, with a1 as bit 0.
#[derive(Debug, Hash, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bitboard(pub u64);

impl Bitboard {
    /// An empty `Bitboard` (all 0s).
    pub const EMPTY: Self = Self(0);
    /// A full `Bitboard` (all 1s).
    pub const FULL: Self = Self(u64::MAX);

    /// The a-file.
    pub const FILE_A: Self = Self(0x0101_0101_0101_0101);
    /// The b-file.
    pub const FILE_B: Self = Self(0x0202_0202_0202_0202);
    /// The c-file.
    pub const FILE_C: Self = Self(0x0404_0404_0404_0404);
    /// The d-file.
    pub const FILE_D: Self = Self(0x0808_0808_0808_0808);
    /// The e-file.
    pub const FILE_E: Self = Self(0x1010_1010_1010_1010);
    /// The f-file.
    pub const FILE_F: Self = Self(0x2020_2020_2020_2020);
    /// The g-file.
    pub const FILE_G: Self = Self(0x4040_4040_4040_4040);
    /// The h-file.
    pub const FILE_H: Self = Self(0x8080_8080_8080_8080);

    /// The first rank.
    pub const RANK_1: Self = Self(0x0000_0000_0000_00FF);
    /// The second rank.
    pub const RANK_2: Self = Self(0x0000_0000_0000_FF00);
    /// The third rank.
    pub const RANK_3: Self = Self(0x0000_0000_00FF_0000);
    /// The fourth rank.
    pub const RANK_4: Self = Self(0x0000_0000_FF00_0000);
    /// The fifth rank.
    pub const RANK_5: Self = Self(0x0000_00FF_0000_0000);
    /// The sixth rank.
    pub const RANK_6: Self = Self(0x0000_FF00_0000_0000);
    /// The seventh rank.
    pub const RANK_7: Self = Self(0x00FF_0000_0000_0000);
    /// The eighth rank.
    pub const RANK_8: Self = Self(0xFF00_0000_0000_0000);

    /// Converts a `Square` into a `Bitboard` with only that square's bit set.
    #[must_use]
    pub const fn from_square(square: Square) -> Self {
        Self(1u64 << square.to_index())
    }

    /// Returns `true` if `square`'s bit in the bitboard is set.
    #[must_use]
    pub const fn contains(self, square: Square) -> bool {
        self.0 & Self::from_square(square).0 != 0
    }

    /// Returns a copy of the bitboard with `square`'s bit set.
    #[must_use]
    pub const fn with(self, square: Square) -> Self {
        Self(self.0 | Self::from_square(square).0)
    }

    /// Returns a copy of the bitboard with `square`'s bit unset.
    #[must_use]
    pub const fn without(self, square: Square) -> Self {
        Self(self.0 & !Self::from_square(square).0)
    }

    /// Returns the number of set bits in the bitboard.
    #[must_use]
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Returns `true` if no bits in the bitboard are set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl From<Square> for Bitboard {
    fn from(value: Square) -> Self {
        Self::from_square(value)
    }
}

impl fmt::Display for Bitboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in Rank::ALL.into_iter().rev() {
            write!(f, "{}", rank.to_char())?;
            for file in File::ALL {
                let square = Square::new(file, rank);

                let marker = if self.contains(square) { "X" } else { "." };

                write!(f, " {marker}")?;
            }
            writeln!(f)?;
        }

        write!(f, "  a b c d e f g h")
    }
}

impl iter::IntoIterator for Bitboard {
    type Item = Square;
    type IntoIter = BitboardIter;

    fn into_iter(self) -> Self::IntoIter {
        BitboardIter(self.0)
    }
}

impl ops::BitAnd for Bitboard {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl ops::BitAndAssign for Bitboard {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl ops::BitOr for Bitboard {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl ops::BitOrAssign for Bitboard {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl ops::BitXor for Bitboard {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Self(self.0 ^ rhs.0)
    }
}

impl ops::BitXorAssign for Bitboard {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}

impl ops::Not for Bitboard {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}

/// An iterator over the squares in a `Bitboard`, from a1 to h8.
#[derive(Debug, Clone)]
pub struct BitboardIter(u64);

impl iter::Iterator for BitboardIter {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        let lsb = self.0.trailing_zeros();

        if lsb == 64 {
            return None;
        }

        // Clear the lowest set bit
        self.0 &= self.0 - 1;

        Some(Square::ALL[lsb as usize])
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.0.count_ones() as usize;
        (n, Some(n))
    }
}

impl iter::ExactSizeIterator for BitboardIter {}
impl iter::FusedIterator for BitboardIter {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitand_keeps_shared_squares() {
        let mut board1 = Bitboard::from_square(Square::A1).with(Square::B1);
        let board2 = Bitboard::from_square(Square::B1).with(Square::C1);
        let board3 = Bitboard::from_square(Square::B1);

        let common = board1 & board2;

        board1 &= board2;

        assert_eq!(common, board3);
        assert_eq!(common, board1);
    }

    #[test]
    fn bitor_combines_squares() {
        let mut board1 = Bitboard::from_square(Square::A1).with(Square::B1);
        let board2 = Bitboard::from_square(Square::B1).with(Square::C1);
        let board3 = Bitboard::from_square(Square::A1)
            .with(Square::B1)
            .with(Square::C1);

        let combined = board1 | board2;

        board1 |= board2;

        assert_eq!(combined, board3);
        assert_eq!(combined, board1);
    }

    #[test]
    fn bitxor_keeps_unshared_squares() {
        let mut board1 = Bitboard::from_square(Square::A1).with(Square::B1);
        let mut board2 = Bitboard::from_square(Square::B1).with(Square::C1);
        let board3 = Bitboard::from_square(Square::A1).with(Square::C1);

        let unique = board1 ^ board2;

        board1 ^= board2;

        board2 ^= board2;

        assert_eq!(unique, board3);
        assert_eq!(unique, board1);
        assert_eq!(board2, Bitboard::EMPTY);
    }

    #[test]
    fn not_inverts() {
        let board1 = Bitboard::from_square(Square::A1);
        let board2 = Bitboard::FULL.without(Square::A1);

        assert_eq!(Bitboard::FULL, !Bitboard::EMPTY);
        assert_eq!(!Bitboard::FULL, Bitboard::EMPTY);
        assert_eq!(board1, !board2);
    }

    #[test]
    fn from_square_sets_one_bit() {
        for square in Square::ALL {
            let board = Bitboard::from_square(square);
            assert!(board.contains(square));
            assert_eq!(board.len(), 1);
            assert_eq!(board, Bitboard::from(square));
        }
    }

    #[test]
    fn with_adds_square() {
        for square in Square::ALL {
            let board = Bitboard::EMPTY.with(square);
            assert!(board.contains(square));
            assert_eq!(board.len(), 1);
            assert_eq!(board, board.with(square));
        }
    }

    #[test]
    fn without_removes_square() {
        for square in Square::ALL {
            let board = Bitboard::FULL.without(square);
            assert!(!board.contains(square));
            assert_eq!(board.len(), 63);
            assert_eq!(board, board.without(square));
        }
    }

    #[test]
    fn len_and_is_empty() {
        assert_eq!(Bitboard::EMPTY.len(), 0);
        assert_eq!(Bitboard::FULL.len(), 64);

        assert!(Bitboard::EMPTY.is_empty());
        assert!(!Bitboard::EMPTY.with(Square::A1).is_empty());
    }

    #[test]
    fn iterator_empty_and_full() {
        assert!(Bitboard::EMPTY.into_iter().next().is_none());
        assert_eq!(
            Bitboard::FULL.into_iter().collect::<Vec<_>>(),
            Square::ALL.to_vec()
        );
    }

    #[test]
    fn iterator_yields_in_order() {
        let board = Bitboard::EMPTY.with(Square::E4).with(Square::A1);
        let mut iter = board.into_iter();

        assert_eq!(iter.next(), Some(Square::A1));
        assert_eq!(iter.next(), Some(Square::E4));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn iterator_len_matches_board_len() {
        let boards = [
            Bitboard::EMPTY,
            Bitboard::FULL,
            Bitboard::EMPTY
                .with(Square::A1)
                .with(Square::E4)
                .with(Square::H8),
        ];

        for board in boards {
            let mut iter = board.into_iter();
            assert_eq!(iter.len(), board.len());

            for remaining in (0..board.len()).rev() {
                iter.next();
                assert_eq!(iter.len(), remaining);
            }

            assert!(iter.next().is_none());
        }
    }

    #[test]
    fn display_empty() {
        let expected = "\
8 . . . . . . . .
7 . . . . . . . .
6 . . . . . . . .
5 . . . . . . . .
4 . . . . . . . .
3 . . . . . . . .
2 . . . . . . . .
1 . . . . . . . .
  a b c d e f g h";
        assert_eq!(Bitboard::EMPTY.to_string(), expected);
    }

    #[test]
    fn display_full() {
        let expected = "\
8 X X X X X X X X
7 X X X X X X X X
6 X X X X X X X X
5 X X X X X X X X
4 X X X X X X X X
3 X X X X X X X X
2 X X X X X X X X
1 X X X X X X X X
  a b c d e f g h";
        assert_eq!(Bitboard::FULL.to_string(), expected);
    }

    #[test]
    fn display_orientation() {
        let board = Bitboard::EMPTY.with(Square::A1).with(Square::H8);
        let expected = "\
8 . . . . . . . X
7 . . . . . . . .
6 . . . . . . . .
5 . . . . . . . .
4 . . . . . . . .
3 . . . . . . . .
2 . . . . . . . .
1 X . . . . . . .
  a b c d e f g h";
        assert_eq!(board.to_string(), expected);
    }

    #[test]
    fn file_and_rank_masks() {
        let files = [
            Bitboard::FILE_A,
            Bitboard::FILE_B,
            Bitboard::FILE_C,
            Bitboard::FILE_D,
            Bitboard::FILE_E,
            Bitboard::FILE_F,
            Bitboard::FILE_G,
            Bitboard::FILE_H,
        ];
        let ranks = [
            Bitboard::RANK_1,
            Bitboard::RANK_2,
            Bitboard::RANK_3,
            Bitboard::RANK_4,
            Bitboard::RANK_5,
            Bitboard::RANK_6,
            Bitboard::RANK_7,
            Bitboard::RANK_8,
        ];

        for square in Square::ALL {
            for (file, mask) in File::ALL.into_iter().zip(files) {
                assert_eq!(
                    mask.contains(square),
                    square.file() == file,
                    "{square} in {mask:?}"
                );
            }
            for (rank, mask) in Rank::ALL.into_iter().zip(ranks) {
                assert_eq!(
                    mask.contains(square),
                    square.rank() == rank,
                    "{square} in {mask:?}"
                );
            }
        }
    }
}
