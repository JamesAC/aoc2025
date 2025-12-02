use fancy_regex::Regex;
use tracing::{debug, info};

const DATA: &str = include_str!("data/day2.txt");

fn part1(data: &str) -> usize {
    data.split(',')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let mut bounds = pair.split('-');
            debug!("Parsing bounds: {}", pair);
            let start: usize = bounds.next().unwrap().trim().parse().unwrap();
            let end: usize = bounds.next().unwrap().trim().parse().unwrap();
            (start, end)
        })
        .flat_map(|(start, end)| start..=end)
        .filter(|id| {
            let digits = id.ilog10() + 1;
            if digits % 2 != 0 {
                // Odd number of digits cannot match pattern
                return false;
            }

            let half = digits / 2;

            // If "top" half matches "bottom" half
            if id / 10_usize.pow(half) == id % 10_usize.pow(half) {
                return true;
            }

            false
        })
        .sum()
}

fn part2(data: &str) -> usize {
    // Capture any string followed by any number of repeats
    let regex = Regex::new(r"^(.+)\1+$").unwrap();

    data.split(',')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let mut bounds = pair.split('-');
            debug!("Parsing bounds: {}", pair);
            let start: usize = bounds.next().unwrap().trim().parse().unwrap();
            let end: usize = bounds.next().unwrap().trim().parse().unwrap();
            (start, end)
        })
        .flat_map(|(start, end)| start..=end)
        .filter(|id| regex.is_match(&id.to_string()).unwrap())
        .sum()
}

pub fn run() {
    let part1 = part1(DATA);
    info!("Day 2 - Part 1: {}", part1);
    let part2 = part2(DATA);
    info!("Day 2 - Part 2: {}", part2);
}

#[cfg(test)]
mod test {

    #[test]
    fn test_part_1() {
        let data = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

        assert_eq!(super::part1(data), 1227775554)
    }

    #[test]
    fn test_part_2() {
        let data = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!(super::part2(data), 4174379265)
    }
}
