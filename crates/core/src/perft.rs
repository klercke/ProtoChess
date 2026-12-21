//! Enumerates and counts every legal move from a given position, up to a given depth.

use std::num::NonZeroU32;

use crate::{Move, Position, movegen};

/// Attempts to apply `mv` to `position`, returning the new position if the application succeeds.
fn checked_move_apply(position: &Position, mv: Move) -> Option<Position> {
    // Try to apply the `Move` to the `Position`.
    // An error panics in debug builds, but this state shouldn't be reachable during a
    // normal game, so if a `Move` can't be applied, return `None`.
    let try_next = position.make_move(mv);
    debug_assert!(try_next.is_ok(), "error on move {mv}: {try_next:?}");
    try_next.ok()
}

/// Counts the leaf nodes of the legal move tree from `position`, `depth` plies deep.
///
/// Every legal move is applied and searched recursively.
/// Only positions reached at exactly `depth` are counted, so a depth of 0 returns 1.
/// The result can be compared against known perft counts to verify move generation.
#[must_use]
pub fn perft(position: &Position, depth: u32) -> u64 {
    // Base case; return at end of depth.
    if depth == 0 {
        return 1;
    }

    // Get all legal moves from the current position.
    let move_list = movegen::legal_moves(position);

    // Apply every legal move from `position`, then run `perft` again from each of those moves.
    move_list
        .iter()
        .filter_map(|&mv| checked_move_apply(position, mv))
        .map(|next| perft(&next, depth - 1))
        .sum()
}

/// Runs `perft` on each legal root move from `position`, returning each move with its count.
///
/// The counts sum to `perft(position, depth)`.
/// Comparing them against a reference engine's divide narrows a wrong total down to one move.
#[must_use]
pub fn divide(position: &Position, depth: NonZeroU32) -> Vec<(Move, u64)> {
    let move_list = movegen::legal_moves(position);

    // Apply every legal move from `position`, then run `perft` for each of those moves.
    move_list
        .iter()
        .filter_map(|&mv| {
            checked_move_apply(position, mv).map(|next| (mv, perft(&next, depth.get() - 1)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    const POSITION_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
    const POSITION_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
    const POSITION_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
    const POSITION_6: &str =
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

    /// Asserts that `fen` has the given perft count at each depth, starting from depth 1.
    fn assert_perft(fen: &str, expected: &[u64]) {
        let position: Position = fen.parse().unwrap();

        for (depth, &count) in (1..).zip(expected) {
            assert_eq!(perft(&position, depth), count, "{fen} at depth {depth}");
        }
    }

    /// Returns the divide counts for `fen` as sorted UCI strings and counts.
    fn divide_of(fen: &str, depth: u32) -> Vec<(String, u64)> {
        let position: Position = fen.parse().unwrap();
        let depth = NonZeroU32::new(depth).unwrap();
        let mut results: Vec<(String, u64)> = divide(&position, depth)
            .into_iter()
            .map(|(mv, count)| (mv.to_string(), count))
            .collect();
        results.sort();
        results
    }

    #[test]
    fn depth_zero_is_one() {
        assert_eq!(perft(&Position::startpos(), 0), 1);
    }

    #[test]
    fn startpos() {
        assert_perft(crate::STARTPOS, &[20, 400, 8_902, 197_281]);
    }

    #[test]
    fn kiwipete() {
        assert_perft(KIWIPETE, &[48, 2_039, 97_862]);
    }

    #[test]
    fn position_3() {
        assert_perft(POSITION_3, &[14, 191, 2_812, 43_238]);
    }

    #[test]
    fn position_4() {
        assert_perft(POSITION_4, &[6, 264, 9_467]);
    }

    #[test]
    fn position_5() {
        assert_perft(POSITION_5, &[44, 1_486, 62_379]);
    }

    #[test]
    fn position_6() {
        assert_perft(POSITION_6, &[46, 2_079, 89_890]);
    }

    #[test]
    fn checkmate_has_no_nodes() {
        let position: Position = "R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1".parse().unwrap();

        assert_eq!(perft(&position, 1), 0);
        assert_eq!(perft(&position, 3), 0);
    }

    #[test]
    fn divide_sums_to_perft() {
        let position: Position = KIWIPETE.parse().unwrap();
        let total: u64 = divide_of(KIWIPETE, 3).iter().map(|(_, count)| count).sum();

        assert_eq!(total, perft(&position, 3));
    }

    #[test]
    fn divide_startpos_depth_2() {
        let results = divide_of(crate::STARTPOS, 2);

        assert_eq!(results.len(), 20);
        assert!(results.iter().all(|(_, count)| *count == 20));
    }

    #[test]
    fn divide_depth_1_counts_each_move_once() {
        let results = divide_of(KIWIPETE, 1);

        assert_eq!(results.len(), 48);
        assert!(results.iter().all(|(_, count)| *count == 1));
    }

    #[test]
    #[ignore = "slow; run with --run-ignored"]
    fn startpos_deep() {
        assert_perft(crate::STARTPOS, &[20, 400, 8_902, 197_281, 4_865_609]);
    }

    #[test]
    #[ignore = "slow; run with --run-ignored"]
    fn kiwipete_deep() {
        assert_perft(KIWIPETE, &[48, 2_039, 97_862, 4_085_603]);
    }

    #[test]
    #[ignore = "slow; run with --run-ignored"]
    fn position_3_deep() {
        assert_perft(POSITION_3, &[14, 191, 2_812, 43_238, 674_624]);
    }

    #[test]
    #[ignore = "slow; run with --run-ignored"]
    fn position_4_deep() {
        assert_perft(POSITION_4, &[6, 264, 9_467, 422_333]);
    }

    #[test]
    #[ignore = "slow; run with --run-ignored"]
    fn position_5_deep() {
        assert_perft(POSITION_5, &[44, 1_486, 62_379, 2_103_487]);
    }

    #[test]
    #[ignore = "slow; run with --run-ignored"]
    fn position_6_deep() {
        assert_perft(POSITION_6, &[46, 2_079, 89_890, 3_894_594]);
    }
}
