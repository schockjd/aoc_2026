use std::{collections::HashMap, fs};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let parsed = parse_input(&data);
    let mut map_costs = Vec::new();
    for map in &parsed {
        let costs = calculate_map_costs(map);
        //print_map_with_costs(map, &costs);
        let robots = find_robots(map);
        let map_cost = robots.iter().map(|&(row, col)| costs[row][col]).sum::<usize>();
        map_costs.push(map_cost);
        println!("Map cost: {}", map_cost);
    }
    println!("Total map costs: {}", map_costs.iter().product::<usize>());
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

fn calculate_map_costs(map: &[Vec<char>]) -> Vec<Vec<usize>> {
    let mut costs = vec![vec![usize::MAX; map[0].len()]; map.len()];

    for row in 0..map.len() {
        for col in 0..map[0].len() {
            if map[row][col] == 'S' {
                shed_cost(map, &mut costs, (row, col));
            }
        }
    }
    costs
}

fn shed_cost(map: &[Vec<char>], costs: &mut Vec<Vec<usize>>, shed: (usize, usize)) {
    let mut unvisited = HashMap::<(usize, usize), usize>::new();

    unvisited.insert(shed, 0);
    costs[shed.0][shed.1] = 0;

    while !unvisited.is_empty() {
        let (&current, &cost) = unvisited.iter().min_by_key(|&(_, &c)| c).unwrap();
        for neighbor in neighbors(map, &current) {
            let next_cost = cost + 1;
            if costs[neighbor.0][neighbor.1] == usize::MAX {
                unvisited.insert(neighbor, next_cost);
            }
            if next_cost < costs[neighbor.0][neighbor.1] {
                costs[neighbor.0][neighbor.1] = next_cost;
            }
        }
        unvisited.remove(&current);
    }
}

fn neighbors(map: &[Vec<char>], pos: &(usize, usize)) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    let (row, col) = *pos;
    if col > 0 && matches!(map[row][col - 1], '.' | 'S' | '@') {
        result.push((row, col - 1));
    }
    if col + 1 < map[0].len() && matches!(map[row][col + 1], '.' | 'S' | '@') {
        result.push((row, col + 1));
    }
    if row > 0 && matches!(map[row - 1][col], '.' | 'S' | '@') {
        result.push((row - 1, col));
    }
    if row + 1 < map.len() && matches!(map[row + 1][col], '.' | 'S' | '@') {
        result.push((row + 1, col));
    }
    result
}

fn find_robots(map: &[Vec<char>]) -> Vec<(usize, usize)> {
    let mut robots = Vec::new();
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            if map[row][col] == '@' {
                robots.push((row, col));
            }
        }
    }
    robots
}

#[allow(dead_code)]
fn print_map_with_costs(map: &[Vec<char>], costs: &[Vec<usize>]) {
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            if costs[row][col] == usize::MAX {
                print!("{}", map[row][col]);
            } else {
                print!("{}", costs[row][col] % 10);
            }
        }
        println!();
    }
}

// use std::{collections::{BTreeMap, HashMap, HashSet}, fs};

// fn main() {
//     let data = fs::read_to_string("input.txt").unwrap();
//     let parsed = parse_input(&data);
//     let mut results = Vec::new();
//     for map in &parsed {
//         let result = find_all_robot_paths(map);
//         results.push(result);
//     }
//     println!("Part 1 Results: {:?}", results.iter().product::<usize>());
//     let mut results = Vec::new();
//     for (i, map) in parsed.iter().enumerate() {
//         println!("Processing map {}", i);
//         let result = all_robots_shortest_paths(map);
//         println!("Result for map {}: {:?}", i, result);
//         results.push(result);
//     }
//     println!("Part 2 Results: {:?}", results.iter().product::<usize>());
// }

// fn parse_input(input: &str) -> Vec<Vec<Vec<char>>> {
//     input
//         .split("\n\n")
//         .map(|section| {
//             section
//                 .lines()
//                 .map(|line| line.chars().collect())
//                 .collect()
//         })
//         .collect()
// }

// #[allow(dead_code)]
// fn print_map(map: &[Vec<char>]) {
//     for row in map {
//         for &cell in row {
//             print!("{}", cell);
//         }
//         println!();
//     }
// }

