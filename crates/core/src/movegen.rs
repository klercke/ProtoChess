//! Generates pseudo-legal moves for all (friendly) pieces in a position.

use crate::{
    Bitboard, Board, CastlingRights, Color, Move, MoveKind, PieceKind, Position, Square, attacks,
};

/// All of the information needed to construct a castling `Move`.
struct Castle {
    right: CastlingRights,
    color: Color,
    king_from: Square,
    king_to: Square,
    rook_from: Square,
    between: Bitboard,
}

/// Each potential `Castle` for a game.
const CASTLES: [Castle; 4] = [
    Castle {
        right: CastlingRights::WHITE_KINGSIDE,
        color: Color::White,
        king_from: Square::E1,
        king_to: Square::G1,
        rook_from: Square::H1,
        between: Bitboard::EMPTY.with(Square::F1).with(Square::G1),
    },
    Castle {
        right: CastlingRights::WHITE_QUEENSIDE,
        color: Color::White,
        king_from: Square::E1,
        king_to: Square::C1,
        rook_from: Square::A1,
        between: Bitboard::EMPTY
            .with(Square::B1)
            .with(Square::C1)
            .with(Square::D1),
    },
    Castle {
        right: CastlingRights::BLACK_KINGSIDE,
        color: Color::Black,
        king_from: Square::E8,
        king_to: Square::G8,
        rook_from: Square::H8,
        between: Bitboard::EMPTY.with(Square::F8).with(Square::G8),
    },
    Castle {
        right: CastlingRights::BLACK_QUEENSIDE,
        color: Color::Black,
        king_from: Square::E8,
        king_to: Square::C8,
        rook_from: Square::A8,
        between: Bitboard::EMPTY
            .with(Square::B8)
            .with(Square::C8)
            .with(Square::D8),
    },
];

/// Adds a move from `from` to each square in `targets` onto `moves` (for non-pawns).
fn add_targets(moves: &mut Vec<Move>, from: Square, targets: Bitboard, enemy: Bitboard) {
    for to in targets {
        let kind = if enemy.contains(to) {
            MoveKind::Capture
        } else {
            MoveKind::Quiet
        };

        moves.push(Move {
            from,
            to,
            kind,
            // Pawns get their own function, no other piece kind can be promoted.
            promotion: None,
        });
    }
}

/// Adds a pawn move from `from` to `to` onto `moves`, or one move per promotion piece if `to` is on a back rank.
fn add_pawn_move(moves: &mut Vec<Move>, from: Square, to: Square, kind: MoveKind) {
    if (Bitboard::RANK_1 | Bitboard::RANK_8).contains(to) {
        for promotion in [
            Some(PieceKind::Queen),
            Some(PieceKind::Rook),
            Some(PieceKind::Bishop),
            Some(PieceKind::Knight),
        ] {
            moves.push(Move {
                from,
                to,
                kind,
                promotion,
            });
        }
    } else {
        moves.push(Move {
            from,
            to,
            kind,
            promotion: None,
        });
    }
}

/// Given `square`, determines the next square forward for a `color` pawn.
fn forward(square: Square, color: Color) -> Option<Square> {
    match color {
        Color::White => square.to_index().checked_add(8),
        Color::Black => square.to_index().checked_sub(8),
    }
    .and_then(Square::from_index)
}

