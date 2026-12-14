use std::{collections::{BTreeSet, HashMap}, fs};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let parsed = parse_input(&data);
    let mut map_costs = Vec::new();
    println!("Part 1:");
    for map in &parsed {
        let costs = calculate_map_costs(map);
        //print_map_with_costs(map, &costs);
        let robots = find_robots(map);
        let map_cost = robots.iter().map(|&(row, col)| costs[row][col]).sum::<usize>();
        map_costs.push(map_cost);
        println!("Map cost: {}", map_cost);
    }
    println!("Total map costs: {}", map_costs.iter().product::<usize>());

    println!("\nPart 2:");
    let mut map_costs = Vec::new();
    for map in &parsed {
        let costs = calculate_map_costs(map);
        let map_cost = broadcast_cost(map, &find_robots(map), &find_sheds(map), &costs);
        //print_map_with_costs(map, &costs);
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

    for shed in find_sheds(map) {
        shed_cost(map, &mut costs, shed);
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

fn find_sheds(map: &[Vec<char>]) -> Vec<(usize, usize)> {
    let mut sheds = Vec::new();
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            if map[row][col] == 'S' {
                sheds.push((row, col));
            }
        }
    }
    sheds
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

// -- pt 2
#[derive(Debug, Clone, Eq, Hash)]
struct UnvisitedNode {
    positions: Vec<(usize, usize)>,
    heuristic_cost: usize,
}

impl PartialEq for UnvisitedNode {
    fn eq(&self, other: &Self) -> bool {
        self.positions == other.positions && self.heuristic_cost == other.heuristic_cost
    }
}
impl Ord for UnvisitedNode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let result = self.heuristic_cost.cmp(&other.heuristic_cost);
        if result == std::cmp::Ordering::Equal {
            self.positions.cmp(&other.positions)
        } else {
            result
        }
    }
}

impl PartialOrd for UnvisitedNode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn broadcast_cost(map: &[Vec<char>], robots: &[(usize, usize)], sheds: &[(usize, usize)], costs: &[Vec<usize>]) -> usize{
    let mut dist = HashMap::<Vec<(usize, usize)>, usize>::new();
    let mut unvisited = BTreeSet::<UnvisitedNode>::new();
    let mut unvisited_nodes = HashMap::<Vec<(usize, usize)>, UnvisitedNode>::new();

    let start = UnvisitedNode {
        positions: robots.to_vec(),
        heuristic_cost: 0,
    };

    unvisited.insert(start);
    dist.insert(robots.to_vec(), 0);
    //println!("Sheds: {:?}", sheds);
    while !unvisited.is_empty() {
    //for _ in 0..3 {
        let current = unvisited.pop_first().unwrap();
        //println!("\nCurrent: {:?}", current);
        let current_dist = *dist.get(&current.positions).unwrap();

        if current.positions.iter().all(|pos| sheds.contains(pos)) {
            return current_dist;
        }

        let next_dist = current_dist + 1;

        for neighbor in all_neighbors(map, &current.positions) {
            let neighbor_dist = *dist.get(&neighbor).unwrap_or(&usize::MAX);
            //println!("  Neighbor: {:?} ({})", neighbor, neighbor_dist);
            let neighbor_cost = neighbor.iter().map(|&(row, col)| costs[row][col]).max().unwrap();
            let neighbor_node = UnvisitedNode {
                positions: neighbor.clone(),
                heuristic_cost: next_dist + neighbor_cost,
            };
            if neighbor_dist == usize::MAX {
                unvisited.insert(neighbor_node.clone());
                unvisited_nodes.insert(neighbor.clone(), neighbor_node.clone());
            }

            if next_dist < neighbor_dist {
                //println!("    Dist: {}->{}", neighbor_dist, next_dist);
                dist.insert(neighbor.clone(), next_dist);
                //println!("    Unvisited: {:?}", unvisited);
                unvisited.remove(unvisited_nodes.get(&neighbor).unwrap());
                unvisited.insert(neighbor_node.clone());
                unvisited_nodes.insert(neighbor.clone(), neighbor_node);
                //println!("    Unvisited: {:?}", unvisited);
            }
        }
    }
    panic!("no path");
}

fn all_neighbors(map: &[Vec<char>], pos: &Vec<(usize, usize)>) -> Vec<Vec<(usize, usize)>> {
    let mut result = Vec::new();

    for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let mut new_pos = Vec::new();
        for (row, col) in pos {
            let new_row = (*row as isize + dr) as usize;
            let new_col = (*col as isize + dc) as usize;
            if matches!(map[new_row][new_col], '.' | 'S' | '@') {
                new_pos.push((new_row, new_col));
            } else {
                new_pos.push((*row, *col));
            }
        }
        if new_pos != *pos {
            result.push(new_pos.clone());
        }
    }
    result
}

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