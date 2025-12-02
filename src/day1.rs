use tracing::{debug, info};

const PART1_DATA: &str = include_str!("data/day1_part1.txt");

fn rotate(pos: &mut isize, dir: &str, count: u16) -> usize {
    let mut overflows = 0;
    match dir {
        "L" => {
            *pos -= count as isize;

            while *pos < 0 {
                *pos += 100;
                overflows += 1;
            }
        }
        "R" => {
            *pos += count as isize;
            while *pos > 99 {
                *pos -= 100;
                overflows += 1;
            }
        }
        _ => panic!("Unknown direction"),
    }
    overflows
}

pub(crate) fn part1(data: &str) -> usize {
    let mut hits = 0;
    let mut pos: isize = 50;
    data.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            (
                std::str::from_utf8(&line.as_bytes()[..1]).unwrap(),
                line[1..].parse::<u16>().unwrap(),
            )
        })
        .for_each(|(dir, count)| {
            rotate(&mut pos, dir, count);
            if pos == 0 {
                hits += 1;
            }
        });
    hits
}

pub(crate) fn part2(data: &str) -> usize {
    let mut hits = 0;
    let mut pos: isize = 50;
    data.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            (
                std::str::from_utf8(&line.as_bytes()[..1]).unwrap(),
                line[1..].parse::<u16>().unwrap(),
            )
        })
        .for_each(|(dir, count)| {
            // Full rotations
            let mut overflows = count / 100;
            if pos == 0 {
                // We were already at 0 so don't count this overflow
            } else if (pos - count as isize % 100 <= 0 && dir == "L")
                || (count as isize % 100 + pos >= 100 && dir == "R")
            {
                // Remainder took us over 0 in one direction or the other
                overflows += 1;
            }

            // Update position to sync
            rotate(&mut pos, dir, count);
            debug!(
                "Rotated {}{} to position {}, overflows {}",
                dir, count, pos, overflows
            );
            hits += overflows;
        });
    hits as usize
}

pub fn run() {
    let part1 = part1(PART1_DATA);
    info!("Day 1 - Part 1: {}", part1);
    let part2 = part2(PART1_DATA);
    info!("Day 1 - Part 2: {}", part2);
}

#[cfg(test)]
mod test {
    use super::part1;

    #[test]
    fn test_day_1() {
        let data = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

        assert_eq!(part1(data), 3)
    }

    #[test]
    fn test_day_2() {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_test_writer()
            .init();
        let data = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

        assert_eq!(super::part2(data), 6)
    }

    #[test]
    fn test_rotate_left_past_0() {
        let mut pos = 50;
        let overflows = super::rotate(&mut pos, "L", 68);

        assert_eq!(pos, 82);
        assert_eq!(overflows, 1);
    }

    #[test]
    fn test_rotate_right_past_99() {
        let mut pos = 90;
        let overflows = super::rotate(&mut pos, "R", 15);

        assert_eq!(pos, 5);
        assert_eq!(overflows, 1);
    }
}
