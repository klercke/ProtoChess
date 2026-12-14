//! FEN parsing and output for `Position`.

use std::{error, fmt, str};

use crate::{Board, CastlingRights, Color, File, Piece, Position, Rank, Square};

/// The FEN string for the starting position.
pub const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// An error returned when parsing an invalid FEN string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FenError {
    /// The string did not have 4 or 6 whitespace-separated fields.
    WrongFieldCount(usize),
    /// The piece placement did not have exactly 8 ranks.
    WrongRankCount(usize),
    /// A rank in the piece placement did not cover exactly 8 files.
    WrongFileCount(Rank, usize),
    /// The piece placement contained a character that is not a piece or digit.
    InvalidPiece(char),
    /// The side to move was not `w` or `b`.
    InvalidSideToMove(String),
    /// The castling field contained a character other than `-` or a subset of `KQkq` in order.
    InvalidCastling(char),
    /// The en passant field was not `-` or a valid square.
    InvalidEnPassant(String),
    /// The en passant square was not on rank 3 or 6.
    EnPassantWrongRank(Square),
    /// The halfmove clock was not a valid number.
    InvalidHalfmoveClock,
    /// The fullmove number was not a valid number of at least 1.
    InvalidFullmoveNumber,
}

impl fmt::Display for FenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongFieldCount(count) => {
                write!(f, "expected either 4 or 6 fields, found {count}")
            }
            Self::WrongRankCount(count) => write!(f, "expected exactly 8 ranks, found {count}"),
            Self::WrongFileCount(rank, count) => write!(
                f,
                "expected exactly 8 files in rank {}, found {count}",
                rank.to_char()
            ),
            Self::InvalidPiece(c) => write!(f, "'{c}' is not a valid piece character or digit"),
            Self::InvalidSideToMove(field) => {
                write!(f, "side to move must be either 'w' or 'b', found '{field}'")
            }
            Self::InvalidCastling(c) => write!(
                f,
                "castling rights must be '-' or a subset of 'KQkq' in that order, found '{c}' out of place"
            ),
            Self::InvalidEnPassant(field) => {
                write!(
                    f,
                    "en passant target must be '-' or a valid square, found '{field}'"
                )
            }
            Self::EnPassantWrongRank(square) => {
                write!(f, "en passant square {square} is not on rank 3 or 6")
            }
            Self::InvalidHalfmoveClock => write!(f, "halfmove clock was not a valid number"),
            Self::InvalidFullmoveNumber => write!(f, "fullmove number was not a valid number >= 1"),
        }
    }
}

impl error::Error for FenError {}

impl Position {
    /// Returns the standard starting position.
    ///
    /// # Panics
    ///
    /// Never, since `STARTPOS` is a known-valid constant.
    #[must_use]
    pub fn startpos() -> Self {
        STARTPOS.parse().expect("STARTPOS is valid FEN")
    }
}

impl str::FromStr for Position {
    type Err = FenError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let fields: Vec<_> = s.split_whitespace().collect();
        if !matches!(fields.len(), 4 | 6) {
            return Err(FenError::WrongFieldCount(fields.len()));
        }

        let board = parse_placement(fields[0])?;
        let side_to_move = parse_side_to_move(fields[1])?;
        let castling_rights = parse_castling(fields[2])?;
        let en_passant_target = parse_en_passant(fields[3])?;
        let (halfmove_clock, fullmove_number) = if fields.len() == 4 {
            (0, 1)
        } else {
            let halfmove_clock = fields[4]
                .parse::<u16>()
                .map_err(|_| FenError::InvalidHalfmoveClock)?;
            let fullmove_number = fields[5]
                .parse::<u16>()
                .ok()
                .filter(|&n| n >= 1)
                .ok_or(FenError::InvalidFullmoveNumber)?;
            (halfmove_clock, fullmove_number)
        };

