//! A representation of a chess position.

use std::{error, fmt};

use crate::{Board, Color, File, Move, MoveKind, Piece, PieceKind, Rank, Square};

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

/// An error returned when a move can't be applied to a position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MakeMoveError {
    /// There was no piece on the move's from square.
    EmptySquare(Square),
    /// The piece on the move's from square belongs to the side not on move.
    WrongColor(Square),
    /// A move was marked as a castle, but it was not valid.
    InvalidCastle(Square),
    /// The move was reported as a non-capture, but targets an occupied square.
    MislabeledCapture(Square),
    /// The move was marked as a capture, but there was no enemy piece to capture.
    InvalidCapture(Square),
}

impl fmt::Display for MakeMoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySquare(square) => write!(f, "no piece to move on {square}"),
            Self::WrongColor(square) => {
                write!(f, "the piece on {square} belongs to the side not on move")
            }
            Self::InvalidCastle(square) => {
                write!(
                    f,
                    "moving the king from {square} was marked as a castle, but was not valid"
                )
            }
            Self::MislabeledCapture(square) => {
                write!(
                    f,
                    "move to square {square} was not marked as a capture, but target is occupied"
                )
            }
            Self::InvalidCapture(square) => {
                write!(
                    f,
                    "move was marked as a capture, but {square} has no enemy piece to capture"
                )
            }
        }
    }
}

impl error::Error for MakeMoveError {}

/// Given a square, returns all rights lost by a piece moving from that square, or a piece
/// moving to that square (a capture).
const fn rights_lost(square: Square) -> CastlingRights {
    match square {
        Square::A1 => CastlingRights::WHITE_QUEENSIDE,
        Square::E1 => CastlingRights::WHITE,
        Square::H1 => CastlingRights::WHITE_KINGSIDE,
        Square::A8 => CastlingRights::BLACK_QUEENSIDE,
        Square::E8 => CastlingRights::BLACK,
        Square::H8 => CastlingRights::BLACK_KINGSIDE,
        _ => CastlingRights::NONE,
    }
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

    /// Returns the position after playing `mv`.
    ///
    /// # Errors
    ///
    /// Returns a `MakeMoveError` if `mv` doesn't start on one of the side to move's pieces, or if
    /// it's an invalid capture or castle.
    pub fn make_move(&self, mv: Move) -> Result<Self, MakeMoveError> {
        let mut next = *self;

        let us = self.side_to_move();

        // Try to remove the piece from the board.
        let piece = match next.board.remove(mv.from) {
            Some(piece) if piece.color == us => piece,
            Some(_) => return Err(MakeMoveError::WrongColor(mv.from)),
            None => return Err(MakeMoveError::EmptySquare(mv.from)),
        };

        // Get the captured square, if any.
        let captured = match mv.kind {
            MoveKind::Capture => Some(mv.to),
            MoveKind::EnPassant => Some(Square::new(mv.to.file(), mv.from.rank())),
            _ => None,
        };

        // Remove the captured piece, which has to be an enemy piece.
        // For en passant, it also has to be a pawn.
        if let Some(square) = captured {
            match next.board.remove(square) {
                Some(victim)
                    if victim.color != us
                        && (mv.kind != MoveKind::EnPassant || victim.kind == PieceKind::Pawn) => {}
                _ => return Err(MakeMoveError::InvalidCapture(square)),
            }
        }

        // The piece to place on `mv.to`.
        // This is either `piece` or the piece it's promoting to.
        let arriving = Piece {
            color: us,
            kind: mv.promotion.unwrap_or(piece.kind),
        };

        // Make sure `mv.to` is empty.
        if next.board.piece_at(mv.to).is_some() {
            return Err(MakeMoveError::MislabeledCapture(mv.to));
        }

        // Place `arriving` on `mv.to`.
        next.board.put(mv.to, arriving);

        // For a castle, also move the rook.
        if mv.kind == MoveKind::Castle {
            // Get the rook's from and to squares.
            let (rook_from, rook_to) = match mv.to.file() {
                File::G => {
                    // Kingside
                    (
                        Square::new(File::H, mv.to.rank()),
                        Square::new(File::F, mv.to.rank()),
                    )
                }
                File::C => {
                    // Queenside
                    (
                        Square::new(File::A, mv.to.rank()),
                        Square::new(File::D, mv.to.rank()),
                    )
                }
                _ => {
                    return Err(MakeMoveError::InvalidCastle(mv.from));
                }
            };

            // Remove the rook.
            let Some(rook) = next
                .board
                .remove(rook_from)
                .filter(|p| p.kind == PieceKind::Rook && p.color == us)
            else {
                return Err(MakeMoveError::InvalidCastle(mv.from));
            };

            // Make sure `rook_to` is empty.
            if next.board.piece_at(rook_to).is_some() {
                return Err(MakeMoveError::InvalidCastle(mv.from));
            }

            // Place the rook in its new position.
            next.board.put(rook_to, rook);
        }

        // Remove castling rights where applicable.
        next.castling_rights = self
            .castling_rights
            .without(rights_lost(mv.from))
            .without(rights_lost(mv.to));

        // Set or clear en passant target.
        next.en_passant_target = if mv.kind == MoveKind::DoublePush {
            match us {
                Color::White => Some(Square::new(mv.to.file(), Rank::Three)),
                Color::Black => Some(Square::new(mv.to.file(), Rank::Six)),
            }
        } else {
            None
        };

        // Reset the halfmove clock after a capture or a pawn move.
        // Otherwise, increment it.
        if piece.kind == PieceKind::Pawn || mv.kind == MoveKind::Capture {
            next.halfmove_clock = 0;
        } else {
            next.halfmove_clock = self.halfmove_clock.saturating_add(1);
        }

        // Increment the fullmove number if Black just moved.
        if us == Color::Black {
            next.fullmove_number = self.fullmove_number.saturating_add(1);
        }

        // Flip the side to move.
        next.side_to_move = self.side_to_move.opposite();

        Ok(next)
    }

    /// Checks if the side to move's king is in check.
    #[must_use]
    pub fn in_check(&self) -> bool {
        let us = self.side_to_move;
        let them = us.opposite();

        let Some(king_square) = self.board.king_square(us) else {
            // If there is no king, the king isn't technically in check.
            return false;
        };

        self.board.is_attacked(king_square, them)
    }
}

