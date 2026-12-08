use std::{fs, ops::Range};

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

fn previous_triangle_offset(Range { start, end }: Range<usize>) -> Range<usize> {
    let x = start as f64;
    let current_triangle_n = ((8.0*x + 1.0).sqrt() - 1.0) / 2.0;
    println!("Current triangle n: {}", current_triangle_n);
    let current_triangle_base = (current_triangle_n.floor() as usize) * ((current_triangle_n.floor() as usize) + 1) / 2;
    println!("Current triangle base: {}", current_triangle_base);
    let triangle_end_offset = end - current_triangle_base;
    println!("Triangle end offset: {}", triangle_end_offset);

    let next_triangle_offset = current_triangle_n as usize + triangle_end_offset;
    println!("Next triangle offset: {}", next_triangle_offset);

    next_triangle_offset..(next_triangle_offset + (end - start))
}

fn extended_password(seed: &str, start: usize, length: usize) -> String {
    let base_extended_seed = extend_seed(seed, seed.len() + length*2);
    println!("Base extended seed({}): {}", base_extended_seed.len(),base_extended_seed);
    let mut range = start..start+length;
    println!("Initial range: {}..{}", range.start, range.end);
    let mut iteration = 0;
    while range.end > base_extended_seed.len() {
        iteration += 1;
        println!("Iteration {}: range before: {}..{}", iteration, range.start, range.end);
        range = previous_triangle_offset(range);
        println!("Iteration {}: range after: {}..{}", iteration, range.start, range.end);
    }
    println!("Final range: {}..{}", range.start, range.end);
    password(seed, range.start, range.end - range.start)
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
        for start in 1..256 {
            println!("Start: {}", start);
            println!("Password: {}", super::password("abcde", start, 8));
            println!("Extended: {}", super::extended_password("abcde", start, 8));
            assert_eq!(super::extended_password("abcde", start, 8), super::password("abcde", start, 8));
        }
    }
}