        Ok(Self::new(
            board,
            side_to_move,
            castling_rights,
            en_passant_target,
            halfmove_clock,
            fullmove_number,
        ))
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in Rank::ALL.into_iter().rev() {
            let mut empty = 0;

            for file in File::ALL {
                match self.board().piece_at(Square::new(file, rank)) {
                    Some(piece) => {
                        if empty > 0 {
                            write!(f, "{empty}")?;
                            empty = 0;
                        }
                        write!(f, "{}", piece.to_char())?;
                    }
                    None => empty += 1,
                }
            }

            if empty > 0 {
                write!(f, "{empty}")?;
            }
            if rank != Rank::One {
                write!(f, "/")?;
            }
        }

        let side = match self.side_to_move() {
            Color::White => 'w',
            Color::Black => 'b',
        };
        write!(f, " {side} ")?;

        let rights = self.castling_rights();
        if rights == CastlingRights::NONE {
            write!(f, "-")?;
        } else {
            for (right, c) in [
                (CastlingRights::WHITE_KINGSIDE, 'K'),
                (CastlingRights::WHITE_QUEENSIDE, 'Q'),
                (CastlingRights::BLACK_KINGSIDE, 'k'),
                (CastlingRights::BLACK_QUEENSIDE, 'q'),
            ] {
                if rights.contains(right) {
                    write!(f, "{c}")?;
                }
            }
        }

        match self.en_passant_target() {
            Some(square) => write!(f, " {square}")?,
            None => write!(f, " -")?,
        }

        write!(f, " {} {}", self.halfmove_clock(), self.fullmove_number())
    }
}

/// Parses the placement part of a FEN string into a `Board`.
fn parse_placement(field: &str) -> Result<Board, FenError> {
    let ranks: Vec<&str> = field.split('/').collect();

    if ranks.len() != 8 {
        return Err(FenError::WrongRankCount(ranks.len()));
    }

    let mut board = Board::default();

    for (rank, rank_str) in Rank::ALL.into_iter().rev().zip(ranks) {
        let mut file = 0;
        for c in rank_str.chars() {
            if ('1'..='8').contains(&c) {
                file += c as usize - '0' as usize;
            } else {
                let piece = Piece::from_char(c).ok_or(FenError::InvalidPiece(c))?;
                if file < 8 {
                    let square = Square::new(File::ALL[file], rank);
                    board.put(square, piece);
                }
                file += 1;
            }
        }
        if file != 8 {
            return Err(FenError::WrongFileCount(rank, file));
        }
    }

    Ok(board)
}

/// Parses the side to move part of a FEN string into a `Color`.
fn parse_side_to_move(field: &str) -> Result<Color, FenError> {
    match field {
        "w" => Ok(Color::White),
        "b" => Ok(Color::Black),
        _ => Err(FenError::InvalidSideToMove(field.to_string())),
    }
}

/// Parses the castling rights part of a FEN string into a `CastlingRights`.
fn parse_castling(field: &str) -> Result<CastlingRights, FenError> {
    let mut res = CastlingRights::NONE;

    if field == "-" {
        return Ok(res);
    }

    let mut last = None;

    for c in field.chars() {
        let (index, right) = match c {
            'K' => (0, CastlingRights::WHITE_KINGSIDE),
            'Q' => (1, CastlingRights::WHITE_QUEENSIDE),
            'k' => (2, CastlingRights::BLACK_KINGSIDE),
            'q' => (3, CastlingRights::BLACK_QUEENSIDE),
            _ => return Err(FenError::InvalidCastling(c)),
        };

        // Rights must appear in `KQkq` order, which also rules out duplicates.
        if last.is_some_and(|prev| index <= prev) {
            return Err(FenError::InvalidCastling(c));
        }

        last = Some(index);
        res = res.with(right);
    }

    Ok(res)
}

/// Parses the en passant target part of a FEN string into an `Option<Square>`.
fn parse_en_passant(field: &str) -> Result<Option<Square>, FenError> {
    if field == "-" {
        return Ok(None);
    }

    let square = field
        .parse::<Square>()
        .map_err(|_| FenError::InvalidEnPassant(field.to_string()))?;

    if !matches!(square.rank(), Rank::Three | Rank::Six) {
        return Err(FenError::EnPassantWrongRank(square));
    }

    Ok(Some(square))
}

