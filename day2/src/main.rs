

use std::fs;
fn main() {
    let data = fs::read_to_string("input.txt").expect("Failed to read file");
    println!("Count path for input data: {}", count_path(&data));
    println!("Longest path for input data: {}", longest_path(&data));
}

fn delta(x: usize, prev: usize) -> usize {
    match (x as isize - prev as isize).rem_euclid(6) {
        0 => 6,
        delta => delta as usize
    }
}

fn program_to_int(program: &str) -> Vec<usize> {
    program.chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }).collect::<Vec<usize>>()
}

fn count_path(program: &str) -> usize {
    let program = program_to_int(program);

    program.iter().fold((0, 0), |(acc, prev), &x| {
        let delta = delta(x, prev);
        //println!("delta for {}: {}", x, delta);
        (acc + delta, x)
    }).0
}

fn longest_path(program: &str) -> usize {
    let program = program_to_int(program);
    let mut options = [0;6];
    for &x in &program {
       options[x] += 1;
    }

    let mut path_len = 0;
    let mut spot = 0;
    for _ in 0..program.len() {
        let mut best_next_spot = options.iter().position(|&count| count > 0).unwrap();
        for (option, &mut count) in options.iter_mut().enumerate() {
            if count == 0 {
                continue;
            }
            if delta(option, spot) > delta(best_next_spot, spot) {
                best_next_spot = option;
            }
        }
        //println!("Current spot: {}, Best next spot: {}", spot, best_next_spot);
        path_len += delta(best_next_spot, spot);
        spot = best_next_spot;
        options[spot] -= 1;
    }

    path_len
}

#[cfg(test)]
mod test {
    #[test]
    fn test_count_path() {
        assert_eq!(super::count_path("obbvb"), 16);
        assert_eq!(super::count_path("roygbv"), 11);
        assert_eq!(super::count_path("vbgyor"), 30);
        assert_eq!(super::count_path("vvvvvv"), 35);
    }

    #[test]
    fn test_longest_path() {
        assert_eq!(super::longest_path("vrvbvg"), 33);
        assert_eq!(super::longest_path("groovyyoyo"), 55);
        assert_eq!(super::longest_path("roygbvroygbvroygbv"), 103);
    }
}