/// Adds every pseudo-legal pawn move for a `position` onto `moves`.
fn generate_pawn_moves(moves: &mut Vec<Move>, position: &Position) {
    let board = position.board();
    let us = position.side_to_move();
    let them = us.opposite();
    let enemy = board.by_color(them);
    let occupied = board.occupied();

    for from in board.by_piece(us, PieceKind::Pawn) {
        // Figure out the next square forward.
        let Some(forward_one) = forward(from, us) else {
            // A pawn on the last rank can't occur in a normal game, only from illegal FEN.
            continue;
        };

        // If `forward_one` is unoccupied, the pawn can make a normal push forward.
        if !occupied.contains(forward_one) {
            add_pawn_move(moves, from, forward_one, MoveKind::Quiet);

            // Get the side's starting rank to determine double push eligibility.
            let starting_rank = match us {
                Color::White => Bitboard::RANK_2,
                Color::Black => Bitboard::RANK_7,
            };

            // Add the double push if it's valid.
            if starting_rank.contains(from)
                && let Some(forward_two) = forward(forward_one, us)
                && !occupied.contains(forward_two)
            {
                add_pawn_move(moves, from, forward_two, MoveKind::DoublePush);
            }
        }

        // Add any valid capture moves.
        for to in attacks::pawn_attacks(us, from) & enemy {
            add_pawn_move(moves, from, to, MoveKind::Capture);
        }

        // Add any valid en passant moves.
        if let Some(target) = position.en_passant_target()
            && attacks::pawn_attacks(us, from).contains(target)
        {
            add_pawn_move(moves, from, target, MoveKind::EnPassant);
        }
    }
}

/// Adds all valid castle moves for `position` onto `moves`.
fn generate_castles(moves: &mut Vec<Move>, position: &Position) {
    let board = position.board();
    let us = position.side_to_move();

    for castle in CASTLES {
        // Skip the move if it's the other side's castle.
        if castle.color != us {
            continue;
        }

        // Skip the move if we no longer have the right.
        if !position.castling_rights().contains(castle.right) {
            continue;
        }

        // Skip the move if there are pieces between the king and rook.
        if !(board.occupied() & castle.between).is_empty() {
            continue;
        }

        // Skip the move if the king or rook aren't in their starting positions (this can't occur in
        // a normal game, but can from illegal FEN).
        if !board
            .by_piece(us, PieceKind::King)
            .contains(castle.king_from)
            || !board
                .by_piece(us, PieceKind::Rook)
                .contains(castle.rook_from)
        {
            continue;
        }

        // Otherwise, add the castle.
        moves.push(Move {
            from: castle.king_from,
            to: castle.king_to,
            kind: MoveKind::Castle,
            promotion: None,
        });
    }
}

/// Generates a `Vec` containing all pseudo-legal moves for a given `Position`.
#[must_use]
pub fn pseudo_legal_moves(position: &Position) -> Vec<Move> {
    let mut moves = Vec::new();
    let board = position.board();

    // Set up colors
    let us = position.side_to_move();
    let them = us.opposite();

    // Set up bitboards/masks
    let own = board.by_color(us);
    let enemy = board.by_color(them);
    let occupied = board.occupied();

    // Build moves for each knight...
    for sq in board.by_piece(us, PieceKind::Knight) {
        add_targets(&mut moves, sq, attacks::knight_attacks(sq) & !own, enemy);
    }
    // ...and king...
    for sq in board.by_piece(us, PieceKind::King) {
        add_targets(&mut moves, sq, attacks::king_attacks(sq) & !own, enemy);
    }
    // ...and bishop...
    for sq in board.by_piece(us, PieceKind::Bishop) {
        add_targets(
            &mut moves,
            sq,
            attacks::bishop_attacks(sq, occupied) & !own,
            enemy,
        );
    }
    // ...and rook...
    for sq in board.by_piece(us, PieceKind::Rook) {
        add_targets(
            &mut moves,
            sq,
            attacks::rook_attacks(sq, occupied) & !own,
            enemy,
        );
    }
    // ...and queen.
    for sq in board.by_piece(us, PieceKind::Queen) {
        add_targets(
            &mut moves,
            sq,
            attacks::queen_attacks(sq, occupied) & !own,
            enemy,
        );
    }

    // Pawn move logic is much more complicated, so they get their own function.
    generate_pawn_moves(&mut moves, position);

    // Finally, add any valid castles.
    generate_castles(&mut moves, position);

    moves
}

