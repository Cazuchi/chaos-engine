mod generator;

pub use generator::{generate, ColumnConfig, NumericParams, SeriesConfig};

#[cfg(test)]
mod tests {
    use super::*;

    mod positives {
        use super::*;

        #[test]
        fn basic_series() {
            let config1 = ColumnConfig {
            name: "test_col1".to_string(),
            series: SeriesConfig::Numeric(NumericParams { seed: 42, length: 5 }),
            };
            let config2 = ColumnConfig {
            name: "test_col2".to_string(),
            series: SeriesConfig::Numeric(NumericParams { seed: 42, length: 5 }),
            };
            let config3 = ColumnConfig {
            name: "test_col3".to_string(),
            series: SeriesConfig::Numeric(NumericParams { seed: 42, length: 5 }),
            };
            let (name1, data1) = generate(config1);
            let (name2, data2) = generate(config2);
            let (name3, data3) = generate(config3);
            println!("{name1}: {data1:?}");
            println!("{name2}: {data2:?}");
            println!("{name3}: {data3:?}");

            assert_eq!(data1, data2);
            assert_eq!(data2, data3);
        }
    }
}