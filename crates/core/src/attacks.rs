//! Statically-generated attack `Bitboard` masks for pieces.

use crate::{Bitboard, Color, Square};

static KNIGHT_ATTACKS: [Bitboard; 64] = build_knight_attacks();
static KING_ATTACKS: [Bitboard; 64] = build_king_attacks();
static PAWN_ATTACKS: [[Bitboard; 64]; 2] = build_pawn_attacks();

/// Returns the attack mask for a knight on `square`.
#[must_use]
pub const fn knight_attacks(square: Square) -> Bitboard {
    KNIGHT_ATTACKS[square.to_index() as usize]
}

/// Returns the attack mask for a king on `square`.
#[must_use]
pub const fn king_attacks(square: Square) -> Bitboard {
    KING_ATTACKS[square.to_index() as usize]
}

/// Returns the attack mask for a `color` pawn on `square`.
#[must_use]
pub const fn pawn_attacks(color: Color, square: Square) -> Bitboard {
    PAWN_ATTACKS[color as usize][square.to_index() as usize]
}

const fn build_knight_attacks() -> [Bitboard; 64] {
    let mut table = [Bitboard::EMPTY; 64];
    let mut i = 0;

    let west_1 = !Bitboard::FILE_A.0;
    let east_1 = !Bitboard::FILE_H.0;
    let west_2 = !(Bitboard::FILE_A.0 | Bitboard::FILE_B.0);
    let east_2 = !(Bitboard::FILE_G.0 | Bitboard::FILE_H.0);

    // A `for` loop and iter methods can't be used in a `const fn`, so we use a while loop
    while i < 64 {
        let bit = 1u64 << i;

        let mut attacks = 0u64;

        attacks |= (bit & west_1) << 15; // NNW
        attacks |= (bit & east_1) << 17; // NNE
        attacks |= (bit & west_2) << 6; // WNW
        attacks |= (bit & east_2) << 10; // ENE
        attacks |= (bit & east_2) >> 6; // ESE
        attacks |= (bit & west_2) >> 10; // WSW
        attacks |= (bit & east_1) >> 15; // SSE
        attacks |= (bit & west_1) >> 17; // SSW

        table[i] = Bitboard(attacks);

        i += 1;
    }

    table
}

const fn build_king_attacks() -> [Bitboard; 64] {
    let mut table = [Bitboard::EMPTY; 64];
    let mut i = 0;

    let west_1 = !Bitboard::FILE_A.0;
    let east_1 = !Bitboard::FILE_H.0;

    // A `for` loop and iter methods can't be used in a `const fn`, so we use a while loop
    while i < 64 {
        let bit = 1u64 << i;

        let mut attacks = 0u64;

        attacks |= (bit & east_1) << 9; // NE
        attacks |= bit << 8; // N
        attacks |= (bit & west_1) << 7; // NW
        attacks |= (bit & east_1) << 1; // E
        attacks |= (bit & west_1) >> 9; // SW
        attacks |= bit >> 8; // S
        attacks |= (bit & east_1) >> 7; // SE
        attacks |= (bit & west_1) >> 1; // W

        table[i] = Bitboard(attacks);

        i += 1;
    }

    table
}

const fn build_pawn_attacks() -> [[Bitboard; 64]; 2] {
    let mut white_table = [Bitboard::EMPTY; 64];
    let mut black_table = [Bitboard::EMPTY; 64];
    let mut i = 0;

    let west_1 = !Bitboard::FILE_A.0;
    let east_1 = !Bitboard::FILE_H.0;

    // A `for` loop and iter methods can't be used in a `const fn`, so we use a while loop
    while i < 64 {
        let bit = 1u64 << i;

        let mut white_attacks = 0u64;
        let mut black_attacks = 0u64;

        white_attacks |= (bit & east_1) << 9; // NE
        white_attacks |= (bit & west_1) << 7; // NW

        black_attacks |= (bit & west_1) >> 9; // SW
        black_attacks |= (bit & east_1) >> 7; // SE

        white_table[i] = Bitboard(white_attacks);
        black_table[i] = Bitboard(black_attacks);

        i += 1;
    }

    [white_table, black_table]
}

#[cfg(test)]
mod tests {
    use crate::{File, Rank};

    use super::*;

    #[test]
    fn knight_attacks_from_center() {
        assert_eq!(
            knight_attacks(Square::D4),
            Bitboard::EMPTY
                .with(Square::C2)
                .with(Square::E2)
                .with(Square::B3)
                .with(Square::F3)
                .with(Square::B5)
                .with(Square::F5)
                .with(Square::C6)
                .with(Square::E6)
        );
    }

