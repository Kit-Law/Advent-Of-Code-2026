use std::iter;

const INPUT: &str = include_str!("../../inputs/day02.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

const fn waypoint_pos(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid waypoint character"),
    }
}

fn part1(input: &str) -> usize {
    let mut waypoints = iter::once('r')
                      .chain(input.chars().into_iter())
                      .peekable();

    let mut dist = 0;

    while let Some(current) = waypoints.next() {
        if let Some(&next) = waypoints.peek() {
            if current == next {
                dist += 6;
            }
            else if waypoint_pos(current) < waypoint_pos(next) {
                dist += waypoint_pos(next) - waypoint_pos(current);
            }
            else {
                dist += waypoint_pos(next) + (6 - waypoint_pos(current));
            }
        }
    }

    dist
}

fn part2(input: &str) -> usize {
    let mut counts: [usize; 6] = [0; 6];
    // Add starting pos at red
    counts[0] += 1;

    input.chars().for_each(|colour| counts[waypoint_pos(colour)] += 1);
    counts.rotate_left(1);

    let mut dist = 0;
    let cal_loop_dist = |count| (count - 1) * 6;
    let cal_next_dist = |current_index, next_index| 6 - (next_index - current_index); 

    let mut count_index = counts.iter()
                    .enumerate()
                    .filter(|(_, count)| **count > 0)
                    .peekable();

    while let Some((index, count)) = count_index.next() {
        if let Some(&(next_index, _)) = count_index.peek() {
            dist += cal_loop_dist(count) + cal_next_dist(index, next_index);
        }
        else {
            dist += cal_loop_dist(count)
        }
    }

    dist
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day02-example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 22);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 103);
    }
}