// #[allow(dead_code)]
// fn print_map_with_robots(map: &[Vec<char>], robots: &[(usize, usize)], _unvisited: &HashMap::<Vec<(usize, usize)>, usize>) {
//     for row in 0..map.len() {
//         for col in 0..map[0].len() {
//             if robots.contains(&(row, col)) {
//                 print!("@");
//             // } else if unvisited.keys().any(|k| k.contains(&(row, col))) {
//             //     print!("?");
//             } else {
//                 if map[row][col] == '@' {
//                     print!(".");
//                 } else {
//                     print!("{}", map[row][col]);
//                 }
//             }
//         }
//         println!();
//     }
// }

// fn neighbors(map: &[Vec<char>], pos: &(usize, usize)) -> Vec<(usize, usize)> {
//     let mut result = Vec::new();
//     let (row, col) = *pos;
//     if col > 0 && matches!(map[row][col - 1], '.' | 'S') {
//         result.push((row, col - 1));
//     }
//     if col + 1 < map[0].len() && matches!(map[row][col + 1], '.' | 'S') {
//         result.push((row, col + 1));
//     }
//     if row > 0 && matches!(map[row - 1][col], '.' | 'S') {
//         result.push((row - 1, col));
//     }
//     if row + 1 < map.len() && matches!(map[row + 1][col], '.' | 'S') {
//         result.push((row + 1, col));
//     }
//     result
// }

// fn robot_shortest_path(map: &[Vec<char>], start: (usize, usize)) -> usize {

//     // println!("Starting shortest path calculation from {:?}", start);
//     // print_map(map);

//     // Implement the shortest path algorithm for a single robot here.
//     let mut dist = HashMap::<(usize, usize), usize>::new();
//     let mut connections: HashMap<(usize, usize), HashSet<(usize, usize)>> = HashMap::new();
//     let mut unvisited = HashMap::<(usize, usize), usize>::new();
//     let mut prev = HashMap::<(usize, usize), (usize, usize)>::new();
    
//     unvisited.insert(start, 0);

//     while !unvisited.is_empty() {
//         let current = *unvisited.iter().min_by_key(|&(_, &d)| d).unwrap().0;
//         //println!("\nCurrent node: {:?} is '{}'", current, map[current.0][current.1]);
//         if map[current.0][current.1] == 'S' {
//             return *dist.get(&current).unwrap_or(&0);
//         }
//         for n in neighbors(&map, &current) {
//             if !dist.contains_key(&n) {
//                 unvisited.insert(n, dist.get(&current).unwrap_or(&0) + 1);
//             }
//             connections.entry(current).or_default().insert(n);
//             connections.entry(n).or_default().insert(current);
//         }
//         //println!("Connections for current node: {:?}", connections[&current]);
//         //println!("Unvisited nodes: {:?}", unvisited);

//         for neighbor in &connections[&current] {
//             let alt = dist.get(&current).unwrap_or(&0) + 1;
//             if alt < *dist.get(neighbor).unwrap_or(&usize::MAX) {
//                 dist.insert(*neighbor, alt);
//                 prev.insert(*neighbor, current);
//             }
//         }
//         unvisited.remove(&current);
//         //println!("Distances: {:?}", dist);
//         //println!("Unvisited after removal: {:?}", unvisited);
//     }
//     panic!("didn't find an endpoint.");
// }

// fn find_all_robot_paths(map: &[Vec<char>]) -> usize {

//     let mut robots = Vec::new();
//     for row in 0..map.len() {
//         for col in 0..map[0].len() {
//             if map[row][col] == '@' {
//                 robots.push((row, col));
//             }
//         }
//     }

//     robots.iter().map(|&start| robot_shortest_path(map, start)).sum()
// }

// fn all_neighbors(map: &[Vec<char>], pos: &Vec<(usize, usize)>) -> Vec<Vec<(usize, usize)>> {
//     let mut result = Vec::new();

//     for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
//         let mut new_pos = Vec::new();
//         for (row, col) in pos {
//             let new_row = (*row as isize + dr) as usize;
//             let new_col = (*col as isize + dc) as usize;
//             if matches!(map[new_row][new_col], '.' | 'S' | '@') {
//                 new_pos.push((new_row, new_col));
//             } else {
//                 new_pos.push((*row, *col));
//             }
//         }
//         if new_pos != *pos {
//             result.push(new_pos.clone());
//         }
//     }
//     result
// }

