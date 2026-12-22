//! A representation of a chess board.

use std::fmt;

use crate::{Bitboard, Color, File, Piece, PieceKind, Rank, Square, attacks};

/// Represents all of the pieces on a given chess board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Board {
    pieces: [Bitboard; 6],
    colors: [Bitboard; 2],
}

impl Board {
    /// Returns a `Bitboard` containing all pieces of a given kind for both sides.
    #[must_use]
    pub const fn by_kind(&self, kind: PieceKind) -> Bitboard {
        self.pieces[kind as usize]
    }

    /// Returns a `Bitboard` containing all pieces of all kinds for a given side.
    #[must_use]
    pub const fn by_color(&self, color: Color) -> Bitboard {
        self.colors[color as usize]
    }

    /// Returns a `Bitboard` containing all pieces of a given kind for a given side.
    #[must_use]
    pub const fn by_piece(&self, color: Color, kind: PieceKind) -> Bitboard {
        Bitboard(self.pieces[kind as usize].0 & self.colors[color as usize].0)
    }

    /// Returns a `Bitboard` containing all occupied squares.
    #[must_use]
    pub const fn occupied(&self) -> Bitboard {
        Bitboard(self.colors[Color::White as usize].0 | self.colors[Color::Black as usize].0)
    }

    /// Returns the `Piece` occupying `square`, if any.
    #[must_use]
    pub fn piece_at(&self, square: Square) -> Option<Piece> {
        if !self.occupied().contains(square) {
            return None;
        }

        let color = if self.by_color(Color::White).contains(square) {
            Color::White
        } else {
            Color::Black
        };

        PieceKind::ALL
            .into_iter()
            .find(|&kind| self.by_kind(kind).contains(square))
            .map(|kind| Piece { color, kind })
    }

    /// Places `piece` on `square`.
    ///
    /// The square must be empty, but this is only checked in debug builds.
    pub(crate) fn put(&mut self, square: Square, piece: Piece) {
        debug_assert!(
            !self.occupied().contains(square),
            "{square} is already occupied"
        );

        let mask = Bitboard::from_square(square);

        self.pieces[piece.kind as usize] |= mask;
        self.colors[piece.color as usize] |= mask;

        debug_assert!(self.is_consistent());
    }

    /// Removes and returns the piece on `square`, if any.
    pub(crate) fn remove(&mut self, square: Square) -> Option<Piece> {
        let piece = self.piece_at(square)?;

        self.pieces[piece.kind as usize] = self.pieces[piece.kind as usize].without(square);
        self.colors[piece.color as usize] = self.colors[piece.color as usize].without(square);

        debug_assert!(self.is_consistent());

        Some(piece)
    }

    /// Returns `true` if the piece and color bitboards agree with each other.
    ///
    /// The color boards must not overlap.
    /// No two kind boards may overlap.
    /// Every occupied square must have exactly one kind.
    fn is_consistent(&self) -> bool {
        if !(self.colors[Color::White as usize] & self.colors[Color::Black as usize]).is_empty() {
            return false;
        }

        let mut seen = Bitboard::EMPTY;

        for board in self.pieces {
            if !(board & seen).is_empty() {
                return false;
            }

            seen |= board;
        }

        seen == self.occupied()
    }

    /// Checks if a square is being attacked by checking to see, for each piece kind, if a
    /// piece of that kind was on `square`, would it be attacking a piece of that kind owned by
    /// `by`?
    #[must_use]
    pub fn is_attacked(&self, square: Square, by: Color) -> bool {
        let occupied = self.occupied();

        // This very ugly block is basically checking "if we had a [piece kind] on `square`, would
        // it be attacking a piece of the same kind owned by `by`?" and returning early if any of
        // those are a yes.
        // This works because attacks are symmetric (other than pawns, which is why we use the
        // opposite color's pawn attack table).
        !(attacks::pawn_attacks(by.opposite(), square) & self.by_piece(by, PieceKind::Pawn))
            .is_empty()
            || !(attacks::knight_attacks(square) & self.by_piece(by, PieceKind::Knight)).is_empty()
            || !(attacks::king_attacks(square) & self.by_piece(by, PieceKind::King)).is_empty()
            || !(attacks::bishop_attacks(square, occupied)
                & (self.by_piece(by, PieceKind::Bishop) | self.by_piece(by, PieceKind::Queen)))
            .is_empty()
            || !(attacks::rook_attacks(square, occupied)
                & (self.by_piece(by, PieceKind::Rook) | self.by_piece(by, PieceKind::Queen)))
            .is_empty()
    }

