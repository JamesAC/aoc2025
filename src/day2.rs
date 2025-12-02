use tracing::{debug, info};

const DATA: &str = include_str!("data/day2.txt");

fn part1(data: &str) -> usize {
    0
}

pub(crate) fn part2(data: &str) -> usize {
    0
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

        assert_eq!(super::part1(data), 3)
    }

    #[test]
    fn test_part_2() {
        let data = "";

        assert_eq!(super::part2(data), 6)
    }
}
