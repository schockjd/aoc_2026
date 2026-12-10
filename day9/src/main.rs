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

fn fill_board(board: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut board = board.clone();

    loop {
        let mut changed = false;
        for row in 0..board.len() {
            for col in 0..board[row].len() {
                let mut set = BTreeSet::from(['|', '-', 'F', '7', 'L', 'J']);
                // Up
                if row == 0 {
                    set.remove(&'|');
                    set.remove(&'L');
                    set.remove(&'J');
                } else {
                    match board[row - 1][col] {
                        '-' | 'L' | 'J' | '#'=> {
                            set.remove(&'|');
                            set.remove(&'L');
                            set.remove(&'J');
                        },
                        '|' | 'F' | '7' => {
                            set.remove(&'-');
                            set.remove(&'F');
                            set.remove(&'7');
                        }
                        _ => ()
                    }
                }

                // Down
                if row == board.len() - 1 {
                    set.remove(&'|');
                    set.remove(&'F');
                    set.remove(&'7');
                } else {
                    match board[row + 1][col] {
                        '-' | 'F' | '7' | '#'=> {
                            set.remove(&'|');
                            set.remove(&'F');
                            set.remove(&'7');
                        },
                        '|' | 'L' | 'J' => {
                            set.remove(&'-');
                            set.remove(&'L');
                            set.remove(&'J');
                        },
                        _ => ()
                    }
                }

                // Left
                if col == 0 {
                    set.remove(&'-');
                    set.remove(&'7');
                    set.remove(&'J');
                } else {
                    match board[row][col - 1] {
                        '|' | '7' | 'J' | '#' => {
                            set.remove(&'-');
                            set.remove(&'7');
                            set.remove(&'J');
                        },
                        '-' | 'F' | 'L' => {
                            set.remove(&'|');
                            set.remove(&'F');
                            set.remove(&'L');
                        },
                        _ => ()
                    }
                }

                // Right
                if col == board[0].len() - 1 {
                    set.remove(&'-');
                    set.remove(&'F');
                    set.remove(&'L');
                } else {
                    match board[row][col + 1] {
                        '|' | 'F' | 'L' | '#'=> {
                            set.remove(&'-');
                            set.remove(&'F');
                            set.remove(&'L');
                        },
                        '-' | '7' | 'J' => {
                            set.remove(&'|');
                            set.remove(&'7');
                            set.remove(&'J');
                        },
                        _ => ()
                    }
                }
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