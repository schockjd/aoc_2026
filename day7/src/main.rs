use std::{collections::HashSet, fs, sync::LazyLock};

use regex::Regex;
use z3::{Solver, ast::Complex, ast::Real};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let rules = Rule::parse_rules(&data);
    let solver = resolve_z3(&rules);

    let shovel = Complex::new_const("SHOVEL".to_string());
    let x = Complex::new_const("X".to_string());
    let solution = solver.solutions([shovel, x], false).next().unwrap();
    println!("SHOVEL is at {:?}", solution[0]);
    println!("X is at {:?}", solution[1]);
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Rule {
    AbsPoint(String, (isize, isize)),           //X is at 123,456
    RelPoint(String, (isize, isize), String),   //Y is -2,+8 from X
    Between(String, String, String),             //Z is between X and Y (Z = (X + Y) / 2)
}

static ABS_POINT_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap()
});
static REL_POINT_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)").unwrap()
});
static BETWEEN_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap()
});

impl Rule {
    fn parse_rule(input: &str) -> Self {
        if let Some(caps) = ABS_POINT_REGEX.captures(input) {
            let name = caps[1].to_string();
            let x = caps[2].parse().unwrap();
            let y = caps[3].parse().unwrap();
            return Rule::AbsPoint(name, (x, y));
        }
        if let Some(caps) = REL_POINT_REGEX.captures(input) {
            let name = caps[1].to_string();
            let dx = caps[2].parse().unwrap();
            let dy = caps[3].parse().unwrap();
            let from = caps[4].to_string();
            return Rule::RelPoint(name, (dx, dy), from);
        }
        if let Some(caps) = BETWEEN_REGEX.captures(input) {
            let name = caps[1].to_string();
            let a = caps[2].to_string();
            let b = caps[3].to_string();
            return Rule::Between(name, a, b);
        }
        unimplemented!()
    }

    fn parse_rules(input: &str) -> HashSet<Rule> {
        let mut rules = HashSet::new();
        for line in input.lines() {
            let rule = Self::parse_rule(line);
            rules.insert(rule);
        }
        rules
    }

    #[allow(dead_code)]
    fn name(&self) -> &str {
        match self {
            Rule::AbsPoint(name, _) => name,
            Rule::RelPoint(name, _, _) => name,
            Rule::Between(name, _, _) => name,
        }
    }
}


fn resolve_z3(rules: &HashSet<Rule>) -> Solver{
    let solver = Solver::new();

    for rule in rules {
        match rule {
            Rule::AbsPoint(name, (x, y)) => {
                // Add constraints for absolute points
                let point = Complex::new(&Real::from_rational(*x as i64, 1), &Real::from_rational(*y as i64, 1));
                solver.assert(Complex::new_const(name.clone()).eq(&point));
            }
            Rule::RelPoint(name, (dx, dy), from) => {
                // Add constraints for relative points
                let delta = Complex::new(&Real::from_rational(*dx as i64, 1), &Real::from_rational(*dy as i64, 1));
                let from_point = Complex::new_const(from.clone());
                solver.assert(Complex::new_const(name.clone()).eq(&from_point + &delta));
            }
            Rule::Between(name, a, b) => {
                // Add constraints for between points
                let midpoint = Complex::new_const(name.clone());
                let a = Complex::new_const(a.clone());
                let b = Complex::new_const(b.clone());
                solver.assert(midpoint.eq( (&a + &b) / &Real::from_rational(2, 1)));
            }
        }
    }
    solver
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_abs_point() {
        let rule = Rule::parse_rule("X is at 123,456");
        if let Rule::AbsPoint(name, (x, y)) = rule {
            assert_eq!(name, "X");
            assert_eq!(x, 123);
            assert_eq!(y, 456);
        } else {
            panic!("Expected AbsPoint");
        }
    }

    #[test]
    fn test_parse_rel_point() {
        let rule = Rule::parse_rule("Y is -2,+8 from X");
        if let Rule::RelPoint(name, (dx, dy), from) = rule {
            assert_eq!(name, "Y");
            assert_eq!(dx, -2);
            assert_eq!(dy, 8);
            assert_eq!(from, "X");
        } else {
            panic!("Expected RelPoint");
        }
    }

    #[test]
    fn test_parse_between() {
        let rule = Rule::parse_rule("Z is between X and Y");
        if let Rule::Between(name, a, b) = rule {
            assert_eq!(name, "Z");
            assert_eq!(a, "X");
            assert_eq!(b, "Y");
        } else {
            panic!("Expected Between");
        }
    }

    #[test]
    fn find_shovel() {
        const INPUT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let rules = Rule::parse_rules(INPUT);

        let solver = resolve_z3(&rules);
        let shovel = Complex::new_const("SHOVEL".to_string());

        let solution = solver.solutions([shovel], false).next().unwrap();
        let shovel = solution[0].as_rationals().unwrap();

        println!("SHOVEL is at {:?}", solution);
        assert_eq!(shovel,((10185,1),(13797,1)));
    }
}