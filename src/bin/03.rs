advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let forest = get_forest_vec(input);
    let max_width = forest.iter().map(|row| row.len()).max().unwrap_or(0);
    let max_height = forest.len();
    let mut total_trees = 0;

    for x in 0..max_width {
        for y in 0..max_height {
            let mut size = 1;
            if !is_tree(&forest, x, y) {
                continue;
            }

            while size < max_height {
                if is_valid_tree(&forest, x, y, size) {
                    total_trees += 1;
                    println!("Tree at ({}, {}) of size {}", x, y, size);
                }

                size += 1;
            }
        }
    }

    Some(total_trees)
}

pub fn part_two(input: &str) -> Option<u64> {
    let forest = get_forest_vec(input);
    let max_width = forest.iter().map(|row| row.len()).max().unwrap_or(0);
    let max_height = forest.len();
    let mut total_trees = 0;

    for x in 0..max_width - 1 {
        for y in 0..max_height - 1 {
            let mut size = 1;
            if !is_tree(&forest, x, y) {
                continue;
            }

            while size < max_height {
                let tree_count = is_valid_rotated_tree(&forest, x, y, size);
                total_trees += tree_count;
                size += 1;
            }
        }
    }

    Some(total_trees)
}

fn get_forest_vec(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn is_valid_tree(forest: &Vec<Vec<char>>, x: usize, y: usize, size: usize) -> bool {
    is_tree(forest, x + size, y) && is_tree(forest, x, y + size) && is_tree(forest, x+size, y+size)
}

fn is_valid_rotated_tree(forest: &Vec<Vec<char>>, x: usize, y: usize, size: usize) -> u64 {
    let mut rotation = 0;
    let mut tree_count = 0;

    while rotation < size {
        let top_left = (x, y);
        let mut top_right = (x, y + size);
        let mut bottom_right = (x + size, y + size);
        let mut bottom_left = (x + size, y);

        if top_right.1 < rotation || bottom_right.1 < (rotation  * 2) || bottom_left.0 < rotation || bottom_left.1 < rotation {
            break;
        }

        top_right = (top_right.0 + rotation, top_right.1 - rotation);
        bottom_right = (bottom_right.0, bottom_right.1 - (rotation * 2));
        bottom_left = (bottom_left.0 - rotation, bottom_left.1 - rotation);

        // println!("Checking positions: ({}, {}), ({}, {}), ({}, {}), ({}, {})", top_left.0, top_left.1, top_right.0, top_right.1, bottom_left.0, bottom_left.1, bottom_right.0, bottom_right.1);
        if is_tree(forest, top_left.0, top_left.1) && is_tree(forest, top_right.0, top_right.1) && is_tree(forest, bottom_left.0, bottom_left.1) && is_tree(forest, bottom_right.0, bottom_right.1)  {
            tree_count += 1;
            // tree_printer(forest, &vec![top_left, top_right, bottom_left, bottom_right]);
        }

        rotation += 1;
    }

    tree_count
}

fn is_tree(forest: &Vec<Vec<char>>, x: usize, y: usize) -> bool {
    x < forest.len() && y < forest[0].len() && forest[x][y] == '#'
}

#[allow(dead_code)]
fn tree_printer(forest: &Vec<Vec<char>>, coords: &Vec<(usize, usize)>) {
    println!("Tree at position: ({}, {})", coords[0].0, coords[0].1);
    for i in 0..forest.len() {
        for j in 0..forest[0].len() {
            if coords.contains(&(i, j)) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(5));
    }
}