    #[test]
    fn knight_attacks_from_corner() {
        assert_eq!(
            knight_attacks(Square::A1),
            Bitboard::EMPTY.with(Square::B3).with(Square::C2)
        );
        assert_eq!(
            knight_attacks(Square::H8),
            Bitboard::EMPTY.with(Square::G6).with(Square::F7)
        );
    }

    #[test]
    fn knight_attacks_from_edge() {
        assert_eq!(
            knight_attacks(Square::A4),
            Bitboard::EMPTY
                .with(Square::B2)
                .with(Square::C3)
                .with(Square::C5)
                .with(Square::B6)
        );
        assert_eq!(
            knight_attacks(Square::H5),
            Bitboard::EMPTY
                .with(Square::G3)
                .with(Square::F4)
                .with(Square::F6)
                .with(Square::G7)
        );
    }

    #[test]
    fn king_attacks_from_center() {
        assert_eq!(
            king_attacks(Square::D4),
            Bitboard::EMPTY
                .with(Square::C3)
                .with(Square::D3)
                .with(Square::E3)
                .with(Square::C4)
                .with(Square::E4)
                .with(Square::C5)
                .with(Square::D5)
                .with(Square::E5)
        );
    }

    #[test]
    fn king_attacks_from_corner() {
        assert_eq!(
            king_attacks(Square::A1),
            Bitboard::EMPTY
                .with(Square::A2)
                .with(Square::B1)
                .with(Square::B2)
        );
        assert_eq!(
            king_attacks(Square::H8),
            Bitboard::EMPTY
                .with(Square::G7)
                .with(Square::G8)
                .with(Square::H7)
        );
    }

    #[test]
    fn king_attacks_from_edge() {
        assert_eq!(
            king_attacks(Square::A4),
            Bitboard::EMPTY
                .with(Square::A3)
                .with(Square::A5)
                .with(Square::B3)
                .with(Square::B4)
                .with(Square::B5)
        );
    }

    #[test]
    fn pawn_attacks_white() {
        assert_eq!(
            pawn_attacks(Color::White, Square::E4),
            Bitboard::EMPTY.with(Square::D5).with(Square::F5)
        );
        assert_eq!(
            pawn_attacks(Color::White, Square::A2),
            Bitboard::EMPTY.with(Square::B3)
        );
        assert_eq!(
            pawn_attacks(Color::White, Square::H2),
            Bitboard::EMPTY.with(Square::G3)
        );
    }

    #[test]
    fn pawn_attacks_black() {
        assert_eq!(
            pawn_attacks(Color::Black, Square::E5),
            Bitboard::EMPTY.with(Square::D4).with(Square::F4)
        );
        assert_eq!(
            pawn_attacks(Color::Black, Square::A7),
            Bitboard::EMPTY.with(Square::B6)
        );
        assert_eq!(
            pawn_attacks(Color::Black, Square::H7),
            Bitboard::EMPTY.with(Square::G6)
        );
    }

    #[test]
    fn pawn_attacks_off_board_are_empty() {
        for file in File::ALL {
            assert!(pawn_attacks(Color::White, Square::new(file, Rank::Eight)).is_empty());
            assert!(pawn_attacks(Color::Black, Square::new(file, Rank::One)).is_empty());
        }
    }

    #[test]
    fn attack_totals() {
        let total = |attacks: fn(Square) -> Bitboard| -> usize {
            Square::ALL
                .iter()
                .map(|&square| attacks(square).len())
                .sum()
        };

        assert_eq!(total(knight_attacks), 336);
        assert_eq!(total(king_attacks), 420);
        assert_eq!(total(|square| pawn_attacks(Color::White, square)), 98);
        assert_eq!(total(|square| pawn_attacks(Color::Black, square)), 98);
    }

    #[test]
    fn knight_and_king_attacks_are_symmetric() {
        for a in Square::ALL {
            for b in Square::ALL {
                assert_eq!(
                    knight_attacks(a).contains(b),
                    knight_attacks(b).contains(a),
                    "knight {a} and {b}"
                );
                assert_eq!(
                    king_attacks(a).contains(b),
                    king_attacks(b).contains(a),
                    "king {a} and {b}"
                );
            }
        }
    }

    #[test]
    fn pawn_attacks_mirror_between_colors() {
        for a in Square::ALL {
            for b in Square::ALL {
                assert_eq!(
                    pawn_attacks(Color::White, a).contains(b),
                    pawn_attacks(Color::Black, b).contains(a),
                    "white pawn {a} and black pawn {b}"
                );
            }
        }
    }
}
