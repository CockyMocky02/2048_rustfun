use crate::board::{Board, CellValue};

use rand::{
    RngExt,
    distr::{Distribution, weighted::WeightedIndex},
};

pub type DistributionEntry = (usize, CellValue);
pub type FloatDistributionPrecision = f64;
pub type FloatDistributionEntry = (FloatDistributionPrecision, CellValue);

pub struct BoardRules {
    // Distribution, we can keep this in a vector as we just build them once or change rarely
    dist_values: Vec<DistributionEntry>,
    dist_values_float: Vec<FloatDistributionEntry>,
    dist: Option<WeightedIndex<usize>>,

    // Spawns per round
    spawns_pr: usize,
}

fn get_weighted_idx(idist: &[DistributionEntry]) -> Option<WeightedIndex<usize>> {
    WeightedIndex::new(idist.iter().map(|d| d.0)).ok()
}

fn calculate_float_prob(idist: &Vec<DistributionEntry>) -> Vec<FloatDistributionEntry> {
    let mut out_vec = Vec::<FloatDistributionEntry>::new();

    let sum_weight: usize = idist.iter().map(|d| d.0).sum();

    assert!(idist.iter().all(|v| v.0 > 0 && v.1 > 0));

    for &d in idist {
        out_vec.push((
            d.0 as FloatDistributionPrecision / sum_weight as FloatDistributionPrecision,
            d.1,
        ));
    }

    out_vec
}

impl BoardRules {
    // "Constructor"
    pub fn new(idist: Vec<DistributionEntry>, ispawns_pr: usize) -> Self {
        Self {
            // Borrow before use!
            dist: get_weighted_idx(&idist),
            dist_values_float: calculate_float_prob(&idist),
            dist_values: idist,
            spawns_pr: ispawns_pr,
        }
    }

    pub fn new_empty() -> Self {
        Self {
            dist_values: Vec::<DistributionEntry>::new(),
            dist_values_float: Vec::<FloatDistributionEntry>::new(),
            dist: None,
            spawns_pr: 1,
        }
    }

    pub fn add_dist_entry(&mut self, dist_entry: DistributionEntry) {
        self.dist_values.push(dist_entry);

        self.dist = get_weighted_idx(&self.dist_values);
        self.dist_values_float = calculate_float_prob(&self.dist_values)
    }

    pub fn clear_dist_entries(&mut self) {
        self.dist_values.clear();
        self.dist_values_float.clear();
        self.dist = None;
    }

    pub fn get_spawns_pr(&self) -> usize {
        self.spawns_pr
    }

    pub fn set_spawns_pr(&mut self, count: usize) {
        self.spawns_pr = count;
    }

    pub fn spawn_tile<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &mut Board<ROWS, COLUMNS>,
    ) -> bool {
        let free_tiles = board.free_tiles();

        if free_tiles == 0 {
            return false;
        }
        let mut rng = rand::rng();
        let pos_idx = rng.random_range(0..free_tiles);

        let Some(distribution) = self.dist.as_ref() else {
            return false;
        };

        let sampled_value_idx = distribution.sample(&mut rng);

        let sampled_value = self.dist_values.get(sampled_value_idx).unwrap().1;

        let pos = board.free_positions().nth(pos_idx).unwrap();

        *board.get_position_value_mut(pos) = sampled_value;
        return true;
    }

    pub fn spawn_round<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &mut Board<ROWS, COLUMNS>,
    ) -> bool {
        let mut all_spawned = true;

        for _ in 0..self.spawns_pr {
            all_spawned &= self.spawn_tile(board);
            if (!all_spawned) {
                break;
            }
        }
        all_spawned
    }

    pub fn get_distribution(&self) -> &[FloatDistributionEntry] {
        &self.dist_values_float
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spawn_tile() {
        let mut board = Board::<4, 4>::new();
        let rules = BoardRules::new(vec![(100, 3)], 1);

        rules.spawn_tile(&mut board);

        assert_eq!(
            board
                .get_values()
                .iter()
                .flatten()
                .filter(|&&v| v == 3)
                .count(),
            1
        );
        assert_eq!(board.free_tiles(), 15);
    }

    #[test]
    fn test_spawn_tiles() {
        let mut board = Board::<4, 4>::new();
        let rules = BoardRules::new(vec![(100, 3)], 1);

        for _ in 0..16 {
            rules.spawn_tile(&mut board);
        }

        assert!(!rules.spawn_tile(&mut board));
        assert_eq!(
            board
                .get_values()
                .iter()
                .flatten()
                .filter(|&&v| v == 3)
                .count(),
            16
        );
    }
}