/// Checks if a square is being attacked on `Board` by checking to see, for each piece kind, if a
/// piece of that kind was on `square`, would it be attacking a piece of that kind owned by `by`?
#[must_use]
pub fn is_attacked(board: &Board, square: Square, by: Color) -> bool {
    let occupied = board.occupied();

    // This very ugly block is basically checking "if we had a [piece kind] on `square`, would it be
    // attacking a piece of the same kind owned by `by`?" and returning early if any of those are a
    // yes.
    // This works because attacks are symmetric (other than pawns, which is why we use our pawn
    // attack table, not `by`'s).
    !(attacks::pawn_attacks(by.opposite(), square) & board.by_piece(by, PieceKind::Pawn)).is_empty()
        || !(attacks::knight_attacks(square) & board.by_piece(by, PieceKind::Knight)).is_empty()
        || !(attacks::king_attacks(square) & board.by_piece(by, PieceKind::King)).is_empty()
        || !(attacks::bishop_attacks(square, occupied)
            & (board.by_piece(by, PieceKind::Bishop) | board.by_piece(by, PieceKind::Queen)))
        .is_empty()
        || !(attacks::rook_attacks(square, occupied)
            & (board.by_piece(by, PieceKind::Rook) | board.by_piece(by, PieceKind::Queen)))
        .is_empty()
}

/// Checks if `mv` is legal from `position`.
fn is_legal(position: &Position, mv: Move) -> bool {
    let board = position.board();
    let mover = position.side_to_move();
    let them = mover.opposite();

    // Check castling before applying the `Move`.
    if mv.kind == MoveKind::Castle {
        // First, check if king is currently in check.
        if is_attacked(board, mv.from, them) {
            return false;
        }

        // Second, check if the king moves through check.
        let Some(midpoint) = Square::from_index(u8::midpoint(mv.to.to_index(), mv.from.to_index()))
        else {
            // All valid castle positions will produce a valid midpoint square.
            return false;
        };
        if is_attacked(board, midpoint, them) {
            return false;
        }

        // The third check (is the king moving into check) is covered below.
    }

    // Try to apply the `Move` to the `Position`.
    // An error panics in debug builds, but this state shouldn't be reachable during a
    // normal game, so if a `Move` can't be applied, just return false (not legal).
    let try_next = position.make_move(mv);
    debug_assert!(try_next.is_ok(), "error on move {mv}: {try_next:?}");
    let Ok(next) = try_next else { return false };

    // Get the king's square.
    // There should only be one per color per board, so the `iter.next()` will return the
    // king's square.
    let Some(king_square) = next
        .board()
        .by_piece(mover, PieceKind::King)
        .into_iter()
        .next()
    else {
        // If there is no king, the king isn't technically in check.
        return true;
    };

    // Finally, return false if the king is in check.
    !is_attacked(next.board(), king_square, them)
}

