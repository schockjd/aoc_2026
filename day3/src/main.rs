use std::cmp::min;
use std::fs;
fn main() {
    let data = fs::read_to_string("input.txt").expect("Failed to read file");
    println!("Count trees for input data: {}", count_trees(&data));
    println!("Count tilted trees for input data: {}", count_tilted_trees(&data));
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

fn squares(map: &[Vec<bool>], start_x: usize, start_y: usize) -> usize {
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

fn count_tilted_trees(map: &str) -> usize {
    let map = str_to_map(map);
    let mut count = 0;
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            count += tilted_squares(&map, x, y);
        }
    }
    count
}

fn tilted_squares(map: &[Vec<bool>], start_x: usize, start_y: usize) -> usize {
    if !map[start_y][start_x] {
        return 0;
    }
    let max_side = min(map.len() - 1 - start_x, map[start_x].len() - 1 - start_y) as usize;
    if max_side == 0 {
        return 0;
    }
    //print!("Checking tilted squares starting at ({}, {}): \n", start_x, start_y);
    let mut count = 0;
    for y_prime in 0..=map.len() {
        for x_prime in 1..=map[0].len() {
            if x_prime == 0 && y_prime == 0 { continue; }
            let x = start_x + x_prime;
            let y = start_y + y_prime;
            if y >= map.len() || x >= map[y].len() {
                continue;
            }
            //println!("  checking position ({}, {})", x, y);
            if !map[y][x] {
                continue;
            }
            //println!("  found upper right at ({}, {})", x, y);
            let delta = (x as isize - start_x as isize, y as isize - start_y as isize);
            //println!("  delta: ({}, {})", delta.0, delta.1);
            let lower_right = (x as isize - delta.1, y as isize + delta.0);
            if map.get(lower_right.1 as usize).and_then(|row| row.get(lower_right.0 as usize)) != Some(&true) {
                continue;
            }
            //println!("  lower right: ({}, {})", lower_right.0, lower_right.1);
            let lower_left = (lower_right.0 - delta.0, lower_right.1 - delta.1);
            if map.get(lower_left.1 as usize).and_then(|row| row.get(lower_left.0 as usize)) != Some(&true) {
                continue;
            }
            //println!("  lower left: ({}, {})", lower_left.0, lower_left.1);
            //println!("  found tilted square with corners: ({}, {}), ({}, {}), ({}, {}), ({}, {})",
            //    start_x, start_y,
            //    x, y,
            //    lower_left.0, lower_left.1,
            //    lower_right.0, lower_right.1);
            count += 1;
        }
    }
    //println!("total tilted squares: {}", count);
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
    fn test_count_trees() {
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

const MAP11:&str =
"#...#
.....
.....
.....
#...#";

const MAP12:&str =
".#...
....#
.....
#....
...#.";

const MAP13:&str =
"..#..
.....
#...#
.....
..#..";

const MAP14:&str =
"....#..
.......
#......
.......
......#
.......
..#....";

const MAP15:&str =
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

const MAP16:&str =
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

const MAP17:&str =
"#.###
.##.#
##.##
.#.#.
.##.#";

const MAP18:&str =
"#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_count_tilted_trees() {
        assert_eq!(count_tilted_trees(MAP11), 1);
        assert_eq!(count_tilted_trees(MAP12), 1);
        assert_eq!(count_tilted_trees(MAP13), 1);
        assert_eq!(count_tilted_trees(MAP14), 1);

        assert_eq!(count_tilted_trees(MAP15), 6);
        assert_eq!(count_tilted_trees(MAP16), 6);

        assert_eq!(count_tilted_trees(MAP17), 5);

        assert_eq!(count_tilted_trees(MAP18), 196);
    }

}