use std::collections::HashMap;
use std::sync::LazyLock;
use std::iter;

const INPUT: &str = include_str!("../../inputs/day02.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

const fn waypoint_pos(c: char) -> i32 {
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

fn part1(input: &str) -> i32 {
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

const fn sort_order(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => panic!("Invalid waypoint character"),
    }
}

fn part2(input: &str) -> i32 {
    let mut waypoints: Vec<char> = input.chars().collect();

    waypoints.sort_by(|l, r| sort_order(*l).cmp(&sort_order(*r)));

    part1(&waypoints.iter().cloned().collect::<String>())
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