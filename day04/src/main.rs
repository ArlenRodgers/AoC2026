fn main() {
    println!("Hello, world!");
}

/// Fewest printer instructions needed to reproduce `barcode`, where `?` is a wildcard.
fn min_instructions(barcode: &str) -> usize {
    todo!("solver not written yet: {barcode}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fully_known_barcode() {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn one_known_run_with_wildcards() {
        assert_eq!(min_instructions("?rv"), 2);
    }

    #[test]
    fn mixed_wildcards_and_colors() {
        assert_eq!(min_instructions("o??v???y"), 5);
    }

    #[test]
    fn wildcard_pattern_repeating_pairs() {
        assert_eq!(min_instructions("??bg?v??"), 4);
    }

    #[test]
    fn single_known_color_among_wildcards() {
        assert_eq!(min_instructions("??b?????"), 1);
    }

    #[test]
    fn fully_illegible_barcode() {
        assert_eq!(min_instructions("???"), 1);
    }

    #[test]
    fn example_total_is_16() {
        let barcodes = ["rgbrgbrgbr", "?rv", "o??v???y", "??bg?v??", "??b?????", "???"];
        let total: usize = barcodes.iter().map(|b| min_instructions(b)).sum();
        assert_eq!(total, 16);
    }
}