    /// Returns the `Square` holding `color`'s king.
    #[must_use]
    pub fn king_square(&self, color: Color) -> Option<Square> {
        // Get the king's square.
        // There should only be one per color per board, so the `iter.next()` will return the
        // king's square.
        self.by_piece(color, PieceKind::King).into_iter().next()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in Rank::ALL.into_iter().rev() {
            write!(f, "{}", rank.to_char())?;
            for file in File::ALL {
                let square = Square::new(file, rank);

                let marker = self.piece_at(square).map_or('.', Piece::to_char);

                write!(f, " {marker}")?;
            }
            writeln!(f)?;
        }

        write!(f, "  a b c d e f g h")
    }
}

#[cfg(test)]
mod tests {
    use crate::Position;

    use super::*;

    #[test]
    fn default_is_empty() {
        let board = Board::default();

        assert!(board.occupied().is_empty());

        for square in Square::ALL {
            assert!(board.piece_at(square).is_none());
        }
    }

    #[test]
    fn put_sets_piece() {
        let mut board = Board::default();

        let expected = Bitboard::from_square(Square::G1);

        let piece = Piece {
            color: Color::White,
            kind: PieceKind::Knight,
        };

        board.put(Square::G1, piece);

        assert_eq!(board.piece_at(Square::G1), Some(piece));
        assert_eq!(board.by_kind(PieceKind::Knight), expected);
        assert_eq!(board.by_color(Color::White), expected);
        assert_eq!(board.occupied(), expected);
        assert_eq!(board.by_piece(Color::White, PieceKind::Knight), expected);
    }

    #[test]
    fn accessors_separate_kinds_and_colors() {
        let mut board = Board::default();

        board.put(
            Square::B1,
            Piece {
                color: Color::White,
                kind: PieceKind::Knight,
            },
        );
        board.put(
            Square::B8,
            Piece {
                color: Color::Black,
                kind: PieceKind::Knight,
            },
        );
        board.put(
            Square::A1,
            Piece {
                color: Color::White,
                kind: PieceKind::Rook,
            },
        );

        assert_eq!(
            board.by_kind(PieceKind::Knight),
            Bitboard::EMPTY.with(Square::B1).with(Square::B8)
        );
        assert_eq!(
            board.by_color(Color::White),
            Bitboard::EMPTY.with(Square::B1).with(Square::A1)
        );
        assert_eq!(
            board.by_piece(Color::White, PieceKind::Knight),
            Bitboard::EMPTY.with(Square::B1)
        );
        assert_eq!(
            board.occupied(),
            Bitboard::EMPTY
                .with(Square::B1)
                .with(Square::A1)
                .with(Square::B8)
        );
    }

    #[test]
    fn piece_at_finds_every_kind_and_color() {
        for color in [Color::White, Color::Black] {
            for kind in PieceKind::ALL {
                let mut board = Board::default();
                let piece = Piece { color, kind };

                board.put(Square::E4, piece);

                assert_eq!(board.piece_at(Square::E4), Some(piece));
            }
        }
    }

    #[test]
    fn remove_returns_and_clears_piece() {
        for color in [Color::White, Color::Black] {
            for kind in PieceKind::ALL {
                let mut board = Board::default();
                let piece = Piece { color, kind };

                board.put(Square::E4, piece);

                assert_eq!(board.remove(Square::E4), Some(piece));
                assert_eq!(board.piece_at(Square::E4), None);
                assert_eq!(board, Board::default());
            }
        }
    }

    #[test]
    fn remove_empty_square_returns_none() {
        let mut board = Board::default();

        board.put(
            Square::G2,
            Piece {
                color: Color::White,
                kind: PieceKind::Knight,
            },
        );
        board.put(
            Square::B4,
            Piece {
                color: Color::Black,
                kind: PieceKind::Pawn,
            },
        );
        board.put(
            Square::D8,
            Piece {
                color: Color::Black,
                kind: PieceKind::King,
            },
        );

        let board_before = board;

        assert_eq!(board.remove(Square::A1), None);
        assert_eq!(board_before, board);
    }

