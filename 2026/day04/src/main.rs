use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

fn min_instructions(barcode: &str) -> usize {
    'outer: for length in 1..=barcode.len() {
        let mut pat = vec!['?'; length];
        for (i, c) in barcode.chars().enumerate() {
            let pos = i % length;
            if c == '?' {
                continue;
            } else if pat[pos] == '?' {
                pat[pos] = c;
            } else if pat[pos] != c {
                continue 'outer;
            }
        }
        return length;
    }
    unreachable!("No valid pattern found")
}

fn main() {
    let input = read_input();
    let mut total = 0;
    let barcodes: Vec<&str> = input.lines().collect();
    for barcode in barcodes {
        let single_total = min_instructions(barcode);
        total += single_total;
    }
    println!("Part 1: {total}");
    let combined: String = input.lines().collect();
    let part2 = min_instructions(&combined);
    println!("Part 2: {part2}");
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
        let barcodes = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ];
        let total: usize = barcodes.iter().map(|b| min_instructions(b)).sum();
        assert_eq!(total, 16);
    }
}
