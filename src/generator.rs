use rand::{RngExt, SeedableRng};
use rand::rngs::ChaCha8Rng;

pub struct NumericParams {
    pub seed: u64,
    pub length: usize,
}

pub enum SeriesConfig {
    Numeric(NumericParams),
}

pub struct ColumnConfig {
    pub name: String,
    pub series: SeriesConfig,
}

fn generate_numeric_dataseries(params: NumericParams) -> Vec<i32> {
    let mut rng = ChaCha8Rng::seed_from_u64(params.seed);
    (0..params.length).map(|_| rng.random()).collect()
}

pub fn generate(config: ColumnConfig) -> (String, Vec<i32>) {
    let data = match config.series {
        SeriesConfig::Numeric(params) => generate_numeric_dataseries(params),
    };
    (config.name, data)
}