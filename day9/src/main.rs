use std::{fs, sync::atomic::{AtomicUsize, Ordering}};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let board = parse_board(&data);
    let board = fill_board(&board);
    print_board(&board);
    let spaces = count_spaces(&board);
    println!("Spaces: {}", spaces);
    let cost = cost_board(&board);
    println!("Cost: {}", cost);
    let mut max_connected_holds = 0;
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            if board[row][col] == '.' {
                let connected_holes = find_connected_holes(&board, (row, col));
                if connected_holes.len() > max_connected_holds {
                    max_connected_holds = connected_holes.len();
                }
            }
        }
    }
    println!("Max connected holes: {}", max_connected_holds);
    let loop_fill = loop_fill_board(&board);
    let cost = cost_board(&loop_fill);
    println!("Loop Fill Cost: {}", cost);
}

fn parse_board(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

#[allow(dead_code)]
fn print_board(board: &Vec<Vec<char>>) {
    for row in board {
        for &cell in row {
            print!("{}", cell);
        }
        println!();
    }
}

fn count_spaces(board: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for row in board {
        for &cell in row {
            if cell == '.' {
                count += 1;
            }
        }
    }
    count
}

const ELEMENTS: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];
fn index_of(element: char) -> usize {
    ELEMENTS.iter().position(|&e| e == element).unwrap()
}

fn legal_placements(board: &Vec<Vec<char>>, row: usize, col: usize) -> Vec<char> {
    let mut set = ELEMENTS.to_vec();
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
    set.iter().filter(|&&c| c != '#').copied().collect()
}

