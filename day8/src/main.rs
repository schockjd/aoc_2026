use std::fs;

fn main() {
    let data = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let (seed, start, length) = parse_input(&data);
    println!("Seed: {}, Start: {}, Length: {}", seed, start, length);
    println!("{}", password(&seed, start, length));
    println!(
        "{}",
        extended_password(&seed, 100000000000000 + start, length)
    );
}

fn parse_input(data: &str) -> (String, usize, usize) {
    let lines = data
        .lines()
        .map(|line| line.to_string())
        .collect::<Vec<String>>();
    let seed = lines[0].split(':').nth(1).unwrap().trim();
    let start = lines[1]
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();
    let length = lines[2]
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();
    (seed.to_string(), start, length)
}

fn extend_seed(seed: &str, length: usize) -> String {
    let mut seed = seed.to_string();
    for step in 0.. {
        if seed.len() >= length {
            break;
        }
        let addition = seed[step..step + step + 1].to_string();
        let addition = addition.chars().rev().collect::<String>();
        //println!("Addition: {}", addition);
        seed.push_str(&addition);
    }
    seed
}

fn password(seed: &str, start: usize, length: usize) -> String {
    let extended_seed = extend_seed(seed, start + length);
    extended_seed[start - 1..start + length - 1].to_string()
}

#[allow(dead_code)]
fn print_extend_seed(seed: &str, length: usize) {
    let string = extend_seed(seed, length);

    for (i, _) in string.chars().enumerate() {
        print!("{:<3}", i);
    }
    println!();
    for (i, _) in string.chars().enumerate() {
        if i < seed.len() {
            print!("{:<3}", "");
        } else {
            print!("{:<3}", i - seed.len());
        }
    }
    println!();
    for c in string.chars() {
        print!("{:<3}", c);
    }
    println!();
}

fn inv_triangle(n: usize) -> usize {
    (((8.0 * (n as f64) + 1.0).sqrt() - 1.0) / 2.0).floor() as usize
}

fn triangle(triangle: usize) -> usize {
    triangle * (triangle + 1) / 2
}

fn recursive_triangle(seed: &str, offset: usize) -> char {
    //println!("Entering recursive_triangle with offset: {}", offset);
    //print_extend_seed(seed, triangle(seed.len()+3));

    if offset < triangle(seed.len()) {
        let res = password(seed, offset + seed.len() + 1, 1)
            .chars()
            .next()
            .unwrap();
        //println!("Found result in base case at offset {}: {}", offset + seed.len(), res);
        return res;
    }

    let triangle_index = inv_triangle(offset);
    //println!("triangle_index: {}", triangle_index);
    let current_triangle_start = triangle(triangle_index);
    //let current_triangle_end = triangle(triangle_index + 1);

    let prev_triangle_start = triangle_index - seed.len();

    let prev_triangle_end = prev_triangle_start + triangle_index;

    let offset = prev_triangle_end - (offset - current_triangle_start);
    //println!("Current triangle start: {}, current triangle end: {}, prev triangle start: {}, prev triangle end: {}, new offset: {}", current_triangle_start, current_triangle_end, prev_triangle_start, prev_triangle_end, offset);

    recursive_triangle(seed, offset)
}

fn extended_password(seed: &str, start: usize, length: usize) -> String {
    let mut result = String::new();
    for i in start - 1 - seed.len()..start - 1 - seed.len() + length {
        // Collect each character using recursive_triangle
        result.push(recursive_triangle(seed, i));
    }
    result
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_extend_seed() {
        assert_eq!(
            super::extend_seed("abcde", 68),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }
    #[test]
    fn test_password() {
        assert_eq!(super::password("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn test_extended_password() {
        for start in 20..256 {
            println!("Start: {}", start);
            let password = super::password("abcde", start, 8);
            let extended = super::extended_password("abcde", start, 8);
            println!("Password: {}", password);
            println!("Extended: {}", extended);
            assert_eq!(password, extended);
        }
    }
}
