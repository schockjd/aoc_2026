use std::fs;

fn main() {
    let data = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let mut sum = 0;
    for line in data.lines() {
        let c = cost(line);
        //println!("Cost for {}: {}", line, c);
        sum += c;
    }
    println!("Total cost: {}", sum);
}

const CHARS: &[char] = &['r', 'g', 'b', 'o', 'v', 'y'];

fn check_tiled(tile: &str, code: &str) -> bool {
    if tile.is_empty() { return false }
    if tile == code { return true }


    let tile_chars: Vec<char> = tile.chars().collect();
    for (index, c) in code.chars().enumerate() {
        if c == '?' {
            continue;
        }
        if tile_chars[index % tile_chars.len()] != c {
            return false;
        }
    }
    true
}

fn recurse_cost(tile: &str, code: &str, required_chars: &[&char]) -> Option<usize> {
    // base case
    if tile.len() > code.len() {
        return None;
    }

    //println!("recurse_cost(tile: {}, code: {})\n", tile, code);

    // base case
    if check_tiled(tile, code) {
        //println!("found: {}", tile);
        return Some(tile.len());
    }

    let mut costs = Vec::new();

    let mut new_tile = tile.to_string();
    for c in required_chars {
        new_tile.push(**c);
        if let Some(cost) = recurse_cost(&new_tile, code, required_chars) {
            costs.push(cost);
        }
        new_tile.pop();
    }
    costs.iter().min().cloned()
}

fn cost(code: &str) -> usize {
    let valid_chars = CHARS.iter().filter(|&&c| code.contains(c)).collect::<Vec<&char>>();
    if valid_chars.is_empty() {
        return 1;
    }
    match recurse_cost("", code, &valid_chars) {
        Some(cost) => cost,
        None => panic!("Failed to calculate cost for code: {}", code),
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn test_cost() {
        assert_eq!(super::cost("rgbrgbrgbr"), 3);
        assert_eq!(super::cost("?rv"), 2);
        assert_eq!(super::cost("o??v???y"), 5);
        assert_eq!(super::cost("??bg?v??"), 4);
        assert_eq!(super::cost("??b?????"), 1);
        assert_eq!(super::cost("???"), 1);
        assert_eq!(super::cost("yg"), 2);
        assert_eq!(super::cost("o?v??"), 3);
        assert_eq!(super::cost("yg??b"), 5);
    }
}