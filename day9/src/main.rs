use std::{collections::{BTreeMap,BTreeSet}, fs, sync::atomic::AtomicUsize};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let board = parse_board(&data);
    let board = fill_board(&board);
    let cost = cost_board(&board);
    println!("Filled:");
    println!("{}", print_board(&board));
    println!("Cost: {}", cost);
    let loop_filled = fill_loop_board(&board);
    println!("Loop Filled:");
    println!("{}", print_board(&loop_filled));
    let cost = cost_board(&loop_filled);
    println!("Cost: {}", cost);
}

fn parse_board(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

#[allow(dead_code)]
fn print_board(board: &Vec<Vec<char>>) -> String {
    let mut output = String::new();
    for row in board {
        for &cell in row {
            output.push(cell);
        }
        output.push('\n');
    }
    output
}

const PLACEMENTS: [char; 6] = ['-', 'F', '7', 'L', 'J', '|'];
const fn index_of(c: char) -> usize {
    let mut i = 0; 
    while i < PLACEMENTS.len() {
        if PLACEMENTS[i] == c {
            return i;
        }
        i += 1;
    }
    panic!("Character not found in PLACEMENTS");
}

fn legal_placements(board: &Vec<Vec<char>>, row: usize, col: usize) -> Vec<char> {
    let mut set = PLACEMENTS.to_vec();
    // Up
    if row == 0 {
        set[index_of('|')] = '#';
        set[index_of('L')] = '#';
        set[index_of('J')] = '#';
     } else {
        match board[row - 1][col] {
            '-' | 'L' | 'J' | '#' => {
                set[index_of('|')] = '#';
                set[index_of('L')] = '#';
                set[index_of('J')] = '#';
            }
            '|' | 'F' | '7' => {
                set[index_of('-')] = '#';
                set[index_of('F')] = '#';
                set[index_of('7')] = '#';
            }
            _ => (),
        }
    }

    // Down
    if row == board.len() - 1 {
        set[index_of('|')] = '#';
        set[index_of('F')] = '#';
        set[index_of('7')] = '#';
    } else {
        match board[row + 1][col] {
            '-' | 'F' | '7' | '#' => {
                set[index_of('|')] = '#';
                set[index_of('F')] = '#';
                set[index_of('7')] = '#';
            }
            '|' | 'L' | 'J' => {
                set[index_of('-')] = '#';
                set[index_of('L')] = '#';
                set[index_of('J')] = '#';
            }
            _ => (),
        }
    }

    // Left
    if col == 0 {
        set[index_of('-')] = '#';
        set[index_of('7')] = '#';
        set[index_of('J')] = '#';
    } else {
        match board[row][col - 1] {
            '|' | '7' | 'J' | '#' => {
                set[index_of('-')] = '#';
                set[index_of('7')] = '#';
                set[index_of('J')] = '#';
            }
            '-' | 'F' | 'L' => {
                set[index_of('|')] = '#';
                set[index_of('F')] = '#';
                set[index_of('L')] = '#';
            }
            _ => (),
        }
    }

    // Right
    if col == board[0].len() - 1 {
        set[index_of('-')] = '#';
        set[index_of('F')] = '#';
        set[index_of('L')] = '#';
    } else {
        match board[row][col + 1] {
            '|' | 'F' | 'L' | '#' => {
                set[index_of('-')] = '#';
                set[index_of('F')] = '#';
                set[index_of('L')] = '#';
            }
            '-' | '7' | 'J' => {
                set[index_of('|')] = '#';
                set[index_of('7')] = '#';
                set[index_of('J')] = '#';
            }
            _ => (),
        }
    }
    set.iter().filter(|x| **x != '#').copied().collect()
}


fn fill_board(board: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut board = board.clone();

    loop {
        let mut changed = false;
        for row in 0..board.len() {
            for col in 0..board[row].len() {
                if board[row][col] == '.' {
                    let set = legal_placements(&board, row, col);
                    if set.len() == 1 {
                        board[row][col] = set[0];
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }
    board
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    connection: char,
    wire: BTreeSet<usize>,
}

fn point_board_from(board: &Vec<Vec<char>>) -> Vec<Vec<Point>> {
    let mut point_board = Vec::new();
    for row in 0..board.len() {
        let mut point_row = Vec::new();
        for col in 0..board[row].len() {
            point_row.push(Point {
                connection: board[row][col],
                wire: BTreeSet::new(),
            });
        }
        point_board.push(point_row);
    }
    color_board(&mut point_board);
    point_board
}

fn color_board(point_board: &mut Vec<Vec<Point>>) {
    let mut wire_id = 0;
    for row in 0..point_board.len() {
        for col in 0..point_board[row].len() {
           if matches!(point_board[row][col].connection, '.' | '#') {
               continue;
           }
           if point_board[row][col].wire.is_empty() {
                let connections = connected_wires(point_board, (row, col));
                if connections.is_empty() {
                    point_board[row][col].wire.insert(wire_id);
                    wire_id += 1;
                } else {
                    if connections.len() == 1 {
                        point_board[row][col].wire.insert(connections[0]);
                    } else {
                        point_board[row][col].wire.insert(connections[0]);
                        for row in point_board.iter_mut() {
                            for cell in row.iter_mut() {
                                if !cell.wire.is_empty() && connections[1..].iter().any(|c| cell.wire.contains(c)) {
                                    cell.wire.remove(&connections[1]);
                                    cell.wire.insert(connections[0]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn neighbors(board: &Vec<Vec<Point>>, pos: (usize, usize)) -> Vec<(usize, usize)> {
    let connections = match board[pos.0][pos.1].connection {
        '.' | '#' => Vec::new(),
        '|' => vec![(-1, 0), (1, 0)],
        '-' => vec![(0, -1), (0, 1)],
        'F' => vec![(1, 0), (0, 1)],
        '7' => vec![(1, 0), (0, -1)],
        'J' => vec![(-1, 0), (0, -1)],
        'L' => vec![(-1, 0), (0, 1)],
        _ => Vec::new(),
    };
    let mut result = Vec::new();
    for (dr, dc) in connections {
        let nr = pos.0 as isize + dr;
        let nc = pos.1 as isize + dc;
        if nr >= 0 && nc >= 0 {
            let nr = nr as usize;
            let nc = nc as usize;
            if nr < board.len() && nc < board[nr].len() {
                result.push((nr, nc));
            }
        }
    }
    result
}

fn connected_wires(point_board: &mut Vec<Vec<Point>>, point: (usize, usize)) -> Vec<usize> {
    let mut connected = Vec::new();
    for neighbor in neighbors(point_board, point) {
        for &wire in &point_board[neighbor.0][neighbor.1].wire {
            connected.push(wire);
        }
    }
    connected
}

#[allow(dead_code)]
fn print_wires(board: &Vec<Vec<Point>>) -> String{
    let max_wire = board.iter().flat_map(|row| row.iter().flat_map(|cell| cell.wire.iter())).max().cloned().unwrap_or(0);
    let max_wire_len = max_wire.to_string().len();
    let mut output = String::new();
    for (row_idx, row) in board.iter().enumerate() {
        for cell in row {
            if cell.wire.is_empty() {
                output+= &format!("{:<width$}", ".", width = max_wire_len);
            } else {
                if cell.wire.len() > 1 {
                    output+= &format!("{:<width$}", "*", width = max_wire_len);
                } else {
                    output+= &format!("{:<width$}", cell.wire.first().unwrap(), width = max_wire_len);
                }
            }
        }
        if row_idx != board.len() - 1 {
            output.push('\n');
        }
    }
    output
}

static FEWEST_HOLES: AtomicUsize = AtomicUsize::new(usize::MAX);
static ITERATIONS: AtomicUsize = AtomicUsize::new(0);
#[inline(never)]
fn print_fewest_holes(current: usize) {
    println!("Fewest holes: {} (current: {}) after {}", FEWEST_HOLES.load(std::sync::atomic::Ordering::Relaxed), current, ITERATIONS.load(std::sync::atomic::Ordering::Relaxed));
}

fn recurse_wired_board(board: &mut Vec<Vec<char>>, point_board: &mut Vec<Vec<Point>>, mut holes: Vec<(usize, usize)>) -> Option<Vec<Vec<Point>>> {
    let next = holes.pop().unwrap();
    if holes.len() < FEWEST_HOLES.load(std::sync::atomic::Ordering::Relaxed) {
        FEWEST_HOLES.store(holes.len(), std::sync::atomic::Ordering::Relaxed);
        print_fewest_holes(holes.len());
    }
    ITERATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if ITERATIONS.load(std::sync::atomic::Ordering::Relaxed) % 1000 == 0 {
        print_fewest_holes(holes.len());
    }
    let placements = legal_placements(board, next.0, next.1);
    // println!("\nNext hole: {:?} ({}) left", next, holes.len());
    // println!("Legal placements: {:?}", placements);
    // println!("Current board state:\n{}", print_board(board));
    // println!("Current point board state:\n{}", print_wires(point_board));
    for placement in placements {
        //println!("Trying placement: {}", placement);
        let prev = point_board[next.0][next.1].clone();
        point_board[next.0][next.1].connection = placement;
        board[next.0][next.1] = placement;

        let neighbors: Vec<(usize, usize)> = neighbors(point_board, next).iter()
            .copied()
            .filter(|&(r, c)| 
                !matches!(point_board[r][c].connection, '.' | '#')
            ).collect();
    
        // let next_wire = point_board.iter()
        //     .flat_map(|row| 
        //         row.iter().flat_map(|cell| 
        //             cell.wire.iter()
        //         )
        //     ).max().cloned().unwrap_or(0) + 1;
        let next_wire = 100000 - holes.len();

        match neighbors.len() {
            0 => {
                // No neighbors, create a new wire
                //println!("No neighbors, creating a new wire: {}", next_wire);
                point_board[next.0][next.1].wire.insert(next_wire);
            },
            1 => {
                //println!("One neighbor, continuing with its wire set");
                // One neighbor with a connection, continue with placement using the neighbor's wire set
                point_board[next.0][next.1].wire = point_board[neighbors[0].0][neighbors[0].1].wire.clone();
            },
            2 => {
                //println!("Two neighbors, attempting to join their wire sets");
                // More than one neighbor with a connection, joining two sets. 
                // this is allowed if the sets are disjoint, or if this is the final hole.
                if point_board[neighbors[0].0][neighbors[0].1].wire.is_disjoint(&point_board[neighbors[1].0][neighbors[1].1].wire) || holes.is_empty(){
                    //println!("Neighbors have disjoint wire sets, creating new wire: {}", next_wire);
                    let mut union = point_board[neighbors[0].0][neighbors[0].1].wire.clone();
                    union.extend(&point_board[neighbors[1].0][neighbors[1].1].wire);
                    
                    for row in point_board.iter_mut() {
                        for cell in row.iter_mut() {
                            if !cell.wire.is_disjoint(&union) {
                                cell.wire.insert(next_wire);
                            }
                        }
                    }
                    point_board[next.0][next.1].wire.insert(next_wire);
                    if holes.is_empty() {
                        //println!("Final hole makes a ring.");
                        return Some(point_board.clone());
                    }
                } else {
                    //println!("Neighbors have overlapping wire sets and there are multiple holes left. Skipping placement");
                    board[next.0][next.1] = '.';
                    point_board[next.0][next.1] = prev;
                    continue;
                } 
            }
            _ => {
                panic!("too many neighbors");
            }
        }
        
        //println!("Recursing with next hole: {:?}", holes.last());
        if let Some(result) = recurse_wired_board(board, point_board, holes.clone()) {
            return Some(result);
        }
       
        board[next.0][next.1] = '.';
        point_board[next.0][next.1] = prev;

        for row in point_board.iter_mut() {
            for cell in row.iter_mut() {
                cell.wire.remove(&next_wire);
            }
        }

        //println!("Going to next placement {:?} ({} holes left)", next, holes.len());
        //println!("Current board state:\n{}", print_board(board));
    }

    //println!("Backtracking from hole: {:?}", next);
    holes.push(next);
    None
}


fn fill_loop_board(board: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut board = board.clone();
    let mut point_board = point_board_from(&board);

    let mut holes = Vec::new(); 
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            if board[row][col] == '.' {
                holes.push((row, col));
            }
        }
    }
    holes.reverse();
    let filled_point_board = recurse_wired_board(&mut board, &mut point_board, holes).unwrap();
    filled_point_board.iter()
        .map(|row| 
            row.iter().map(|cell| 
                cell.connection.clone()
            ).collect::<Vec<_>>()
        ).collect::<Vec<_>>()
}

fn cost_board(board: &Vec<Vec<char>>) -> usize {
    let cost= BTreeMap::from([
        ('|', 2),
        ('-', 3),
        ('F', 5),
        ('7', 7),
        ('L', 11),
        ('J', 13),
    ]);

    let mut total_cost = 0;
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            let factor = 1 + row + col*1000;
            if let Some(cost) = cost.get(&board[row][col]) {
                total_cost += cost * factor;
            }
        }
    }

    total_cost
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "\
F..#..
......
F...F.
L..7..
......
...#..";

    const FILLED1: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

const WIRED1: &str = "\
000.11
0.....
2..34.
2..5..
6.....
666.77";

    const LOOP_FILLED1: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

    const EXAMPLE2: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const FILLED2: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    const WIRED2: &str = "\
0 0 1 1 . . . . . 2 
0 0 1 6 . . 4 5 . . 
. . 1 6 6 6 4 4 . . 
. . . 6 6 7 7 . . 8 
9 . . 10. 7 . . 1111
16. . 101313. 111111
161616. 13. . 111111
16161616. . . 111111
16161616. . 17171717
16161616171717171717";

    const LOOP_FILLED2: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    const EXAMPLE3: &str = "\
F-7
|#|
L-J";

    #[test]
    fn test_parse() {
        let board = parse_board(EXAMPLE1);
        assert_eq!(board.len(), 6);
        assert_eq!(board[0].len(), 6);
        assert_eq!(board[0][0], 'F');
        assert_eq!(board[0][1], '.');
        assert_eq!(board[0][2], '.');
        assert_eq!(board[0][3], '#');
        assert_eq!(board[1][0], '.');
        assert_eq!(board[2][0], 'F');
        assert_eq!(board[2][4], 'F');
        assert_eq!(board[3][0], 'L');
        assert_eq!(board[3][3], '7');
        assert_eq!(board[5][3], '#');
    }

    #[test]
    fn test_fill_board() {
        let board = parse_board(EXAMPLE1);
        let filled = fill_board(&board);
        let expected = parse_board(FILLED1);
        println!("Filled:");
        println!("{}", print_board(&filled) );
        println!("Expected:");
        println!("{}", print_board(&expected));
        assert_eq!(filled, expected);

        let board2 = parse_board(EXAMPLE2);
        let filled2 = fill_board(&board2);
        let expected2 = parse_board(FILLED2);
        println!("Filled2:");
        println!("{}", print_board(&filled2));
        println!("Expected2:");
        println!("{}", print_board(&expected2));
        assert_eq!(filled2, expected2);
    }

    #[test]
    fn test_cost_board() {
        let board = parse_board(FILLED1);
        let cost = cost_board(&board);
        println!("Cost: {}", cost);
        assert_eq!(cost, 290521);

        let board2 = parse_board(FILLED2);
        let cost2 = cost_board(&board2);
        println!("Cost2: {}", cost2);
        assert_eq!(cost2, 1853455);

        let board3 = parse_board(EXAMPLE3);
        let cost3 = cost_board(&board3);
        println!("Cost3: {}", cost3);
        assert_eq!(cost3, 50104);
    }

    #[test]
    fn test_point_board() {
        let board = parse_board(FILLED1);
        let point_board = point_board_from(&board);
        for row in 0..point_board.len() {
            for col in 0..point_board[row].len() {
                println!("Point ({}, {}): {:?}", row, col, point_board[row][col]);
            }
        }
        println!();
        println!("{}", print_board(&board));
        println!();
        println!("{}", print_wires(&point_board));
        assert_eq!(print_wires(&point_board), WIRED1);
        
        let board = parse_board(FILLED2);
        let point_board = point_board_from(&board);
        for row in 0..point_board.len() {
            for col in 0..point_board[row].len() {
                println!("Point ({}, {}): {:?}", row, col, point_board[row][col]);
            }
        }
        println!();
        println!("{}", print_board(&board));
        println!();
        println!("{}", print_wires(&point_board));
        assert_eq!(print_wires(&point_board), WIRED2);
    }
    
    #[test] 
    fn test_fill_loop_board() {
        let board = parse_board(FILLED1);
        let loop_filled = fill_loop_board(&board);
        println!("Loop Filled:");
        println!("{}", print_board(&loop_filled));
        let expected = parse_board(LOOP_FILLED1);
        println!("Expected:");
        println!("{}", print_board(&expected));
        assert_eq!(loop_filled, expected);


        let board = parse_board(FILLED2);
        let loop_filled = fill_loop_board(&board);
        println!("Loop Filled:");
        println!("{}", print_board(&loop_filled));
        let expected = parse_board(LOOP_FILLED2);
        println!("Expected:");
        println!("{}", print_board(&expected));
        assert_eq!(loop_filled, expected);

    }
}
