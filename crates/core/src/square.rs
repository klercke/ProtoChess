//! Board coordinates, including files, ranks, and squares.

use std::{fmt, str};

/// A vertical column of the board, from file a to file h.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum File {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

impl File {
    /// Every file in index order.
    pub const ALL: [Self; 8] = [
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
    ];

    /// Returns the file's index, from 0 to 7.
    #[must_use]
    pub const fn to_index(self) -> u8 {
        self as u8
    }

    /// Returns the file from the given index, or `None` if the index is invalid.
    #[must_use]
    pub const fn from_index(idx: u8) -> Option<Self> {
        if idx > 7 {
            None
        } else {
            Some(Self::ALL[idx as usize])
        }
    }

    /// Returns the file's character, from `'a'` to `'h'`.
    #[must_use]
    pub const fn to_char(self) -> char {
        match self {
            Self::A => 'a',
            Self::B => 'b',
            Self::C => 'c',
            Self::D => 'd',
            Self::E => 'e',
            Self::F => 'f',
            Self::G => 'g',
            Self::H => 'h',
        }
    }

    /// Returns the file for the given character, or `None` if it isn't `'a'` through `'h'`.
    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            'a' => Some(Self::A),
            'b' => Some(Self::B),
            'c' => Some(Self::C),
            'd' => Some(Self::D),
            'e' => Some(Self::E),
            'f' => Some(Self::F),
            'g' => Some(Self::G),
            'h' => Some(Self::H),
            _ => None,
        }
    }
}

/// A horizontal row of the board, from rank 1 (White's back rank) to rank 8 (Black's back rank).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Rank {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
}

impl Rank {
    /// Every rank in index order.
    pub const ALL: [Self; 8] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
        Self::Seven,
        Self::Eight,
    ];

    /// Returns the rank's index, from 0 to 7.
    #[must_use]
    pub const fn to_index(self) -> u8 {
        self as u8
    }

    /// Returns the rank from the given index, or `None` if the index is invalid.
    #[must_use]
    pub const fn from_index(idx: u8) -> Option<Self> {
        if idx > 7 {
            None
        } else {
            Some(Self::ALL[idx as usize])
        }
    }

    /// Returns the rank's character, from `'1'` to `'8'`.
    #[must_use]
    pub const fn to_char(self) -> char {
        match self {
            Self::One => '1',
            Self::Two => '2',
            Self::Three => '3',
            Self::Four => '4',
            Self::Five => '5',
            Self::Six => '6',
            Self::Seven => '7',
            Self::Eight => '8',
        }
    }

    /// Returns the rank for the given character, or `None` if it isn't `'1'` through `'8'`.
    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            '1' => Some(Self::One),
            '2' => Some(Self::Two),
            '3' => Some(Self::Three),
            '4' => Some(Self::Four),
            '5' => Some(Self::Five),
            '6' => Some(Self::Six),
            '7' => Some(Self::Seven),
            '8' => Some(Self::Eight),
            _ => None,
        }
    }
}

/// A square on the board, from a1 at index 0 to h8 at index 63.
/// The index is `rank * 8 + file`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Square {
    A1,
    B1,
    C1,
    D1,
    E1,
    F1,
    G1,
    H1,
    A2,
    B2,
    C2,
    D2,
    E2,
    F2,
    G2,
    H2,
    A3,
    B3,
    C3,
    D3,
    E3,
    F3,
    G3,
    H3,
    A4,
    B4,
    C4,
    D4,
    E4,
    F4,
    G4,
    H4,
    A5,
    B5,
    C5,
    D5,
    E5,
    F5,
    G5,
    H5,
    A6,
    B6,
    C6,
    D6,
    E6,
    F6,
    G6,
    H6,
    A7,
    B7,
    C7,
    D7,
    E7,
    F7,
    G7,
    H7,
    A8,
    B8,
    C8,
    D8,
    E8,
    F8,
    G8,
    H8,
}

impl Square {
    /// Every square in index order, a1 through h8.
    pub const ALL: [Self; 64] = [
        Self::A1,
        Self::B1,
        Self::C1,
        Self::D1,
        Self::E1,
        Self::F1,
        Self::G1,
        Self::H1,
        Self::A2,
        Self::B2,
        Self::C2,
        Self::D2,
        Self::E2,
        Self::F2,
        Self::G2,
        Self::H2,
        Self::A3,
        Self::B3,
        Self::C3,
        Self::D3,
        Self::E3,
        Self::F3,
        Self::G3,
        Self::H3,
        Self::A4,
        Self::B4,
        Self::C4,
        Self::D4,
        Self::E4,
        Self::F4,
        Self::G4,
        Self::H4,
        Self::A5,
        Self::B5,
        Self::C5,
        Self::D5,
        Self::E5,
        Self::F5,
        Self::G5,
        Self::H5,
        Self::A6,
        Self::B6,
        Self::C6,
        Self::D6,
        Self::E6,
        Self::F6,
        Self::G6,
        Self::H6,
        Self::A7,
        Self::B7,
        Self::C7,
        Self::D7,
        Self::E7,
        Self::F7,
        Self::G7,
        Self::H7,
        Self::A8,
        Self::B8,
        Self::C8,
        Self::D8,
        Self::E8,
        Self::F8,
        Self::G8,
        Self::H8,
    ];

