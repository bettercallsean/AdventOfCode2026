use std::collections::HashMap ;

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let id_count = parse_ids(input);

    Some(
        id_count
            .iter()
            .sorted_by(|a, b| b.1.cmp(a.1))
            .take(3)
            .map(|(id, _)| *id as u64)
            .fold(1, |acc, e| acc * e)
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let id_count = parse_ids(input);

    Some(
        id_count
            .iter()
            .sorted_by(|a, b| a.1.cmp(b.1))
            .take(3)
            .map(|(id, _)| *id as u64)
            .fold(1, |acc, e| acc * e)
    )
}

fn parse_ids(input: &str) -> HashMap<u16, u64> {
    let mut id_count: HashMap<u16, u64> = HashMap::new();

    for id_str in input.lines() {
        let id = id_str.parse::<u16>().unwrap();
        *id_count.entry(id).or_insert(1) += 1;
    }

    id_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
