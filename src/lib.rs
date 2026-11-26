mod generator;

pub use generator::random_series;

#[cfg(test)]
mod tests {
    use super::*;

    mod positives {
        use super::*;

        #[test]
        fn basic_series() {
            let series1 = random_series(42, 5);
            let series2 = random_series(42, 5);
            let series3 = random_series(42, 5);
            println!("series1: {series1:?}");
            println!("series2: {series2:?}");
            println!("series3: {series3:?}");
            
            assert_eq!(series1, series2);
            assert_eq!(series2, series3);
        }
    }
}