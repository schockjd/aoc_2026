use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use memoize::memoize;

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let connections = parse_connections(&data);
    let center = find_center(&connections);
    println!("Center: {}", center);
    let mut known_points = BTreeMap::new();
    known_points.insert(1, (47, 30));
    known_points.insert(2, (29, 59));
    known_points.insert(3, (56, 35));
    let target = 2026;
    let coordinates = find_coordinates(&connections, known_points, target);
    println!("Points: {:?}", coordinates);

}

fn parse_connections(input: &str) -> BTreeMap<usize, BTreeSet<usize>> {
    let mut connections: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for line in input.lines() {
        let mut parts = line.split('-');
        let a: usize = parts.next().unwrap().parse().unwrap();
        for b in parts.next().unwrap_or("").split(',') {
            if let Ok(b) = b.parse() {
                connections.entry(a).or_default().insert(b);
                connections.entry(b).or_default().insert(a);
            }
        }
    }
    println!("Connections: {:?}", connections.len());
    connections
}

#[memoize(Ignore: connections)]
fn find_distances(connections: &BTreeMap<usize, BTreeSet<usize>>, start: usize) -> (BTreeMap<usize, usize>, BTreeMap<usize, usize>) {
    let mut dist: BTreeMap<usize, usize> = connections.keys().map(|&k| (k, usize::MAX)).collect();
    dist.insert(start, 0);

    let mut unvisited: BTreeSet<usize> = connections.keys().copied().collect();

    let mut prev: BTreeMap<usize, usize> = BTreeMap::new();

    while ! unvisited.is_empty(){
        let current = unvisited.iter().min_by_key(|&&k| dist[&k]).copied().unwrap();
        for &neighbor in &connections[&current] {
            let alt = dist[&current].saturating_add(1);
            if alt < dist[&neighbor] {
                dist.insert(neighbor, alt);
                prev.insert(neighbor, current);
            }
        }
        unvisited.remove(&current);
    }

    (dist, prev)
}

fn find_center(connections: &BTreeMap<usize, BTreeSet<usize>>) -> usize {
    let corners = connections.iter().filter_map(|(k, neighbors)| if neighbors.len() == 2 { Some(*k) } else { None }).collect::<Vec<_>>();

    let distances = corners.iter().map(|&corner| find_distances(connections, corner).0).collect::<Vec<_>>();

    let (first, rest) = distances.split_first().unwrap();

    for node in connections.keys() {
        if rest.iter().all(|dist| dist[node] == first[node]) {
            return *node;
        }
    }
    panic!("No center found");
}

fn path(prev: &BTreeMap<usize, usize>, start: usize, end: usize) -> Vec<usize> {
    let mut path = Vec::new();
    let mut current = end;
    while current != start {
        path.push(current);
        current = prev[&current];
    }
    path.push(start);
    path.reverse();
    path
}

