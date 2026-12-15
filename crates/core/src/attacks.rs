//! Attack `Bitboard` masks for pieces.

use crate::{Bitboard, Color, Square};

const WEST_1: u64 = !Bitboard::FILE_A.0;
const EAST_1: u64 = !Bitboard::FILE_H.0;
const WEST_2: u64 = !(Bitboard::FILE_A.0 | Bitboard::FILE_B.0);
const EAST_2: u64 = !(Bitboard::FILE_G.0 | Bitboard::FILE_H.0);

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

/// Returns the attack mask for a bishop on `square` with pieces on `occupied`.
#[must_use]
pub fn bishop_attacks(square: Square, occupied: Bitboard) -> Bitboard {
    cast_ray(square, occupied, north_west)
        | cast_ray(square, occupied, north_east)
        | cast_ray(square, occupied, south_west)
        | cast_ray(square, occupied, south_east)
}

/// Returns the attack mask for a rook on `square` with pieces on `occupied`.
#[must_use]
pub fn rook_attacks(square: Square, occupied: Bitboard) -> Bitboard {
    cast_ray(square, occupied, north)
        | cast_ray(square, occupied, south)
        | cast_ray(square, occupied, east)
        | cast_ray(square, occupied, west)
}

/// Returns the attack mask for a queen on `square` with pieces on `occupied`.
#[must_use]
pub fn queen_attacks(square: Square, occupied: Bitboard) -> Bitboard {
    bishop_attacks(square, occupied) | rook_attacks(square, occupied)
}

const fn build_knight_attacks() -> [Bitboard; 64] {
    let mut table = [Bitboard::EMPTY; 64];
    let mut i = 0;

    // A `for` loop and iter methods can't be used in a `const fn`, so we use a while loop
    while i < 64 {
        let bit = 1u64 << i;

        let mut attacks = 0u64;

        attacks |= (bit & WEST_1) << 15; // NNW
        attacks |= (bit & EAST_1) << 17; // NNE
        attacks |= (bit & WEST_2) << 6; // WNW
        attacks |= (bit & EAST_2) << 10; // ENE
        attacks |= (bit & EAST_2) >> 6; // ESE
        attacks |= (bit & WEST_2) >> 10; // WSW
        attacks |= (bit & EAST_1) >> 15; // SSE
        attacks |= (bit & WEST_1) >> 17; // SSW

        table[i] = Bitboard(attacks);

        i += 1;
    }

    table
}

