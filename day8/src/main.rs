use core::net;
use std::{arch::naked_asm, cmp::min, fs, ops::Range, result};

fn main() {
    let data = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let (seed, start, length) = parse_input(&data);
    println!("Seed: {}, Start: {}, Length: {}", seed, start, length);
    println!("{}", password(&seed, start, length));
    println!("{}", extended_password(&seed, 100000000000000+start, length));
}

fn parse_input(data: &str) -> (String, usize, usize) {
    let lines = data.lines().map(|line| line.to_string()).collect::<Vec<String>>();
    let seed = lines[0].split(':').nth(1).unwrap().trim();
    let start = lines[1].split(':').nth(1).unwrap().trim().parse::<usize>().unwrap();
    let length = lines[2].split(':').nth(1).unwrap().trim().parse::<usize>().unwrap();
    (seed.to_string(), start, length)
}

fn extend_seed(seed: &str, length: usize) -> String {
    let mut seed = seed.to_string();
    for step in 0.. {
        if seed.len() >= length {
            break;
        }
        let addition = seed[step..step+step+1].to_string();
        let addition = addition.chars().rev().collect::<String>();
        //println!("Addition: {}", addition);
        seed.push_str(&addition);
    }
    seed
}

fn password(seed: &str, start: usize, length: usize) -> String {
    let extended_seed = extend_seed(seed, start+length);
    extended_seed[start-1..start+length-1].to_string()
}

fn print_extend_seed(seed: &str, length: usize) {
    let string = extend_seed(seed, length);

    for (i, _ ) in string.chars().enumerate() {
        print!("{:<3}", i);
    }
    println!();
    for (i, _ ) in string.chars().enumerate() {
        if i < seed.len() {
            print!("{:<3}", "");
        } else {
            print!("{:<3}", i - seed.len());
        }
    }
    println!();
    for (_, c) in string.chars().enumerate() {
        print!("{:<3}", c);
    }
    println!();
}

// fn recursive_triangle(seed: &str, range: Range<usize>, depth: usize) -> String {
//     println!("recursive_triangle called with range: {:?}", range);
//     print_extend_seed(seed, range.end);
//     if depth > 5 {
//         panic!("Maximum recursion depth exceeded");
//     }
//     //base case: if the requested range overlaps the seed, return it directly
//     if range.start < seed.len() + range.len() {
//         let result = password(seed, range.start+1, range.end - range.start);
//         println!("base case: {:?} range = {:?}", range, result);
//         return result;
//     }

//     let range = range.start - seed.len()..range.end - seed.len();
//     println!("recursive case: adjusted range {:?}", range);

//     let x = range.start as f64;
//     let current_triangle_n = ((8.0*x + 1.0).sqrt() - 1.0) / 2.0;
//     println!("current_triangle_n: {}", current_triangle_n);
//     let current_triangle_base = (current_triangle_n.floor() as usize) * ((current_triangle_n.floor() as usize) + 1) / 2;
//     let current_triangle_end = (current_triangle_n.floor() as usize + 1) * ((current_triangle_n.floor() as usize + 1) + 1) / 2;

//     let current_triangle_range = current_triangle_base..current_triangle_end;
//     println!("current_triangle_range: {:?}", current_triangle_range);

//     if current_triangle_range.contains(&(range.start))  && current_triangle_range.contains(&(range.end - 1)) {
//         let next_range = range.start - current_triangle_base..range.end - current_triangle_base;
//         let next_range = next_range.start + seed.len()..next_range.end + seed.len();
//         println!("current range is within the current triangle, recursing with {:?}", next_range);
//         recursive_triangle(seed, next_range, depth + 1).chars().rev().collect::<String>()
//     } else {
//         let next_range_a = range.start..current_triangle_range.end;
//         let next_range_b = current_triangle_range.end..range.end;
//         println!("current range is not within the current triangle, splitting into a: {:?}, b: {:?} (before adjust)", next_range_a, next_range_b);
//         let next_range_a = next_range_a.start - seed.len()..next_range_a.end - seed.len();
//         let next_range_b = next_range_b.start - seed.len()..next_range_b.end - seed.len();
//         println!("current range is not within the current triangle, splitting into a: {:?}, b: {:?} (after adjust)", next_range_a, next_range_b);
//         let a = recursive_triangle(seed, next_range_a, depth + 1).chars().rev().collect::<String>();
//         let b = recursive_triangle(seed, next_range_b, depth + 1).chars().rev().collect::<String>();
//         return format!("{}{}", a, b);
//     }
// }

fn recursive_triangle(base_cases: &[String], range: Range<usize>) -> String {
    let triangle = (((8.0*(range.start as f64) + 1.0).sqrt() - 1.0) / 2.0).floor() as usize;
    println!("Entering recursive_triangle with triangle: {}, range: {:?}", triangle, range);
    if triangle < base_cases.len() {
        let result = base_cases[triangle].clone();
        println!("Base case hit for triangle {}, returning result: {}", triangle, result);
        return result;
    }

    let mut x = range.start;
    let mut strings: Vec<String> = Vec::new();
    loop {
        if x >= range.end {
            break;
        }
        let next_triangle = (((8.0*(x as f64) + 1.0).sqrt() - 1.0) / 2.0).floor() as usize;
        let next_range_start =  next_triangle + next_triangle - x;
        let next_range_end = min(next_triangle + next_triangle, range.end);
        strings.push(recursive_triangle(base_cases,next_range_start..next_range_end));
        x = next_range_end;
    }
    strings.into_iter().fold(String::new(), |acc, s| acc + s.chars().rev().collect::<String>().as_str())
}

fn base_cases(seed: &str) -> Vec<String> {
    let mut cases = Vec::new();
    let mut seed = seed.to_string();

    for step in 0..seed.len() {
        let addition = seed[step..step+step+1].to_string();
        let addition = addition.chars().rev().collect::<String>();
        //println!("Addition: {}", addition);
        seed.push_str(&addition);
        cases.push(addition);
    }

    cases
}

fn extended_password(seed: &str, start: usize, length: usize) -> String {
   return recursive_triangle(&base_cases(seed), Range { start: start-1, end:start-1+length})
}

#[cfg(test)]
mod tests {


    #[test]
    fn test_extend_seed() {
        assert_eq!(super::extend_seed("abcde", 68), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc");
    }
    #[test]
    fn test_password() {
        assert_eq!(super::password("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn test_extended_password() {
        for start in 14..15 {
            println!("Start: {}", start);
            let password = super::password("abcde", start, 8);
            let extended = super::extended_password("abcde", start, 8);
            println!("Password: {}", password);
            println!("Extended: {}", extended);
            assert_eq!(extended, password);
        }
    }
}