/// Generates a `Vec` containing all legal moves for a given `Position`.
/// This first runs `pseudo_legal_moves()`, then runs each move through a legality filter.
#[must_use]
pub fn legal_moves(position: &Position) -> Vec<Move> {
    let mut candidates = pseudo_legal_moves(position);

    // Remove any moves that are illegal.
    candidates.retain(|&mv| is_legal(position, mv));

    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_MOVES: [&str; 0] = [];

    /// Returns the UCI strings of every pseudo-legal move from `from` in `fen`, sorted.
    fn moves_from(fen: &str, from: Square) -> Vec<String> {
        let position: Position = fen.parse().unwrap();
        let mut moves: Vec<String> = pseudo_legal_moves(&position)
            .into_iter()
            .filter(|mv| mv.from == from)
            .map(|mv| mv.to_string())
            .collect();
        moves.sort();
        moves
    }

    /// Returns the UCI strings of every castling move in `fen`, sorted.
    fn castles(fen: &str) -> Vec<String> {
        let position: Position = fen.parse().unwrap();
        let mut moves: Vec<String> = pseudo_legal_moves(&position)
            .into_iter()
            .filter(|mv| mv.kind == MoveKind::Castle)
            .map(|mv| mv.to_string())
            .collect();
        moves.sort();
        moves
    }

    /// Returns the kind of the move `uci` in `fen`, or `None` if it isn't generated.
    fn kind_of(fen: &str, uci: &str) -> Option<MoveKind> {
        let position: Position = fen.parse().unwrap();
        pseudo_legal_moves(&position)
            .into_iter()
            .find(|mv| mv.to_string() == uci)
            .map(|mv| mv.kind)
    }

    #[test]
    fn startpos_has_20_moves() {
        assert_eq!(pseudo_legal_moves(&Position::startpos()).len(), 20);
    }

    #[test]
    fn knight_moves() {
        let fen = "8/8/8/8/3N4/8/8/k6K w - - 0 1";
        let expected = [
            "d4b3", "d4b5", "d4c2", "d4c6", "d4e2", "d4e6", "d4f3", "d4f5",
        ];

        assert_eq!(moves_from(fen, Square::D4), expected);
    }

    #[test]
    fn knight_captures_enemy_and_skips_own() {
        let fen = "k7/8/4p3/8/3N4/5P2/8/7K w - - 0 1";
        let expected = ["d4b3", "d4b5", "d4c2", "d4c6", "d4e2", "d4e6", "d4f5"];

        assert_eq!(moves_from(fen, Square::D4), expected);
        assert_eq!(kind_of(fen, "d4e6"), Some(MoveKind::Capture));
        assert_eq!(kind_of(fen, "d4f5"), Some(MoveKind::Quiet));
    }

    #[test]
    fn rook_stops_at_blockers() {
        let fen = "k7/8/8/8/P7/8/8/Rn5K w - - 0 1";
        let expected = ["a1a2", "a1a3", "a1b1"];

        assert_eq!(moves_from(fen, Square::A1), expected);
        assert_eq!(kind_of(fen, "a1b1"), Some(MoveKind::Capture));
    }

    #[test]
    fn only_side_to_move_generates() {
        let fen = "k7/8/8/8/3n4/8/8/7K w - - 0 1";

        assert_eq!(moves_from(fen, Square::D4), NO_MOVES);
    }

    #[test]
    fn pawn_single_and_double_push() {
        let fen = crate::STARTPOS;
        let expected = ["e2e3", "e2e4"];

        assert_eq!(moves_from(fen, Square::E2), expected);
        assert_eq!(kind_of(fen, "e2e3"), Some(MoveKind::Quiet));
        assert_eq!(kind_of(fen, "e2e4"), Some(MoveKind::DoublePush));
    }

    #[test]
    fn pawn_push_blocked() {
        let blocked = "k7/8/8/8/8/4p3/4P3/7K w - - 0 1";
        let double_blocked = "k7/8/8/8/4p3/8/4P3/7K w - - 0 1";

        assert_eq!(moves_from(blocked, Square::E2), NO_MOVES);
        assert_eq!(moves_from(double_blocked, Square::E2), ["e2e3"]);
    }

    #[test]
    fn pawn_captures() {
        let fen = "k7/8/8/3p1p2/4P3/8/8/7K w - - 0 1";
        let expected = ["e4d5", "e4e5", "e4f5"];

        assert_eq!(moves_from(fen, Square::E4), expected);
        assert_eq!(kind_of(fen, "e4d5"), Some(MoveKind::Capture));
    }

    #[test]
    fn black_pawns_move_down() {
        let fen = "k7/3p4/8/8/8/8/8/7K b - - 0 1";
        let expected = ["d7d5", "d7d6"];

        assert_eq!(moves_from(fen, Square::D7), expected);
    }

    #[test]
    fn promotions() {
        let push = "k7/4P3/8/8/8/8/8/7K w - - 0 1";
        let push_expected = ["e7e8b", "e7e8n", "e7e8q", "e7e8r"];

        let push_and_capture = "k2r4/4P3/8/8/8/8/8/7K w - - 0 1";
        let push_and_capture_expected = [
            "e7d8b", "e7d8n", "e7d8q", "e7d8r", "e7e8b", "e7e8n", "e7e8q", "e7e8r",
        ];

        let black_push = "k7/8/8/8/8/8/4p3/7K b - - 0 1";
        let black_push_expected = ["e2e1b", "e2e1n", "e2e1q", "e2e1r"];

        assert_eq!(moves_from(push, Square::E7), push_expected);
        assert_eq!(
            moves_from(push_and_capture, Square::E7),
            push_and_capture_expected
        );
        assert_eq!(moves_from(black_push, Square::E2), black_push_expected);
    }

    #[test]
    fn en_passant() {
        let fen = "k7/8/8/3pP3/8/8/8/7K w - d6 0 1";
        let expected = ["e5d6", "e5e6"];

        assert_eq!(moves_from(fen, Square::E5), expected);
        assert_eq!(kind_of(fen, "e5d6"), Some(MoveKind::EnPassant));
    }

    #[test]
    fn castling_both_sides() {
        let white = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
        let black = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1";

        assert_eq!(castles(white), ["e1c1", "e1g1"]);
        assert_eq!(castles(black), ["e8c8", "e8g8"]);
    }

    #[test]
    fn castling_blocked_or_unavailable() {
        let blocked = "r3k2r/8/8/8/8/8/8/RN2K1NR w KQkq - 0 1";
        let no_rights = "r3k2r/8/8/8/8/8/8/R3K2R w kq - 0 1";
        let no_king = "4k3/8/8/8/8/8/8/R6K w Q - 0 1";
        let kingside_only = "r3k2r/8/8/8/8/8/8/R3K2R w K - 0 1";

        assert_eq!(castles(blocked), NO_MOVES);
        assert_eq!(castles(no_rights), NO_MOVES);
        assert_eq!(castles(no_king), NO_MOVES);
        assert_eq!(castles(kingside_only), ["e1g1"]);
    }

    #[test]
    fn kiwipete_move_count() {
        let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
        let position: Position = fen.parse().unwrap();

        assert_eq!(pseudo_legal_moves(&position).len(), 48);
    }

    /// Returns the UCI strings of every legal move in `fen`, sorted.
    fn legal(fen: &str) -> Vec<String> {
        let position: Position = fen.parse().unwrap();
        let mut moves: Vec<String> = legal_moves(&position)
            .into_iter()
            .map(|mv| mv.to_string())
            .collect();
        moves.sort();
        moves
    }

    /// Returns the UCI strings of every legal move from `from` in `fen`, sorted.
    fn legal_from(fen: &str, from: Square) -> Vec<String> {
        let prefix = from.to_string();
        legal(fen)
            .into_iter()
            .filter(|uci| uci.starts_with(&prefix))
            .collect()
    }

    /// Returns the UCI strings of every legal castling move in `fen`, sorted.
    fn legal_castles(fen: &str) -> Vec<String> {
        let position: Position = fen.parse().unwrap();
        let mut moves: Vec<String> = legal_moves(&position)
            .into_iter()
            .filter(|mv| mv.kind == MoveKind::Castle)
            .map(|mv| mv.to_string())
            .collect();
        moves.sort();
        moves
    }

    /// Returns whether `square` is attacked by `by` in `fen`.
    fn attacked(fen: &str, square: Square, by: Color) -> bool {
        let position: Position = fen.parse().unwrap();
        is_attacked(position.board(), square, by)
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

    #[test]
    fn startpos_has_20_legal_moves() {
        assert_eq!(legal_moves(&Position::startpos()).len(), 20);
    }

    #[test]
    fn known_positions_have_correct_move_counts() {
        let cases = [
            (
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
                48,
            ),
            ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 14),
            (
                "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
                6,
            ),
            (
                "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
                44,
            ),
            (
                "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
                46,
            ),
        ];

        for (fen, expected) in cases {
            let position: Position = fen.parse().unwrap();
            assert_eq!(legal_moves(&position).len(), expected, "{fen}");
        }
    }

    #[test]
    fn pinned_piece_cannot_leave_pin() {
        let fen = "4r2k/8/8/8/8/8/4N3/4K3 w - - 0 1";

        assert_eq!(legal_from(fen, Square::E2), NO_MOVES);
    }

    #[test]
    fn pinned_slider_moves_along_pin() {
        let fen = "4r2k/8/8/8/8/8/4R3/4K3 w - - 0 1";
        let expected = ["e2e3", "e2e4", "e2e5", "e2e6", "e2e7", "e2e8"];

        assert_eq!(legal_from(fen, Square::E2), expected);
    }

    #[test]
    fn check_must_be_answered() {
        let fen = "4r2k/8/8/8/8/8/3B4/4K3 w - - 0 1";
        let expected = ["d2e3", "e1d1", "e1f1", "e1f2"];

        assert_eq!(legal(fen), expected);
    }

    #[test]
    fn king_cannot_retreat_along_checking_ray() {
        let fen = "4r2k/8/8/8/4K3/8/8/8 w - - 0 1";
        let expected = ["e4d3", "e4d4", "e4d5", "e4f3", "e4f4", "e4f5"];

        assert_eq!(legal(fen), expected);
    }

    #[test]
    fn kings_cannot_touch() {
        let fen = "8/8/8/4k3/8/4K3/8/8 w - - 0 1";
        let expected = ["e3d2", "e3d3", "e3e2", "e3f2", "e3f3"];

        assert_eq!(legal(fen), expected);
    }

    #[test]
    fn castling_when_unattacked() {
        let fen = "7k/8/8/8/8/8/8/R3K2R w KQ - 0 1";

        assert_eq!(legal_castles(fen), ["e1c1", "e1g1"]);
    }

    #[test]
    fn cannot_castle_out_of_check() {
        let fen = "4r2k/8/8/8/8/8/8/R3K2R w KQ - 0 1";

        assert_eq!(legal_castles(fen), NO_MOVES);
    }

    #[test]
    fn cannot_castle_through_check() {
        let fen = "5r1k/8/8/8/8/8/8/R3K2R w KQ - 0 1";

        assert_eq!(legal_castles(fen), ["e1c1"]);
    }

    #[test]
    fn cannot_castle_into_check() {
        let fen = "2r4k/8/8/8/8/8/8/R3K2R w KQ - 0 1";

        assert_eq!(legal_castles(fen), ["e1g1"]);
    }

    #[test]
    fn queenside_castle_allows_attacked_b_file() {
        let fen = "1r5k/8/8/8/8/8/8/R3K2R w KQ - 0 1";

        assert_eq!(legal_castles(fen), ["e1c1", "e1g1"]);
    }

    #[test]
    fn black_cannot_castle_through_check() {
        let fen = "r3k2r/8/8/8/8/8/8/3RK3 b kq - 0 1";

        assert_eq!(legal_castles(fen), ["e8g8"]);
    }

    #[test]
    fn en_passant_cannot_expose_king() {
        let fen = "8/8/8/KPp4r/8/8/8/7k w - c6 0 1";

        assert_eq!(legal_from(fen, Square::B5), ["b5b6"]);
    }

    #[test]
    fn checkmate_has_no_moves() {
        let fen = "R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1";

        assert_eq!(legal(fen), NO_MOVES);
    }

    #[test]
    fn stalemate_has_no_moves() {
        let fen = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";

        assert_eq!(legal(fen), NO_MOVES);
    }
}
