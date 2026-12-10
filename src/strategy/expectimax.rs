use std::collections::HashMap;

use super::Strategy;
use crate::board::{Board, Direction, Position};
use crate::boardrules::{self, BoardRules};
use crate::strategy::heuristic::{HeuristicScore, QuadraticScore};

use super::heuristic::Heuristic;

#[derive(Debug, Clone, Copy, PartialEq)]
struct ExpectimaxScore {
    survival_probability: f64,
    heuristic_score: f64,
}

type TranspositionTable<const R: usize, const C: usize> =
    HashMap<(Board<R, C>, usize, u64), ExpectimaxScore>;

impl ExpectimaxScore {
    const EPSILON: f64 = 1e-10;

    const ZERO: Self = Self {
        survival_probability: 0.0,
        heuristic_score: 0.0,
    };

    const WORST: Self = Self {
        survival_probability: f64::NEG_INFINITY,
        heuristic_score: f64::NEG_INFINITY,
    };

    fn is_better_than(&self, other: &Self) -> bool {
        /*if (self.survival_probability - other.survival_probability).abs() <= Self::EPSILON {
            self.heuristic_score > other.heuristic_score
        } else {
            self.survival_probability > other.survival_probability
        }*/
        self.heuristic_score > other.heuristic_score
    }
}

pub struct Expectimax<H: Heuristic> {
    depth: usize,
    heuristic: H,
    prob_cutoff: f64,
    ignore_spawns: bool,
}

impl<H: Heuristic> Expectimax<H> {
    const CACHE_MAX_ENTRIES: usize = 10_000_000;
    const CACHE_MIN_DEPTH: usize = 1;

    pub fn new(depth: usize, heuristic: H, prob_cutoff: f64, ignore_spawns: bool) -> Self {
        assert!(depth > 0);
        Self {
            depth,
            heuristic,
            prob_cutoff,
            ignore_spawns,
        }
    }

    fn adaptive_depth<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
    ) -> usize {
        let mut seen = [false; 256];
        let mut distinct: usize = 0;

        for &v in board.get_values().iter().flatten() {
            if v != 0 && !seen[v as usize] {
                seen[v as usize] = true;
                distinct += 1;
            }
        }

        distinct.saturating_sub(2).max(3).min(self.depth)
    }

    fn chance_node_recursive<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: Board<ROWS, COLUMNS>,
        rules: &BoardRules,
        depth: usize,
        remaining_spawns: usize,
        path_prob: f64,
        min_pos: Position,
        cache: &mut TranspositionTable<ROWS, COLUMNS>,
    ) -> ExpectimaxScore {
        let free_pos_count = board.free_tiles();

        if self.ignore_spawns
            || free_pos_count == 0
            || remaining_spawns == 0
            || rules.get_distribution().is_empty()
        {
            return self.max_node(board, rules, depth, path_prob, cache);
        }

        let free_pos_count_f = free_pos_count as f64;

        let mut chance_value = ExpectimaxScore::ZERO;

        let mut positions_left = free_pos_count;

        for pos in board.free_positions() {
            if positions_left < remaining_spawns {
                break;
            }

            positions_left -= 1;

            if pos < min_pos {
                continue;
            }
            for &(probability, value) in rules.get_distribution() {
                let mut next_board = board;

                *next_board.get_position_value_mut(pos) = value;

                let weight = probability * remaining_spawns as f64 / free_pos_count_f;

                let score = self.chance_node_recursive(
                    next_board,
                    rules,
                    depth,
                    remaining_spawns - 1,
                    path_prob * weight,
                    (pos.0, pos.1 + 1),
                    cache,
                );

                chance_value.survival_probability += weight * score.survival_probability;

                chance_value.heuristic_score += weight * score.heuristic_score;
            }
        }

        chance_value
    }

    fn chance_node<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: Board<ROWS, COLUMNS>,
        rules: &BoardRules,
        depth: usize,
        remaining_spawns: usize,
        path_prob: f64,
        cache: &mut TranspositionTable<ROWS, COLUMNS>,
    ) -> ExpectimaxScore {
        // Don't cache cheap leaf evaluations.
        if depth == 0 || path_prob < self.prob_cutoff {
            return ExpectimaxScore {
                survival_probability: 1.0,
                heuristic_score: self.heuristic.board_score(&board),
            };
        }

        let remaining_spawns = remaining_spawns.min(board.free_tiles());

        let prob_key = (path_prob * 1e8).round() as u64;

        let key = if depth >= Self::CACHE_MIN_DEPTH {
            let cache_board = board.canonicalized();

            Some((cache_board, depth, prob_key))
        } else {
            None
        };

        // Check whether we already evaluated this state.
        if let Some(key) = &key {
            if let Some(&score) = cache.get(key) {
                return score;
            }
        }

        // Cache miss: calculate the score normally.
        let score = self.chance_node_recursive(
            board,
            rules,
            depth,
            remaining_spawns,
            path_prob,
            (0, 0),
            cache,
        );

        // Store the calculated result.
        if let Some(key) = key {
            if cache.len() < Self::CACHE_MAX_ENTRIES {
                cache.insert(key, score);
            }
        }

        score
    }

    fn max_node<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: Board<ROWS, COLUMNS>,
        rules: &BoardRules,
        depth: usize,
        path_prob: f64,
        cache: &mut TranspositionTable<ROWS, COLUMNS>,
    ) -> ExpectimaxScore {
        let mut best_value = ExpectimaxScore::WORST;

        let directions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        for direction in directions {
            let mut next_board = board;

            if !next_board.move_board(direction).0 {
                continue;
            }

            // At least one legal move exists.
            // We have survived until the search horizon.
            if depth == 0 || path_prob < self.prob_cutoff {
                return ExpectimaxScore {
                    survival_probability: 1.0,
                    heuristic_score: self.heuristic.board_score(&board),
                };
            }

            let max_value = self.chance_node(
                next_board,
                rules,
                depth - 1,
                rules.get_spawns_pr(),
                path_prob,
                cache,
            );

            if max_value.is_better_than(&best_value) {
                best_value = max_value;
            }
        }

        if best_value == ExpectimaxScore::WORST {
            // No legal move exists: game over.
            ExpectimaxScore::ZERO
        } else {
            best_value
        }
    }
}

