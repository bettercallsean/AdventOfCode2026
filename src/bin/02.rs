use std::collections::HashMap;
use itertools::Itertools;

advent_of_code::solution!(2);

const WAYPOINT: &str = "roygbvroygbv";
const WAYPOINT_LENGTH: u64 = WAYPOINT.len() as u64;

pub fn part_one(input: &str) -> Option<u64> {
    let waypoint_indices = get_waypoint_indices(WAYPOINT);
    let mut robot_position: u64 = 0;
    let mut total: u64 = 0;

    for colour in input.chars() {
        let new_position = waypoint_indices.get(&colour).unwrap().iter().find_or_first(|f| *f > &robot_position).unwrap();

        let positions_to_move = if new_position < &robot_position {
            (WAYPOINT_LENGTH + new_position) - robot_position
        } else {
            new_position - robot_position
        };

        total += positions_to_move;

        robot_position += positions_to_move;

        if robot_position >= WAYPOINT_LENGTH {
            robot_position = robot_position % WAYPOINT_LENGTH;
        }
    }

    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let waypoint_indices = get_waypoint_indices(WAYPOINT);
    let mut waypoint_indices_count = input.chars().into_iter().counts_by(|c| c);
    let mut robot_position: u64 = 0;
    let mut total: u64 = 0;

    let colour_orders = HashMap::from(
        [
            ('r', vec!['r', 'v', 'b', 'g', 'y', 'o']),
            ('o', vec!['o', 'r', 'v', 'b', 'g', 'y']),
            ('y', vec!['y', 'o', 'r', 'v', 'b', 'g']),
            ('g', vec!['g', 'y', 'o', 'r', 'v', 'b']),
            ('b', vec!['b', 'g', 'y', 'o', 'r', 'v']),
            ('v', vec!['v', 'b', 'g', 'y', 'o', 'r'])
        ]
    );

    let waypoint = WAYPOINT.chars().collect::<Vec<char>>();
    while waypoint_indices_count.iter().any(|(_, &count)| count > 0) {
        let colour = waypoint[robot_position as usize];
        let colour_order = colour_orders.get(&colour).unwrap();
        let mut next_position_index = 0 as u64;
        let mut next_position_colour = colour_order[next_position_index as usize];

        while waypoint_indices_count.get(&next_position_colour).unwrap_or(&0) == &0 {
            next_position_index += 1;
            next_position_colour = colour_order[next_position_index as usize];
        }

        let new_position = waypoint_indices.get(&next_position_colour).unwrap().iter().find_or_first(|f| *f > &robot_position).unwrap();
        let positions_to_move = if new_position < &robot_position {
            (WAYPOINT_LENGTH + new_position) - robot_position
        } else {
            new_position - robot_position
        };

        robot_position += positions_to_move;

        if robot_position >= WAYPOINT_LENGTH {
            robot_position = robot_position % WAYPOINT_LENGTH;
        }

        waypoint_indices_count.entry(next_position_colour).and_modify(|e| *e -= 1);
        total += positions_to_move;
    }

    Some(total as u64)
}

fn get_waypoint_indices(input: &str) -> HashMap<char, Vec<u64>> {
    let mut waypoint_indices: HashMap<char, Vec<u64>> = HashMap::new();

    for (i, c) in input.chars().enumerate() {
        // let i = if i == 0 { 0 } else { i as u64 };
        waypoint_indices.entry(c).or_insert(Vec::new()).push(i as u64);
    }

    waypoint_indices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }
}
