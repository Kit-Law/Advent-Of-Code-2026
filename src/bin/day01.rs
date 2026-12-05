use std::collections::BTreeMap;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> i64 {
    let mut id_counts = BTreeMap::new();

    input.lines().for_each(|id| {
        *id_counts.entry(id.parse::<i64>().unwrap()).or_insert(0) += 1;
    });

    let mut ordered_counts = Vec::from_iter(id_counts);
    ordered_counts.select_nth_unstable_by_key(2, |&(_, count)| std::cmp::Reverse(count));
    ordered_counts.iter().take(3).map(|(id, _count)| id).product()
}

fn part2(input: &str) -> i64 {
    let mut id_counts = BTreeMap::new();

    input.lines().for_each(|id| {
        *id_counts.entry(id.parse::<i64>().unwrap()).or_insert(0) += 1;
    });

    let mut ordered_counts = Vec::from_iter(id_counts);
    ordered_counts.select_nth_unstable_by_key(2, |&(_, count)| count);
    ordered_counts.iter().take(3).map(|(id, _count)| id).product()
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day01-example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}