#[cfg(test)]
mod tests {
    use crate::STARTPOS;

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

    /// Parses `fen`, plays the UCI move `uci` on it, and returns the resulting FEN.
    fn after(fen: &str, uci: &str) -> String {
        let position: Position = fen.parse().unwrap();
        let mv = Move::from_uci(uci, &position).unwrap();
        position.make_move(mv).unwrap().to_string()
    }

    #[test]
    fn quiet_move() {
        let expected = "rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1";

        assert_eq!(after(STARTPOS, "g1f3"), expected);
    }

    #[test]
    fn double_push_sets_en_passant() {
        let white_expected = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        let black_expected = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2";

        assert_eq!(after(STARTPOS, "e2e4"), white_expected);
        assert_eq!(after(white_expected, "e7e5"), black_expected);
    }

    #[test]
    fn capture() {
        let fen = "rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2";
        let expected = "rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2";

        assert_eq!(after(fen, "e4d5"), expected);
    }

    #[test]
    fn en_passant() {
        let fen = "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3";
        let expected = "rnbqkbnr/ppp1p1pp/5P2/3p4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 3";

        assert_eq!(after(fen, "e5f6"), expected);
    }

    #[test]
    fn castles() {
        let white = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
        let white_kingside = "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1";
        let white_queenside = "r3k2r/8/8/8/8/8/8/2KR3R b kq - 1 1";

        let black = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1";
        let black_kingside = "r4rk1/8/8/8/8/8/8/R3K2R w KQ - 1 2";
        let black_queenside = "2kr3r/8/8/8/8/8/8/R3K2R w KQ - 1 2";

        assert_eq!(after(white, "e1g1"), white_kingside);
        assert_eq!(after(white, "e1c1"), white_queenside);

        assert_eq!(after(black, "e8g8"), black_kingside);
        assert_eq!(after(black, "e8c8"), black_queenside);
    }

    #[test]
    fn promotions() {
        let push = "k7/4P3/8/8/8/8/8/7K w - - 0 1";
        let push_expected = "k3Q3/8/8/8/8/8/8/7K b - - 0 1";

        let capture = "k2r4/4P3/8/8/8/8/8/7K w - - 0 1";
        let capture_expected = "k2N4/8/8/8/8/8/8/7K b - - 0 1";

        assert_eq!(after(push, "e7e8q"), push_expected);
        assert_eq!(after(capture, "e7d8n"), capture_expected);
    }

    #[test]
    fn castling_rights_lost() {
        let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
        let king_moved = "r3k2r/8/8/8/8/8/4K3/R6R b kq - 1 1";
        let rook_moved = "r3k2r/8/8/8/8/8/7R/R3K3 b Qkq - 1 1";
        let rook_captured = "R3k2r/8/8/8/8/8/8/4K2R b Kk - 0 1";

        assert_eq!(after(fen, "e1e2"), king_moved);
        assert_eq!(after(fen, "h1h2"), rook_moved);
        assert_eq!(after(fen, "a1a8"), rook_captured);
    }

