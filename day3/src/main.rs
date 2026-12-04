use std::cmp::min;
use std::fs;
fn main() {
    let data = fs::read_to_string("input.txt").expect("Failed to read file");
    println!("Count trees for input data: {}", count_trees(&data));
}


fn str_to_map(map: &str) -> Vec<Vec<bool>> {
    map.lines().map(|line| line.chars().map(|c| c == '#').collect()).collect()
}

fn count_trees(map: &str) -> usize {
    let map = str_to_map(map);
    let mut trees = 0;
    for x in 0..map.len() {
        for y in 0..map[x].len() {
            trees += squares(&map, x, y);

        }

    }
    trees
}

fn squares(map: &Vec<Vec<bool>>, start_x: usize, start_y: usize) -> usize {
    if !map[start_x][start_y] {
        return 0;
    }

    let max_side = min(map.len() - 1 - start_x, map[start_x].len() - 1 - start_y) as usize;
    if max_side == 0 {
        return 0;
    }
    let mut count = 0;
    for side in 1..=max_side {
        if map[start_x + side][start_y] && map[start_x][start_y + side] && map[start_x + side][start_y + side] {
            count += 1;
        }
    }
    count
}

#[allow(dead_code)]
fn print_map(map: Vec<Vec<bool>>) {
    for row in map {
        for &cell in &row {
            print!("{}", if cell { '#' } else { '.' });
        }
        println!();
    }
}

#[cfg(test)]
mod test {
    use super::*;

const MAP1:&str =
"#...#
.....
.....
.....
#...#";

const MAP2:&str =
".#..#
.....
.....
.#..#
.....";

const MAP3:&str =
".....
.....
.##..
.##..
.....";

const MAP4:&str =
"#.###
.##.#
##.##
.#.#.
.##.#";

const MAP5:&str =
"#..#
.##.
.##.
#..#";

const MAP6:&str =
"#...#
.....
..#.#
.....
#.#.#";

const MAP7:&str =
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

const MAP8:&str =
".##..
.##.#
.....
#.##.
..##.";

const MAP9:&str =
"#.#.#
.....
#.#.#
.....
#.#.#";

const MAP10:&str =
"#####
#####
#####
#####
#####";

    #[test]
    fn test_count_squares() {
        assert_eq!(count_trees(MAP1), 1);
        assert_eq!(count_trees(MAP2), 1);
        assert_eq!(count_trees(MAP3), 1);
        assert_eq!(count_trees(MAP4), 1);

        assert_eq!(count_trees(MAP5), 2);
        assert_eq!(count_trees(MAP6), 2);
        assert_eq!(count_trees(MAP7), 2);
        assert_eq!(count_trees(MAP8), 2);

        assert_eq!(count_trees(MAP9), 5);
        assert_eq!(count_trees(MAP10), 30);
    }
}