// fn all_robots_shortest_paths(map: &[Vec<char>]) -> usize {
//     let mut robots = Vec::new();
//     for row in 0..map.len() {
//         for col in 0..map[0].len() {
//             if map[row][col] == '@' {
//                 robots.push((row, col));
//             }
//         }
//     }

//     //println!("Robots: {:?}", robots);

//     let mut dist = HashMap::<Vec<(usize, usize)>, usize>::new();
//     let mut unvisited = BTreeMap::<usize, HashSet<Vec<(usize, usize)>>>::new();

//     dist.insert(robots.iter().cloned().collect::<Vec<(usize, usize)>>(), 0);
//     unvisited.insert(0, vec![robots.iter().cloned().collect::<Vec<(usize, usize)>>()].into_iter().collect());


//     //while !unvisited.is_empty() {
//     for _iteration in 0.. {
//         let current = unvisited.first_key_value().unwrap().1.iter().next().unwrap().clone();
//         //println!("\nCurrent node: {:?}, iteration: {}", current, iteration);
//         //println!("Current node positions: {:?}", current.iter().map(|&(row, col)| map[row][col]).collect::<Vec<_>>());
//         //print_map_with_robots(map, &current.iter().cloned().collect::<Vec<_>>(), &unvisited);
//         if current.iter().all(|&(row, col)| map[row][col] == 'S') {
//             return *dist.get(&current).unwrap_or(&0);
//         }

//         for n in all_neighbors(&map, &current) {
//             if !dist.contains_key(&n) {
//                 unvisited.entry(dist.get(&current).unwrap_or(&0) + 1).or_default().insert(n.clone());
//             }

//             let alt = dist.get(&current).unwrap_or(&0) + 1;
//             if alt < *dist.get(&n).unwrap_or(&usize::MAX) {
//                 dist.insert(n.clone(), alt);
//             }
//         }

//         let current_dist = *dist.get(&current).unwrap_or(&0);
//         if let Some(set) = unvisited.get_mut(&current_dist) {
//             set.remove(&current);
//             if set.is_empty() {
//                 unvisited.remove(&current_dist);
//             }
//         }
//         //println!("Distances: {:?}", dist);
//         //println!("Unvisited after removal: {:?}", unvisited);
//     }
//     panic!("didn't find an endpoint.");

// }

// #[cfg(test)]
// mod tests {
//     use super::*;

//     const EXAMPLE: &str = "\
// ###################
// #@#...#@....#@....#
// #.#.#.#.###.#.#####
// #...#.#.#.#.#.#...#
// #.#####.#.#.#.#.#.#
// #....S#...#S#...#S#
// ###################

// #########################
// #@..#.#@....#@..#.#@....#
// #.###.#.#####.#.#.#####.#
// #.....#.#...#.#.#.#.#...#
// #####.#.#.###.###.#.#.###
// #....S#....S#....S#....S#
// #########################

// #########################
// #@..#...#@....#.#@......#
// #.#.#.#.#.#####.#.#.#####
// #.#...#.#.#.....#.#.....#
// #.#######.#.###.#.#####.#
// #...#...#.#...#.#.#...#.#
// #.#.#.###.###.#.#.###.#.#
// #.#....S#.....#S#...#..S#
// #########################";

//     #[test]
//     fn test_parse() {
//         let parsed = parse_input(EXAMPLE);
//         assert_eq!(parsed.len(), 3);
//         assert_eq!(parsed[0].len(), 7);
//         assert_eq!(parsed[1].len(), 7);
//         assert_eq!(parsed[2].len(), 9);
//     }

//     #[test]
//     fn test_find_robot_paths() {
//         let parsed = parse_input(EXAMPLE);
//         let mut results = Vec::new();
//         for map in parsed {
//             let result = find_all_robot_paths(&map);
//             results.push(result);
//         }
//         assert_eq!(results.iter().product::<usize>(), 48384); // Replace 1 with the expected product of shortest paths
//     }

//     #[test]
//     fn test_find_all_robot_paths() {
//         let parsed = parse_input(EXAMPLE);
//         let mut results = Vec::new();
//         for map in parsed {
//             let result = all_robots_shortest_paths(&map);
//             println!("Result for map: {}", result);
//             results.push(result);
//         }
//         assert_eq!(results.iter().product::<usize>(), 11424);
//     }

// }