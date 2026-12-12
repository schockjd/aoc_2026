use std::{collections::{HashMap, HashSet}, fs};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let parsed = parse_input(&data);
    let mut results = Vec::new();
    for map in parsed {
        let result = find_all_robot_paths(&map);
        results.push(result);
    }
    println!("Results: {:?}", results.iter().product::<usize>());
}

fn parse_input(input: &str) -> Vec<Vec<Vec<char>>> {
    input
        .split("\n\n")
        .map(|section| {
            section
                .lines()
                .map(|line| line.chars().collect())
                .collect()
        })
        .collect()
}

#[allow(dead_code)]
fn print_map(map: &[Vec<char>]) {
    for row in map {
        for &cell in row {
            print!("{}", cell);
        }
        println!();
    }
}

fn neighbors(map: &[Vec<char>], pos: &(usize, usize)) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    let (row, col) = *pos;
    if col > 0 && matches!(map[row][col - 1], '.' | 'S') {
        result.push((row, col - 1));
    }
    if col + 1 < map[0].len() && matches!(map[row][col + 1], '.' | 'S') {
        result.push((row, col + 1));
    }
    if row > 0 && matches!(map[row - 1][col], '.' | 'S') {
        result.push((row - 1, col));
    }
    if row + 1 < map.len() && matches!(map[row + 1][col], '.' | 'S') {
        result.push((row + 1, col));
    }
    result
}

fn robot_shortest_path(map: &[Vec<char>], start: (usize, usize)) -> usize {

    // println!("Starting shortest path calculation from {:?}", start);
    // print_map(map);

    // Implement the shortest path algorithm for the robot here
    let mut dist = HashMap::<(usize, usize), usize>::new();
    let mut connections: HashMap<(usize, usize), HashSet<(usize, usize)>> = HashMap::new();
    let mut unvisited = HashMap::<(usize, usize), usize>::new();
    let mut prev = HashMap::<(usize, usize), (usize, usize)>::new();
    
    unvisited.insert(start, 0);

    while !unvisited.is_empty() {
        let current = *unvisited.iter().min_by_key(|&(_, &d)| d).unwrap().0;
        //println!("\nCurrent node: {:?} is '{}'", current, map[current.0][current.1]);
        if map[current.0][current.1] == 'S' {
            return *dist.get(&current).unwrap_or(&0);
        }
        for n in neighbors(&map, &current) {
            if !dist.contains_key(&n) {
                unvisited.insert(n, dist.get(&current).unwrap_or(&0) + 1);
            }
            connections.entry(current).or_default().insert(n);
            connections.entry(n).or_default().insert(current);
        }
        //println!("Connections for current node: {:?}", connections[&current]);
        //println!("Unvisited nodes: {:?}", unvisited);

        for neighbor in &connections[&current] {
            let alt = dist.get(&current).unwrap_or(&0) + 1;
            if alt < *dist.get(neighbor).unwrap_or(&usize::MAX) {
                dist.insert(*neighbor, alt);
                prev.insert(*neighbor, current);
            }
        }
        unvisited.remove(&current);
        //println!("Distances: {:?}", dist);
        //println!("Unvisited after removal: {:?}", unvisited);
    }
    panic!("didn't find an endpoint.");
}

fn find_all_robot_paths(map: &[Vec<char>]) -> usize {

    let mut robots = Vec::new();
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            if map[row][col] == '@' {
                robots.push((row, col));
            }
        }
    }

    robots.iter().map(|&start| robot_shortest_path(map, start)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_parse() {
        let parsed = parse_input(EXAMPLE);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].len(), 7);
        assert_eq!(parsed[1].len(), 7);
        assert_eq!(parsed[2].len(), 9);
    }

    #[test]
    fn test_find_robot_paths() {
        let parsed = parse_input(EXAMPLE);
        let map = &parsed[0];
        let result = find_all_robot_paths(map);
        assert_eq!(result, 28);
    }

    #[test]
    fn test_find_all_robot_paths() {
        let parsed = parse_input(EXAMPLE);
        let mut results = Vec::new();
        for map in parsed {
            let result = find_all_robot_paths(&map);
            results.push(result);
        }
        assert_eq!(results.iter().product::<usize>(), 48384); // Replace 1 with the expected product of shortest paths
    }
}