    #[test]
    fn clocks() {
        let fen = "k7/8/8/8/8/8/8/K7 w - - 5 10";
        let expected = "k7/8/8/8/8/8/8/1K6 b - - 6 10";

        let maxed = "k7/8/8/8/8/8/8/K7 b - - 65535 65535";
        let maxed_expected = "1k6/8/8/8/8/8/8/K7 w - - 65535 65535";

        assert_eq!(after(fen, "a1b1"), expected);
        assert_eq!(after(maxed, "a8b8"), maxed_expected);
    }

    /// Builds a non-promotion `Move`, for hand-made invalid moves in the error tests.
    fn mv(from: Square, to: Square, kind: MoveKind) -> Move {
        Move {
            from,
            to,
            kind,
            promotion: None,
        }
    }

    #[test]
    fn invalid_moves_return_errors() {
        let start = Position::startpos();

        let empty = mv(Square::E4, Square::E5, MoveKind::Quiet);
        let wrong_color = mv(Square::E7, Square::E5, MoveKind::DoublePush);

        assert_eq!(
            start.make_move(empty),
            Err(MakeMoveError::EmptySquare(Square::E4))
        );
        assert_eq!(
            start.make_move(wrong_color),
            Err(MakeMoveError::WrongColor(Square::E7))
        );

        let capture_own = mv(Square::E1, Square::E2, MoveKind::Capture);
        let capture_empty = mv(Square::G1, Square::F3, MoveKind::Capture);

        assert_eq!(
            start.make_move(capture_own),
            Err(MakeMoveError::InvalidCapture(Square::E2))
        );
        assert_eq!(
            start.make_move(capture_empty),
            Err(MakeMoveError::InvalidCapture(Square::F3))
        );

        let open_center: Position = "rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2"
            .parse()
            .unwrap();
        let quiet_onto_pawn = mv(Square::E4, Square::D5, MoveKind::Quiet);

        assert_eq!(
            open_center.make_move(quiet_onto_pawn),
            Err(MakeMoveError::MislabeledCapture(Square::D5))
        );

        let no_victim: Position = "k7/8/8/4P3/8/8/8/7K w - d6 0 1".parse().unwrap();
        let own_victim: Position = "k7/8/8/3NP3/8/8/8/7K w - d6 0 1".parse().unwrap();
        let knight_victim: Position = "k7/8/8/3nP3/8/8/8/7K w - d6 0 1".parse().unwrap();
        let en_passant = mv(Square::E5, Square::D6, MoveKind::EnPassant);

        assert_eq!(
            no_victim.make_move(en_passant),
            Err(MakeMoveError::InvalidCapture(Square::D5))
        );
        assert_eq!(
            own_victim.make_move(en_passant),
            Err(MakeMoveError::InvalidCapture(Square::D5))
        );
        assert_eq!(
            knight_victim.make_move(en_passant),
            Err(MakeMoveError::InvalidCapture(Square::D5))
        );

        let castle_position: Position = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1".parse().unwrap();
        let bishop_on_f1: Position = "r3k2r/8/8/8/8/8/8/R3KB1R w KQkq - 0 1".parse().unwrap();
        let no_rook: Position = "4k3/8/8/8/8/8/8/4K3 w - - 0 1".parse().unwrap();
        let bad_castle_file = mv(Square::E1, Square::F1, MoveKind::Castle);
        let kingside_castle = mv(Square::E1, Square::G1, MoveKind::Castle);

        assert_eq!(
            castle_position.make_move(bad_castle_file),
            Err(MakeMoveError::InvalidCastle(Square::E1))
        );
        assert_eq!(
            bishop_on_f1.make_move(kingside_castle),
            Err(MakeMoveError::InvalidCastle(Square::E1))
        );
        assert_eq!(
            no_rook.make_move(kingside_castle),
            Err(MakeMoveError::InvalidCastle(Square::E1))
        );
    }

    #[test]
    fn in_check_when_king_attacked() {
        let position: Position = "4k3/8/8/8/8/8/8/4K2r w - - 0 1".parse().unwrap();

        assert!(position.in_check());
    }

    #[test]
    fn not_in_check_at_startpos() {
        let position = Position::startpos();

        assert!(!position.in_check());
    }

    #[test]
    fn in_check_only_considers_side_to_move() {
        let position: Position = "4k2R/8/8/8/8/8/8/4K3 w - - 0 1".parse().unwrap();

        assert!(!position.in_check());
    }
}