    /// Returns the square's index, from 0 to 63.
    #[must_use]
    pub const fn to_index(self) -> u8 {
        self as u8
    }

    /// Returns the square from the given index, or `None` if the index is invalid.
    #[must_use]
    pub const fn from_index(idx: u8) -> Option<Self> {
        if idx > 63 {
            None
        } else {
            Some(Self::ALL[idx as usize])
        }
    }

    /// Creates a new `Square` from a `File` and `Rank`.
    #[must_use]
    pub const fn new(file: File, rank: Rank) -> Self {
        Self::ALL[(rank.to_index() * 8 + file.to_index()) as usize]
    }

    /// Returns the `Rank` of a `Square`.
    #[must_use]
    pub const fn rank(self) -> Rank {
        Rank::ALL[(self.to_index() / 8) as usize]
    }

    /// Returns the `File` of a `Square`.
    #[must_use]
    pub const fn file(self) -> File {
        File::ALL[(self.to_index() % 8) as usize]
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}{}", self.file().to_char(), self.rank().to_char())
    }
}

/// An error returned when parsing a `Square` from a string fails.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct ParseSquareError;

impl fmt::Display for ParseSquareError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid square")
    }
}

impl std::error::Error for ParseSquareError {}

impl str::FromStr for Square {
    type Err = ParseSquareError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();

        let file = chars
            .next()
            .and_then(File::from_char)
            .ok_or(ParseSquareError)?;
        let rank = chars
            .next()
            .and_then(Rank::from_char)
            .ok_or(ParseSquareError)?;

        // Too many characters
        if chars.next().is_some() {
            return Err(ParseSquareError);
        }

        Ok(Self::new(file, rank))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_index_round_trip() {
        for (i, rank) in Rank::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(rank.to_index()), i);
            assert_eq!(Rank::from_index(rank.to_index()), Some(rank));
        }
    }

    #[test]
    fn file_index_round_trip() {
        for (i, file) in File::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(file.to_index()), i);
            assert_eq!(File::from_index(file.to_index()), Some(file));
        }
    }

    #[test]
    fn square_index_round_trip() {
        for square in Square::ALL {
            assert_eq!(Square::from_index(square.to_index()), Some(square));
        }
    }

    #[test]
    fn rank_char_round_trip() {
        for rank in Rank::ALL {
            assert_eq!(Rank::from_char(rank.to_char()), Some(rank));
        }
    }

    #[test]
    fn file_char_round_trip() {
        for file in File::ALL {
            assert_eq!(File::from_char(file.to_char()), Some(file));
        }
    }

    #[test]
    fn square_string_round_trip() {
        for square in Square::ALL {
            assert_eq!(square.to_string().parse::<Square>(), Ok(square));
        }
    }

    #[test]
    fn square_new_round_trip() {
        for square in Square::ALL {
            assert_eq!(Square::new(square.file(), square.rank()), square);
        }
    }

    #[test]
    fn invalid_indices_rejected() {
        assert_eq!(Rank::from_index(8), None);
        assert_eq!(File::from_index(8), None);
        assert_eq!(Rank::from_index(u8::MAX), None);
        assert_eq!(File::from_index(u8::MAX), None);
        assert_eq!(Square::from_index(64), None);
    }

    #[test]
    fn invalid_chars_rejected() {
        for c in ['0', '9', 'a', ' '] {
            assert_eq!(Rank::from_char(c), None, "rank accepted {c:?}");
        }
        for c in ['i', 'A', 'H', '1', ' '] {
            assert_eq!(File::from_char(c), None, "file accepted {c:?}");
        }
    }

    #[test]
    fn invalid_algebraic_notation_rejected() {
        assert_eq!("invalid".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("a9".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("z5".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("e0".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("h".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("5".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("E4".parse::<Square>(), Err(ParseSquareError));
        assert_eq!("e4x".parse::<Square>(), Err(ParseSquareError));
    }

    #[test]
    fn square_all_matches_index() {
        for (i, square) in Square::ALL.into_iter().enumerate() {
            assert_eq!(square as usize, i);
        }
    }

    #[test]
    fn square_spot_checks() {
        assert_eq!("a1".parse::<Square>(), Ok(Square::A1));
        assert_eq!(Square::A1.to_index(), 0);

        assert_eq!("e4".parse::<Square>(), Ok(Square::E4));
        assert_eq!(Square::E4.to_index(), 28);

        assert_eq!("h8".parse::<Square>(), Ok(Square::H8));
        assert_eq!(Square::H8.to_index(), 63);
    }
}
