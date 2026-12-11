use std::{collections::{BTreeMap,BTreeSet}, fs};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let board = parse_board(&data);
    let board = fill_board(&board);
    let cost = cost_board(&board);
    println!("Cost: {}", cost);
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

}