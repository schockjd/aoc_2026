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

    let mut big_bar = data.clone();
    big_bar.retain(|c| c != '\n');
    println!("Big bar cost: {}", cost(&big_bar));
}

fn check_tiled(tile: &str, code: &str) -> bool {
    if tile.is_empty() {
        return false;
    }
    if tile == code {
        return true;
    }

    let mut tile_chars: Vec<char> = tile.chars().collect();
    for (index, c) in code.chars().enumerate() {
        if c == '?' {
            continue;
        }

        let tile_idx = index % tile_chars.len();
        if tile_chars[tile_idx] == '?' {
            tile_chars[tile_idx] = c;
            continue;
        }

        if tile_chars[tile_idx] != c {
            return false;
        }
    }
    true
}

fn cost(code: &str) -> usize {
    for s in 0..=code.len() {
        let tile = &code[0..s];
        if check_tiled(tile, code) {
            return tile.len();
        }
    }
    unreachable!("No valid tile found for code: {}", code)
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

    #[test]
    fn test_big_bar_cost() {
        assert_eq!(
            super::cost("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            16
        );
    }
}
