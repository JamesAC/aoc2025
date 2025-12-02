const PART1_DATA: &str = include_str!("data/day1_part1.txt");

fn rotate(pos: &mut isize, dir: &str, count: u16) {
    match dir {
        "L" => {
            if *pos < count as isize {
                *pos = *pos - count as isize + 100;
            } else {
                *pos -= count as isize;
            }
        }
        "R" => {
            if *pos + count as isize > 99 {
                *pos = count as isize + *pos - 100;
            } else {
                *pos += count as isize;
            }
        }
        _ => panic!("Unknown direction"),
    }
}

pub(crate) fn part1(data: &str) -> usize {
    let mut hits = 0;
    let mut pos: isize = 50;
    data.lines()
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
pub(crate) fn part2() {
    println!("Day 1 - Part 2");
}
pub fn run() {
    part1(PART1_DATA);
    part2();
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
    fn test_rotate_left_past_0() {
        let mut pos = 50;
        super::rotate(&mut pos, "L", 68);

        assert_eq!(pos, 82);
    }

    #[test]
    fn test_rotate_right_past_99() {
        let mut pos = 90;
        super::rotate(&mut pos, "R", 15);

        assert_eq!(pos, 5);
    }
}