#[cfg(test)]
mod tests {
    use crate::PieceKind;

    use super::*;

    const ROUND_TRIP: [&str; 6] = [
        STARTPOS,
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
    ];

    #[test]
    fn perft_positions_round_trip() {
        for fen in ROUND_TRIP {
            let position: Position = fen.parse().unwrap();
            assert_eq!(position.to_string(), fen);
        }
    }

    #[test]
    fn startpos_fields() {
        let position = Position::startpos();
        let board = position.board();

        assert_eq!(board.occupied().len(), 32);
        assert_eq!(
            board.piece_at(Square::E1),
            Some(Piece {
                color: Color::White,
                kind: PieceKind::King,
            })
        );
        assert_eq!(
            board.piece_at(Square::D8),
            Some(Piece {
                color: Color::Black,
                kind: PieceKind::Queen,
            })
        );
        assert_eq!(board.piece_at(Square::E4), None);

        assert_eq!(position.side_to_move(), Color::White);
        assert_eq!(position.castling_rights(), CastlingRights::ALL);
        assert_eq!(position.en_passant_target(), None);
        assert_eq!(position.halfmove_clock(), 0);
        assert_eq!(position.fullmove_number(), 1);
    }

    #[test]
    fn four_field_fen_defaults_clocks() {
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
        let position: Position = kiwipete.parse().unwrap();

        assert_eq!(position.halfmove_clock(), 0);
        assert_eq!(position.fullmove_number(), 1);
        assert_eq!(position.to_string(), format!("{kiwipete} 0 1"));
    }

    #[test]
    fn en_passant_target_parses() {
        let fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        let position: Position = fen.parse().unwrap();

        assert_eq!(position.en_passant_target(), Some(Square::E3));
        assert_eq!(position.to_string(), fen);
    }

    #[test]
    fn bad_fens_return_correct_error() {
        let cases = [
            ("8/8/8/8/8/8/8/8 w - - 0", FenError::WrongFieldCount(5)),
            (
                "8p/8/8/8/8/8/8/8 w - - 0 1",
                FenError::WrongFileCount(Rank::Eight, 9),
            ),
            (
                "3n/8/8/8/8/8/8/8 w - - 0 1",
                FenError::WrongFileCount(Rank::Eight, 4),
            ),
            ("8/8/8/8/8/8/8 w - - 0 1", FenError::WrongRankCount(7)),
            ("8x/8/8/8/8/8/8/8 w - - 0 1", FenError::InvalidPiece('x')),
            ("08/8/8/8/8/8/8/8 w - - 0 1", FenError::InvalidPiece('0')),
            (
                "8/8/8/8/8/8/8/8 x - - 0 1",
                FenError::InvalidSideToMove("x".to_string()),
            ),
            ("8/8/8/8/8/8/8/8 w a - 0 1", FenError::InvalidCastling('a')),
            ("8/8/8/8/8/8/8/8 w KK - 0 1", FenError::InvalidCastling('K')),
            ("8/8/8/8/8/8/8/8 w QK - 0 1", FenError::InvalidCastling('K')),
            (
                "8/8/8/8/8/8/8/8 w - z9 0 1",
                FenError::InvalidEnPassant("z9".to_string()),
            ),
            (
                "8/8/8/8/8/8/8/8 w - a4 0 1",
                FenError::EnPassantWrongRank(Square::A4),
            ),
            ("8/8/8/8/8/8/8/8 w - - x 1", FenError::InvalidHalfmoveClock),
            ("8/8/8/8/8/8/8/8 w - - 0 x", FenError::InvalidFullmoveNumber),
            ("8/8/8/8/8/8/8/8 w - - 0 0", FenError::InvalidFullmoveNumber),
        ];

        for (fen, expected) in cases {
            assert_eq!(fen.parse::<Position>(), Err(expected), "{fen}");
        }
    }
}
