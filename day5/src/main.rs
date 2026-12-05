use std::{collections::BTreeSet, fs::self};
use regex::Regex;

fn main() {
    let buttons = fs::read_to_string("input.txt").expect("Failed to read file");
    let buttons = Button::from_str(&buttons);
    let mut result = recurse_set(&buttons, 0, Vec::new());
    result.insert(0);
    println!("{:?}", result.iter().sum::<usize>());
}

fn recurse_set(buttons: &[Button], current: usize, pressed_buttons: Vec<Button>) -> BTreeSet<usize> {
    //base case
    if pressed_buttons.len() >= 3 {
        return BTreeSet::new();
    }
    // recursive case
    let mut result = BTreeSet::new();
    for button in buttons {
        let next_current = button.execute(current);
        result.insert(next_current);
        let mut next_pressed_buttons = pressed_buttons.clone();
        next_pressed_buttons.push(*button);
        result.extend(recurse_set(buttons, next_current, next_pressed_buttons));

    }
    result
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Button {
    Add(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

const ADD_REGEX: &str = r"^\[(\d+)\]$";
const MULTIPLY_REGEX: &str = r"^\[\*(\d+)\]$";
const DIVIDE_REGEX: &str = r"^\[/(\d+)\]$";
const REPLACE_REGEX: &str = r"^\[(\d+)->(\d+)\]$";
const OCT_REGEX: &str = r"^\[oct\]$";
const BKSP_REGEX: &str = r"^\[bksp\]$";

impl Button {
    fn from_str(s: &str) -> Vec<Button> {
        let add_re = Regex::new(ADD_REGEX).unwrap();
        let multiply_re = Regex::new(MULTIPLY_REGEX).unwrap();
        let divide_re = Regex::new(DIVIDE_REGEX).unwrap();
        let replace_re = Regex::new(REPLACE_REGEX).unwrap();
        let oct_re = Regex::new(OCT_REGEX).unwrap();
        let bksp_re = Regex::new(BKSP_REGEX).unwrap();
        let mut buttons = Vec::new();
        for part in s.split_whitespace() {
            if add_re.is_match(part) {
                let caps = add_re.captures(part).unwrap();
                let value = caps[1].parse::<usize>().unwrap();
                buttons.push(Button::Add(value));
                continue;
            }
            if multiply_re.is_match(part) {
                let caps = multiply_re.captures(part).unwrap();
                let value = caps[1].parse::<usize>().unwrap();
                buttons.push(Button::Multiply(value));
                continue;
            }
            if divide_re.is_match(part) {
                let caps = divide_re.captures(part).unwrap();
                let value = caps[1].parse::<usize>().unwrap();
                buttons.push(Button::Divide(value));
                continue;
            }
            if replace_re.is_match(part) {
                let caps = replace_re.captures(part).unwrap();
                let from = caps[1].parse::<usize>().unwrap();
                let to = caps[2].parse::<usize>().unwrap();
                buttons.push(Button::Replace(from, to));
                continue;
            }
            if oct_re.is_match(part) {
                buttons.push(Button::Oct);
                continue;
            }
            if bksp_re.is_match(part) {
                buttons.push(Button::Backspace);
                continue;
            }
        }
        buttons
    }

    fn execute(&self, current: usize) -> usize {
        match self {
            Button::Add(value) => {
                if current == 0 {
                    *value
                } else {
                    (current.to_string() + &value.to_string()).parse::<usize>().unwrap()
                }
            }
            Button::Multiply(value) => current * value,
            Button::Divide(value) => current / value,
            Button::Replace(from, to) => {
                let current_str = current.to_string();
                let replaced_str = current_str.replace(&from.to_string(), &to.to_string());
                replaced_str.parse::<usize>().unwrap()
            },
            Button::Oct => {
                let current_oct_str = format!("{:o}", current);
                current_oct_str.parse::<usize>().unwrap()
            },
            Button::Backspace => current / 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    #[test]
    fn test_parse() {
        let buttons = Button::from_str(EXAMPLE);
        assert_eq!(buttons.len(), 6);
        assert!(matches!(buttons[0], Button::Add(9)));
        assert!(matches!(buttons[1], Button::Multiply(9)));
        assert!(matches!(buttons[2], Button::Divide(2)));
        assert!(matches!(buttons[3], Button::Replace(1, 9)));
        assert!(matches!(buttons[4], Button::Oct));
        assert!(matches!(buttons[5], Button::Backspace));
    }

    #[test]
    fn test_execute() {
        let button = Button::Add(9);
        assert_eq!(button.execute(0), 9);
        assert_eq!(button.execute(1), 19);
        let button = Button::Multiply(2);
        assert_eq!(button.execute(3), 6);
        let button = Button::Divide(2);
        assert_eq!(button.execute(6), 3);
        let button = Button::Replace(1, 9);
        assert_eq!(button.execute(121), 929);
        let button = Button::Oct;
        assert_eq!(button.execute(8), 10);
        let button = Button::Backspace;
        assert_eq!(button.execute(123), 12);
    }

    #[test]
    fn test_recurse_set() {
        let buttons = Button::from_str(EXAMPLE);
        let mut result = recurse_set(&buttons, 0, Vec::new());
        result.insert(0);
        let mut result = result.iter().copied().collect::<Vec<usize>>();
        result.sort();
        println!("{:?}", result);
        assert_eq!(result.iter().sum::<usize>(), 4268);

    }
}