const fn build_king_attacks() -> [Bitboard; 64] {
    let mut table = [Bitboard::EMPTY; 64];
    let mut i = 0;

    // A `for` loop and iter methods can't be used in a `const fn`, so we use a while loop
    while i < 64 {
        let bit = 1u64 << i;

        let mut attacks = 0u64;

        attacks |= (bit & EAST_1) << 9; // NE
        attacks |= bit << 8; // N
        attacks |= (bit & WEST_1) << 7; // NW
        attacks |= (bit & EAST_1) << 1; // E
        attacks |= (bit & WEST_1) >> 9; // SW
        attacks |= bit >> 8; // S
        attacks |= (bit & EAST_1) >> 7; // SE
        attacks |= (bit & WEST_1) >> 1; // W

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

/// Shifts every square in `b` one square north.
const fn north(b: u64) -> u64 {
    b << 8
}

/// Shifts every square in `b` one square south.
const fn south(b: u64) -> u64 {
    b >> 8
}

/// Shifts every square in `b` one square west.
const fn west(b: u64) -> u64 {
    (b & WEST_1) >> 1
}

/// Shifts every square in `b` one square east.
const fn east(b: u64) -> u64 {
    (b & EAST_1) << 1
}

/// Shifts every square in `b` one square northeast.
const fn north_east(b: u64) -> u64 {
    north(east(b))
}

/// Shifts every square in `b` one square northwest.
const fn north_west(b: u64) -> u64 {
    north(west(b))
}

/// Shifts every square in `b` one square southeast.
const fn south_east(b: u64) -> u64 {
    south(east(b))
}

/// Shifts every square in `b` one square southwest.
const fn south_west(b: u64) -> u64 {
    south(west(b))
}

/// Returns the squares reached by stepping from `square` in `step_direction`.
/// The walk stops at the board edge or at the first square in `occupied`, which is included.
fn cast_ray(square: Square, occupied: Bitboard, step_direction: fn(u64) -> u64) -> Bitboard {
    let mut check = Bitboard::from_square(square).0;
    let mut res = 0u64;

    loop {
        // Take one step in `step_direction`.
        check = step_direction(check);
        // If `check` is now 0, we walked off the board.
        if check == 0 {
            break;
        }
        // Add `check` to `res`.
        res |= check;
        // If `check` overlaps `occupied`, we hit a piece.
        if check & occupied.0 != 0 {
            break;
        }
    }

    Bitboard(res)
}

#[cfg(test)]
mod tests {
    use crate::{File, Position, Rank, Square};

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

    #[test]
    fn rook_attacks_empty_board() {
        for square in Square::ALL {
            assert_eq!(rook_attacks(square, Bitboard::EMPTY).len(), 14, "{square}");
        }

        let expected = (Bitboard::FILE_D | Bitboard::RANK_4).without(Square::D4);

        assert_eq!(rook_attacks(Square::D4, Bitboard::EMPTY), expected);
    }

    #[test]
    fn bishop_attacks_empty_board() {
        assert_eq!(bishop_attacks(Square::D4, Bitboard::EMPTY).len(), 13);
        assert_eq!(bishop_attacks(Square::A1, Bitboard::EMPTY).len(), 7);

        let expected = Bitboard::EMPTY
            .with(Square::A1)
            .with(Square::B2)
            .with(Square::C3)
            .with(Square::E5)
            .with(Square::F6)
            .with(Square::G7)
            .with(Square::H8)
            .with(Square::A7)
            .with(Square::B6)
            .with(Square::C5)
            .with(Square::E3)
            .with(Square::F2)
            .with(Square::G1);

        assert_eq!(bishop_attacks(Square::D4, Bitboard::EMPTY), expected);
    }

    #[test]
    fn rook_attacks_stop_at_blockers() {
        let occupied = Bitboard::EMPTY
            .with(Square::D6)
            .with(Square::D3)
            .with(Square::G4)
            .with(Square::B4)
            .with(Square::D8)
            .with(Square::A4);

        let expected = Bitboard::EMPTY
            .with(Square::D5)
            .with(Square::D6)
            .with(Square::D3)
            .with(Square::E4)
            .with(Square::F4)
            .with(Square::G4)
            .with(Square::C4)
            .with(Square::B4);

        assert_eq!(rook_attacks(Square::D4, occupied), expected);
    }

    #[test]
    fn bishop_attacks_stop_at_blockers() {
        let occupied = Bitboard::EMPTY
            .with(Square::F6)
            .with(Square::C5)
            .with(Square::G1)
            .with(Square::B2)
            .with(Square::H8)
            .with(Square::A7)
            .with(Square::A1);

        let expected = Bitboard::EMPTY
            .with(Square::E5)
            .with(Square::F6)
            .with(Square::C5)
            .with(Square::E3)
            .with(Square::F2)
            .with(Square::G1)
            .with(Square::C3)
            .with(Square::B2);

        assert_eq!(bishop_attacks(Square::D4, occupied), expected);
    }

    #[test]
    fn slider_attacks_do_not_wrap() {
        for square in Square::ALL {
            for target in rook_attacks(square, Bitboard::EMPTY) {
                assert!(
                    target.file() == square.file() || target.rank() == square.rank(),
                    "rook on {square} attacks {target}"
                );
            }

            for target in bishop_attacks(square, Bitboard::EMPTY) {
                let file_distance = target.file().to_index().abs_diff(square.file().to_index());
                let rank_distance = target.rank().to_index().abs_diff(square.rank().to_index());
                assert_eq!(
                    file_distance, rank_distance,
                    "bishop on {square} attacks {target}"
                );
            }
        }
    }

    #[test]
    fn surrounded_slider_attacks_only_neighbors() {
        let orthogonal = Bitboard::EMPTY
            .with(Square::D5)
            .with(Square::D3)
            .with(Square::E4)
            .with(Square::C4);
        let diagonal = Bitboard::EMPTY
            .with(Square::C5)
            .with(Square::E5)
            .with(Square::C3)
            .with(Square::E3);
        let occupied = orthogonal | diagonal;

        assert_eq!(rook_attacks(Square::D4, occupied), orthogonal);
        assert_eq!(bishop_attacks(Square::D4, occupied), diagonal);
        assert_eq!(queen_attacks(Square::D4, occupied), occupied);
    }

    #[test]
    fn slider_ignores_own_square_in_occupancy() {
        for square in Square::ALL {
            let with_self = Bitboard::from_square(square);

            assert_eq!(
                rook_attacks(square, with_self),
                rook_attacks(square, Bitboard::EMPTY),
                "rook on {square}"
            );
            assert_eq!(
                bishop_attacks(square, with_self),
                bishop_attacks(square, Bitboard::EMPTY),
                "bishop on {square}"
            );
        }
    }

    #[test]
    fn queen_attacks_combine_rook_and_bishop() {
        let kiwipete: Position = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -"
            .parse()
            .unwrap();

        let occupancies = [
            Bitboard::EMPTY,
            Position::startpos().board().occupied(),
            kiwipete.board().occupied(),
        ];

        for occupied in occupancies {
            for square in Square::ALL {
                assert_eq!(
                    queen_attacks(square, occupied),
                    rook_attacks(square, occupied) | bishop_attacks(square, occupied),
                    "queen on {square}"
                );
            }
        }
    }
}