fn fill_board(board: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut board = board.clone();

    loop {
        let mut changed = false;
        for row in 0..board.len() {
            for col in 0..board[row].len() {
                let set = legal_placements(&board, row, col);
                if set.len() == 1 {
                    if board[row][col] == '.' {
                        board[row][col] = *set.iter().next().unwrap();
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

fn cost_for(element: char) -> usize {
    match element {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn cost_board(board: &Vec<Vec<char>>) -> usize {

    let mut total_cost = 0;
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            let factor = 1 + row + col * 1000;
            total_cost += cost_for(board[row][col]) * factor;
        }
    }

    total_cost
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right
}

fn next_position(from: Direction, element: char) -> (isize, isize, Direction) {
    match (from, element) {
        (Direction::Up, '|') => (1, 0, Direction::Up),
        (Direction::Down, '|') => (-1, 0, Direction::Down),
        (Direction::Left, '-') => (0, 1, Direction::Left),
        (Direction::Right, '-') => (0, -1, Direction::Right),
        (Direction::Down, 'F') => (0, 1, Direction::Left),
        (Direction::Right, 'F') => (1, 0, Direction::Up),
        (Direction::Down, '7') => (0, -1, Direction::Right),
        (Direction::Left, '7') => (1, 0, Direction::Up),
        (Direction::Up, 'L') => (0, 1, Direction::Left),
        (Direction::Right, 'L') => (-1, 0, Direction::Down),
        (Direction::Up, 'J') => (0, -1, Direction::Right),
        (Direction::Left, 'J') => (-1, 0, Direction::Down),
        _ => panic!("Invalid direction-element combination: {:?} {:?}", from, element)
    }
}

static LEAST_SPACES: AtomicUsize = AtomicUsize::new(usize::MAX);
#[inline(never)]
fn print_spaces(spaces: usize) {
    println!("Spaces: {}", spaces);
}

fn find_connected_holes(board: &Vec<Vec<char>>, start: (usize, usize)) -> Vec<(usize, usize)> {
    let mut connected = Vec::new();
    let mut stack = vec![start];
    while let Some((row, col)) = stack.pop() {
        if board[row][col] == '.' && !connected.contains(&(row, col)) {
            connected.push((row, col));
            if row > 0 {
                stack.push((row - 1, col));
            }
            if row + 1 < board.len() {
                stack.push((row + 1, col));
            }
            if col > 0 {
                stack.push((row, col - 1));
            }
            if col + 1 < board[row].len() {
                stack.push((row, col + 1));
            }
        }
    }
    connected
}

fn recursive_fill(board: &mut Vec<Vec<char>>, start: (usize, usize), current: (usize, usize), dir: Direction) -> Option<Vec<Vec<char>>> {
    //println!("Recursive fill called at position: {:?} with direction: {:?}", current, dir);
    //println!("Current board state:");
    //print_board(board);

    let mut current = current;
    let mut dir = dir;
    let mut next;
    loop {
        let (drow, dcol, new_dir) = next_position(dir, board[current.0][current.1]);
        //input is such that we should always be able to move to the next without checking bounds.
        next = ((current.0 as isize + drow) as usize, (current.1 as isize + dcol) as usize);
        dir = new_dir;

        //println!("Next position: {:?} with new direction: {:?}", next, new_dir);
        //base case - we found a loop
        if next == start {
            // if all the spaces are filled, then the loop fills the board.
            let spaces = count_spaces(board);
            if spaces == 0 {
                return Some(board.clone());
            } else {
                if spaces < LEAST_SPACES.load(Ordering::Relaxed) {
                    LEAST_SPACES.store(spaces, Ordering::Relaxed);
                    print_spaces(spaces);
                }
                return None;
            }
        }

        if board[next.0][next.1] == '.' {
            break;
        }
        // simple iterative case - next placement is not a hole.
        current = next;
    }

    let connected_holes = find_connected_holes(board, next);

    // tricky recursive case - the next position is a hole.
    for placement in legal_placements(board, next.0, next.1) {
        board[next.0][next.1] = placement;

        if connected_holes.iter().any(|&(row, col)| legal_placements(board, row, col).is_empty()) {
            board[next.0][next.1] = '.';
            continue;
        }

        if let Some(result) = recursive_fill(board, start, next, dir) {
            return Some(result);
        }
        board[next.0][next.1] = '.';
    }

    // if no placement works, return None
    None
}

fn loop_fill_board(board: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut board = board.clone();
    for row in 0..board.len() {
        for col in 0..board[0].len() {
            if board[row][col] != '.' && board[row][col] != '#' {
                println!("Starting recursive fill at position: {:?}", (row, col));
                let start = (row, col);

                // choose a start direction based on the piece at the starting position
                let dir = match board[row][col] {
                    'F' | 'L' | '-' => Direction::Right,
                    '7' | 'J' => Direction::Left,
                    '|' => Direction::Up,
                    _ => unreachable!(),
                };

                println!("Chosen start direction: {:?}", dir);

                let (drow, dcol, new_dir) = next_position(dir, board[row][col]);
                let next = ((row as isize + drow) as usize, (col as isize + dcol) as usize);

                if let Some(result) = recursive_fill(&mut board, start, next, new_dir) {
                    return result;
                }
            }
        }
    }
    board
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
        print_board(&filled);
        println!("Expected:");
        print_board(&expected);
        assert_eq!(filled, expected);

        let board2 = parse_board(EXAMPLE2);
        let filled2 = fill_board(&board2);
        let expected2 = parse_board(FILLED2);
        println!("Filled2:");
        print_board(&filled2);
        println!("Expected2:");
        print_board(&expected2);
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
    fn test_loop_fill_board() {
        let board = parse_board(EXAMPLE1);
        let board = fill_board(&board);
        println!("Filled:");
        print_board(&board);
        let loop_filled = loop_fill_board(&board);
        print_board(&loop_filled);
        let expected = parse_board(LOOP_FILLED1);
        println!("Expected:");
        print_board(&expected);
        assert_eq!(loop_filled, expected);

        let board = parse_board(EXAMPLE2);
        let board = fill_board(&board);
        println!("Filled2:");
        print_board(&board);
        let loop_filled2 = loop_fill_board(&board);
        print_board(&loop_filled2);
        let expected2 = parse_board(LOOP_FILLED2);
        println!("Expected2:");
        print_board(&expected2);
        assert_eq!(loop_filled2, expected2);
    }
}