#[allow(clippy::type_complexity)]
fn find_coordinates(connections: &BTreeMap<usize, BTreeSet<usize>>, known_points: BTreeMap<usize, (usize, usize)>, target: usize) -> (usize, usize) {
    let corners = connections.iter().filter_map(|(k, neighbors)| if neighbors.len() == 2 { Some(*k) } else { None }).collect::<Vec<_>>();
    println!("Corners: {:?}", corners);
    let mut corner_maps: BTreeMap<usize, (BTreeMap<usize, usize>, BTreeMap<usize, usize>)> = BTreeMap::new();

    for corner in &corners {
        corner_maps.insert(*corner, find_distances(connections, *corner));
    }

    let mut corner_axes: BTreeMap<usize, Vec<Vec<usize>>> = BTreeMap::new();
    for (corner, (_dist, prev)) in &corner_maps {
        let mut axes = Vec::new();
        for other_corner in &corners {
            if corner != other_corner {
                let p = path(prev, *corner, *other_corner);
                axes.push(p);
            }
        }
        axes.sort_by_key(|p| p.len());
        corner_axes.insert(*corner, axes[0..2].to_vec());
    }

    let top_left = corners[0];
    let top_right = *corner_axes[&top_left][0].last().unwrap();
    let bottom_left = *corner_axes[&top_left][1].last().unwrap();
    let bottom_right = {
        let mut c = corners.clone();
        c.retain(|x|x != &top_left && x != &top_right && x != &bottom_left);
        c.pop().unwrap()
    };

    println!("Top Left: {:?}, Top Right: {:?}, Bottom Left: {:?}, Bottom Right: {:?}", top_left, top_right, bottom_left, bottom_right);
    let mut points: Vec<Vec<usize>> = Vec::new();
    for (p_left, p_right) in corner_axes[&top_left][1].iter().zip(corner_axes[&top_right][1].iter()) {
        //println!("Point on axes from left: {:?}, right: {:?}", p_left, p_right);
        let (_dist, prev) = find_distances(connections, *p_left);
        let p = path(&prev, *p_left, *p_right);
        //println!("Path from left to right: {:?}", p);
        points.push(p);
    }

    //print_points(&points);

    let mut rotated_points = points.clone();
    for rot in 0..4 {
        //println!("Rotation : {}", rot);
        let pt1 = coordinates(&rotated_points, 1);
        let pt2 = coordinates(&rotated_points, 2);
        let pt3 = coordinates(&rotated_points, 3);
        let pt_target = coordinates(&rotated_points, target);

        let dx1 = known_points[&1].0 as isize - pt1.0 as isize;
        let dy1 = known_points[&1].1 as isize - pt1.1 as isize;
        let dx2 = known_points[&2].0 as isize - pt2.0 as isize;
        let dy2 = known_points[&2].1 as isize - pt2.1 as isize;
        let dx3 = known_points[&3].0 as isize - pt3.0 as isize;
        let dy3 = known_points[&3].1 as isize - pt3.1 as isize;

        if dx1 == dx2 && dx2 == dx3 && dy1 == dy2 && dy2 == dy3 {
            println!("Found matching rotation: {}", rot);
            print_points(&rotated_points);
            return ((pt_target.0 as isize + dx1) as usize, (pt_target.1 as isize + dy1) as usize);
        }

        // println!(" 1: {:>3?} dx {:>3?} dy {:>3?}", pt1, known_points[&1].0 as isize - pt1.0 as isize, known_points[&1].1 as isize - pt1.1 as isize);
        // println!(" 2: {:>3?} dx {:>3?} dy {:>3?}", pt2, known_points[&2].0 as isize - pt2.0 as isize, known_points[&2].1 as isize - pt2.1 as isize);
        // println!(" 3: {:>3?} dx {:>3?} dy {:>3?}", pt3, known_points[&3].0 as isize - pt3.0 as isize, known_points[&3].1 as isize - pt3.1 as isize);
        // println!(" 2026: {:>3?}", pt2026);
        rotated_points = rotate(&rotated_points);
    }
    rotated_points = flip(&rotated_points);
    for rot in 0..4 {
        //println!("Flipped Rotation : {}", rot);
        let pt1 = coordinates(&rotated_points, 1);
        let pt2 = coordinates(&rotated_points, 2);
        let pt3 = coordinates(&rotated_points, 3);
        let pt_target = coordinates(&rotated_points, target);

        let dx1 = known_points[&1].0 as isize - pt1.0 as isize;
        let dy1 = known_points[&1].1 as isize - pt1.1 as isize;
        let dx2 = known_points[&2].0 as isize - pt2.0 as isize;
        let dy2 = known_points[&2].1 as isize - pt2.1 as isize;
        let dx3 = known_points[&3].0 as isize - pt3.0 as isize;
        let dy3 = known_points[&3].1 as isize - pt3.1 as isize;

        if dx1 == dx2 && dx2 == dx3 && dy1 == dy2 && dy2 == dy3 {
            println!("Found matching flipped rotation: {}", rot);
            print_points(&rotated_points);
            return ((pt_target.0 as isize + dx1) as usize, (pt_target.1 as isize + dy1) as usize);
        }

        // println!(" 1: {:>3?} dx {:>3?} dy {:>3?}", pt1, known_points[&1].0 as isize - pt1.0 as isize, known_points[&1].1 as isize - pt1.1 as isize);
        // println!(" 2: {:>3?} dx {:>3?} dy {:>3?}", pt2, known_points[&2].0 as isize - pt2.0 as isize, known_points[&2].1 as isize - pt2.1 as isize);
        // println!(" 3: {:>3?} dx {:>3?} dy {:>3?}", pt3, known_points[&3].0 as isize - pt3.0 as isize, known_points[&3].1 as isize - pt3.1 as isize);
        // println!(" target: {:>3?} ", pt_target);
        rotated_points = rotate(&rotated_points);
    }
    panic!("Not found.")
}

fn coordinates(grid: &[Vec<usize>], target: usize) -> (usize, usize) {
    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, col) in row.iter().enumerate() {
            if *col == target {
                return (row_idx, col_idx);
            }
        }
    }
    panic!("Target not found in grid");
}

fn print_points(points: &[Vec<usize>]) {
    for row in points {
        for p in row {
            match p {
                1|2|3|2026 => print!("{:>5}", p),
                _ => print!("{:>5}", "*"),
            }
        }
        println!();
    }
}

#[allow(clippy::needless_range_loop)]
fn rotate(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rotated = Vec::new();
    let rows = grid.len();
    let cols = grid[0].len();
    for c in 0..cols {
        let mut new_row = Vec::new();
        for r in (0..rows).rev() {
            new_row.push(grid[r][c]);
        }
        rotated.push(new_row);
    }
    rotated
}

fn flip(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut flipped = Vec::new();
    for row in grid {
        let mut flipped_row = row.clone();
        flipped_row.reverse();
        flipped.push(flipped_row);
    }
    flipped
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str =
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_parse_example() {
        let connections = super::parse_connections(EXAMPLE);
        assert_eq!(connections.get(&1).unwrap(), &BTreeSet::from([4, 3, 6]));
        assert_eq!(connections.get(&2).unwrap(), &BTreeSet::from([5, 9]));
        assert_eq!(connections.get(&3).unwrap(), &BTreeSet::from([1, 8]));
        assert_eq!(connections.get(&4).unwrap(), &BTreeSet::from([1, 9]));
        assert_eq!(connections.get(&5).unwrap(), &BTreeSet::from([7, 6, 2]));
        assert_eq!(connections.get(&6).unwrap(), &BTreeSet::from([9, 1, 5, 8]));
        assert_eq!(connections.get(&7).unwrap(), &BTreeSet::from([8, 5]));
        assert_eq!(connections.get(&8).unwrap(), &BTreeSet::from([7, 6, 3]));
        assert_eq!(connections.get(&9).unwrap(), &BTreeSet::from([6, 2, 4]));
    }

    #[test]
    fn test_find_center_example() {
        let connections = super::parse_connections(EXAMPLE);
        let center = super::find_center(&connections);
        assert_eq!(center, 6);
    }

    #[test]
    fn test_find_coordinates_example() {
        let connections = super::parse_connections(EXAMPLE);
        let mut known_points = BTreeMap::new();
        known_points.insert(1, (11, 20));
        known_points.insert(2, (10, 22));
        known_points.insert(3, (12, 20));
        let target = 7;
        let coordinates = super::find_coordinates(&connections, known_points, target);
        println!("Coordinates: {:?}", coordinates);
        assert_eq!(coordinates, (12, 22));
    }

}