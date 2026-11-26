use rand::{RngExt, SeedableRng};
use rand::rngs::ChaCha8Rng;

pub fn random_series(seed: u64, length: usize) -> Vec<i32> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    (0..length).map(|_| rng.random()).collect()
}