impl<H: Heuristic> Strategy for Expectimax<H> {
    fn best_move<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
        rules: &BoardRules,
    ) -> Option<Direction> {
        let mut cache = TranspositionTable::<ROWS, COLUMNS>::new();

        let depth = self.adaptive_depth(board);

        let directions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        let mut best_direction = None;
        let mut best_score = ExpectimaxScore::WORST;

        for direction in directions {
            let mut next_board = *board;

            if !next_board.move_board(direction).0 {
                continue;
            }

            let score = self.chance_node(
                next_board,
                rules,
                depth - 1,
                rules.get_spawns_pr(),
                1.0,
                &mut cache,
            );

            if score.is_better_than(&best_score) {
                best_score = score;
                best_direction = Some(direction);
            }
        }

        best_direction
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_move() {
        let mut original = Board::<3, 3>::new();
        *original.get_values_mut() = [[1, 2, 1], [2, 1, 2], [1, 2, 1]];
        let rules = BoardRules::new(vec![(90, 1), (10, 2)], 1);
        let strategy = Expectimax::new(3, QuadraticScore, 0.0, false);

        let res = strategy.best_move(&original, &rules);

        assert_eq!(res, None);
    }

    #[test]
    fn test_a_move() {
        let mut original = Board::<3, 3>::new();
        *original.get_values_mut() = [[1, 2, 0], [2, 1, 0], [1, 2, 0]];
        let rules = BoardRules::new(vec![(90, 1), (10, 2)], 1);
        let strategy = Expectimax::new(3, QuadraticScore, 0.0, false);

        // only move is right
        let res = strategy.best_move(&original, &rules);

        assert_eq!(res, Some(Direction::Right));
    }

    #[test]
    fn test_a_strat() {
        let mut original = Board::<2, 2>::new();
        *original.get_values_mut() = [[1, 2], [0, 0]];
        let rules = BoardRules::new(vec![(90, 1), (10, 2)], 1);
        let strategy = Expectimax::new(3, QuadraticScore, 0.0, false);
        // only move is right
        let mut cache = TranspositionTable::new();

        let res = strategy.chance_node(original, &rules, 0, rules.get_spawns_pr(), 1.0, &mut cache);
        assert!((res.heuristic_score - 20.0).abs() < 1e-10);
        assert!((res.survival_probability - 1.0).abs() < 1e-10);
    }
}