    #[test]
    fn is_consistent_detects_bad_boards() {
        let mut board = Board::default();

        let board_a1 = Bitboard::from_square(Square::A1);

        assert!(board.is_consistent());

        board.put(
            Square::G3,
            Piece {
                color: Color::Black,
                kind: PieceKind::Bishop,
            },
        );

        assert!(board.is_consistent());

        let mut board_overlapping_colors = Board::default();

        board_overlapping_colors.colors[Color::White as usize] |= board_a1;
        board_overlapping_colors.colors[Color::Black as usize] |= board_a1;
        board_overlapping_colors.pieces[PieceKind::Pawn as usize] |= board_a1;

        assert!(!board_overlapping_colors.is_consistent());

        let mut board_overlapping_kinds = Board::default();

        board_overlapping_kinds.colors[Color::White as usize] |= board_a1;
        board_overlapping_kinds.pieces[PieceKind::King as usize] |= board_a1;
        board_overlapping_kinds.pieces[PieceKind::Pawn as usize] |= board_a1;

        assert!(!board_overlapping_kinds.is_consistent());

        let mut board_color_no_kind = Board::default();

        board_color_no_kind.colors[Color::White as usize] |= board_a1;

        assert!(!board_color_no_kind.is_consistent());
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "already occupied")]
    fn put_on_occupied_square_panics() {
        let mut board = Board::default();

        board.put(
            Square::F6,
            Piece {
                color: Color::White,
                kind: PieceKind::Queen,
            },
        );
        board.put(
            Square::F6,
            Piece {
                color: Color::White,
                kind: PieceKind::Bishop,
            },
        );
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
        assert_eq!(Board::default().to_string(), expected);
    }

    #[test]
    fn display_startpos() {
        let expected = "\
8 r n b q k b n r
7 p p p p p p p p
6 . . . . . . . .
5 . . . . . . . .
4 . . . . . . . .
3 . . . . . . . .
2 P P P P P P P P
1 R N B Q K B N R
  a b c d e f g h";
        assert_eq!(crate::Position::startpos().board().to_string(), expected);
    }

    #[test]
    fn display_orientation() {
        let mut board = Board::default();
        board.put(
            Square::A1,
            Piece {
                color: Color::White,
                kind: PieceKind::Rook,
            },
        );
        board.put(
            Square::H8,
            Piece {
                color: Color::Black,
                kind: PieceKind::King,
            },
        );

        let expected = "\
8 . . . . . . . k
7 . . . . . . . .
6 . . . . . . . .
5 . . . . . . . .
4 . . . . . . . .
3 . . . . . . . .
2 . . . . . . . .
1 R . . . . . . .
  a b c d e f g h";
        assert_eq!(board.to_string(), expected);
    }

    /// Returns whether `square` is attacked by `by` in `fen`.
    fn attacked(fen: &str, square: Square, by: Color) -> bool {
        let position: Position = fen.parse().unwrap();
        position.board().is_attacked(square, by)
    }

    #[test]
    fn pawns_attack_diagonally_forward() {
        let fen = "4k3/8/8/4p3/4P3/8/8/4K3 w - - 0 1";

        assert!(attacked(fen, Square::D5, Color::White));
        assert!(attacked(fen, Square::F5, Color::White));
        assert!(!attacked(fen, Square::D3, Color::White));
        assert!(attacked(fen, Square::D4, Color::Black));
        assert!(attacked(fen, Square::F4, Color::Black));
        assert!(!attacked(fen, Square::D6, Color::Black));
    }

    #[test]
    fn knights_and_kings_attack() {
        let fen = "4k3/8/8/8/3N4/8/8/4K3 w - - 0 1";

        assert!(attacked(fen, Square::E6, Color::White));
        assert!(!attacked(fen, Square::D5, Color::White));
        assert!(attacked(fen, Square::D2, Color::White));
        assert!(attacked(fen, Square::D7, Color::Black));
        assert!(!attacked(fen, Square::E6, Color::Black));
    }

    #[test]
    fn sliders_attack_along_lines() {
        let fen = "4k3/8/8/8/3Q4/8/1B6/R3K3 w - - 0 1";

        assert!(attacked(fen, Square::A8, Color::White));
        assert!(attacked(fen, Square::H8, Color::White));
        assert!(attacked(fen, Square::H4, Color::White));
        assert!(attacked(fen, Square::G7, Color::White));
        assert!(attacked(fen, Square::A3, Color::White));
        assert!(!attacked(fen, Square::H5, Color::White));
    }

    #[test]
    fn blocked_slider_does_not_attack() {
        let fen = "4k3/8/8/8/8/8/P7/R3K3 w - - 0 1";

        assert!(attacked(fen, Square::A2, Color::White));
        assert!(!attacked(fen, Square::A3, Color::White));
        assert!(!attacked(fen, Square::A8, Color::White));
    }
}
