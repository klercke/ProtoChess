//! Types representing pieces, including color, piece kinds, and colored pieces.

/// The two sides of a chess game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    /// Returns the other color.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

/// The kind of a piece, independent of color.
/// Variants are ordered by rough material value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl PieceKind {
    /// An array containing all 6 variants of `PieceKind`.
    pub const ALL: [Self; 6] = [
        Self::Pawn,
        Self::Knight,
        Self::Bishop,
        Self::Rook,
        Self::Queen,
        Self::King,
    ];

    /// Returns the `PieceKind` for a lowercase letter, or `None` if `c` isn't one.
    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            'p' => Some(Self::Pawn),
            'n' => Some(Self::Knight),
            'b' => Some(Self::Bishop),
            'r' => Some(Self::Rook),
            'q' => Some(Self::Queen),
            'k' => Some(Self::King),
            _ => None,
        }
    }

    /// Returns a `PieceKind`'s corresponding lowercase letter.
    #[must_use]
    pub const fn to_char(self) -> char {
        match self {
            Self::Pawn => 'p',
            Self::Knight => 'n',
            Self::Bishop => 'b',
            Self::Rook => 'r',
            Self::Queen => 'q',
            Self::King => 'k',
        }
    }
}

/// A piece of a specific color, such as a white queen or black knight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    /// Which side the piece belongs to.
    pub color: Color,
    /// What kind of piece it is.
    pub kind: PieceKind,
}

impl Piece {
    /// Returns the `Piece` for a given letter, where white is capital and black is lowercase.
    /// Returns `None` for invalid characters.
    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        let color = if c.is_ascii_uppercase() {
            Color::White
        } else {
            Color::Black
        };
        // This can't be a ? in a const fn.
        let Some(kind) = PieceKind::from_char(c.to_ascii_lowercase()) else {
            return None;
        };

        Some(Self { color, kind })
    }

    /// Returns the letter for this piece, capital for white and lowercase for black.
    #[must_use]
    pub const fn to_char(self) -> char {
        let kind_char = self.kind.to_char();

        match self.color {
            Color::White => kind_char.to_ascii_uppercase(),
            Color::Black => kind_char,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_opposites() {
        assert_eq!(Color::White.opposite(), Color::Black);
        assert_eq!(Color::Black.opposite(), Color::White);
    }
}
