use std::{collections::HashSet, fs, sync::LazyLock};

use regex::Regex;
use std::collections::HashMap;

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();
    let rules = Rule::parse_rules(&data);
    //let shovel = resolve_rule("SHOVEL", &rules, Vec::new());
    //println!("SHOVEL is at {:?}", shovel);
    //let x = resolve_rule("X", &rules, Vec::new());
    //println!("X is at {:?}", x);
    let (resolved, unresolved) = resolve_bottom_up(&rules);
    let x = resolved.get("X");
    println!("X is at {:?}", x);
    //let resolved_keys = resolved.keys().cloned().collect::<HashSet<_>>();
    //let unresolved_keys = unresolved.keys().cloned().collect::<HashSet<_>>();
    //println!("Resolved keys: {:?}", resolved_keys);
    //println!("Unresolved keys: {:?}", unresolved_keys);
    //println!("Keys in both: {:?}", resolved_keys.intersection(&unresolved_keys).cloned().collect::<HashSet<_>>());
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Rule {
    AbsPoint(String, (isize, isize)),           //X is at 123,456
    RelPoint(String, (isize, isize), String),   //Y is -2,+8 from X
    Between(String, String, String),             //Z is between X and Y (Z = (X + Y) / 2)
    InverseBetween(String, String, String)          //X = 2*Z - Y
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
    fn parse_rules(input: &str) -> HashMap<String, HashSet<Rule>> {
        let mut rules: HashMap<String, HashSet<Rule>> = HashMap::new();
        for line in input.lines() {
            let rule = Self::parse_rule(line);
            match &rule {
                Rule::AbsPoint(name, _) => { rules.entry(name.clone()).or_default().insert(rule.clone()); },
                Rule::RelPoint(name, _, _) => { rules.entry(name.clone()).or_default().insert(rule.clone()); },
                Rule::Between(name, _, _) => { rules.entry(name.clone()).or_default().insert(rule.clone()); },
                _ => unreachable!()
            }
        }
        // for rule_set in rules.clone().values() {
        //     for rule in rule_set {
        //         match rule {
        //             Rule::AbsPoint(_, _) => (),
        //             Rule::Between(z, x, y) => {
        //                 let inverse = Rule::InverseBetween(x.clone(), z.clone(), y.clone());
        //                 rules.entry(x.clone()).or_default().insert(inverse);
        //                 let inverse = Rule::InverseBetween(y.clone(), z.clone(), x.clone());
        //                 rules.entry(y.clone()).or_default().insert(inverse);
        //             },
        //             Rule::RelPoint(name, delta, from) => {
        //                 let inverse = Rule::RelPoint(from.clone(), (-delta.0, -delta.1), name.clone());
        //                 rules.entry(from.clone()).or_default().insert(inverse);
        //             },
        //             Rule::InverseBetween(_,_,_) => ()
        //         }
        //     }
        // }
        rules
    }
    #[allow(dead_code)]
    fn name(&self) -> &str {
        match self {
            Rule::AbsPoint(name, _) => name,
            Rule::RelPoint(name, _, _) => name,
            Rule::Between(name, _, _) => name,
            Rule::InverseBetween(name, _, _) => name,
        }
    }
}

#[allow(dead_code)]
fn resolve_rule(name: &str, rules: &HashMap<String, HashSet<Rule>>, visited: Vec<String>) -> Option<(isize, isize)> {
    let width = visited.len()*2;
    println!("{:width$}Resolving rule for {}, visited: {:?}", "", name, visited, width=width);
    println!("{:width$}  Rules for {} {:?}:", "", name, rules.get(name)?, width=width);

    for rule in rules.get(name)?.iter() {
        println!("{:width$}  Checking rule: {:?}", "", rule, width=width);
        match rule {
            Rule::AbsPoint(name, (x, y)) => {
                println!("{:width$}  Resolving rule {} absolute point: ({}, {})", "", name, x, y, width=width);
                return Some((*x, *y));
            },
            Rule::RelPoint(name, (dx, dy), from) => {
                if visited.iter().any(|r| r == from) {
                    println!("{:width$}  Depends on {} in visited list", "", from, width=width);
                    continue;
                }
                //println!("{:width$}  Checking rule {} relative point {dx},{dy} from {}", "", name, from, width=width);
                let mut new_visited = visited.clone();
                new_visited.push(name.to_string());
                let Some((fx, fy)) = resolve_rule(from, rules, new_visited) else { continue; };
                let out = (fx + dx, fy + dy);
                println!("{:width$}  Resolved rule {} relative point {dx},{dy} from {} to {:?}", "", name, from, out, width=width);
                return Some(out);
            },
            Rule::Between(name, a, b) => {
                if visited.iter().any(|r| r == a || r == b) {
                    println!("{:width$}  Depends on {} or {} in visited list", "", a, b, width=width);
                    continue;
                }
                //println!("{:width$}  Resolving rule {} between {} and {}", "", name, a, b, width=width);
                let mut new_visited = visited.clone();
                new_visited.push(name.to_string());
                let Some((ax, ay)) = resolve_rule(a, rules, new_visited.clone()) else { continue; };
                let Some((bx, by)) = resolve_rule(b, rules, new_visited) else { continue; };
                let out = ((ax + bx) / 2, (ay + by) / 2);
                println!("{:width$}  Resolved rule {} between {} and {} to {:?}", "", name, a, b, out, width=width);
                return Some(out);
            },
            Rule::InverseBetween(name, a, b) => {
                if visited.iter().any(|r| r == a || r == b) {
                    println!("{:width$}  Depends on {} or {} in visited list", "", a, b, width=width);
                    continue;
                }
                //println!("{:width$}  Resolving inverse rule {} between {} and {}", "", name, a, b, width=width);
                let mut new_visited = visited.clone();
                new_visited.push(name.to_string());
                let Some((ax, ay)) = resolve_rule(a, rules, new_visited.clone()) else { continue; };
                let Some((bx, by)) = resolve_rule(b, rules, new_visited) else { continue; };
                let out = (2 * ax - bx, 2 * ay - by);
                println!("{:width$}  Resolved inverse rule {} between {} and {} to {:?}", "", name, a, b, out, width=width);
                return Some(out);
            }
        }
    }
    println!("{:width$}  Could not resolve any rule for {}", "", name, width=width);
    None
}


fn resolve_bottom_up(rules: &HashMap<String, HashSet<Rule>>) -> (HashMap<String, (isize, isize)>, HashMap<String, HashSet<Rule>>) {
    let mut rules = rules.clone();
    let mut resolved = HashMap::new();

    loop {
        let current_rules = rules.clone();
        for key in rules.keys().cloned().collect::<Vec<_>>() {
            let ruleset = current_rules.get(&key).unwrap();
            for rule in ruleset {
                match rule {
                    Rule::AbsPoint(name, (x, y)) => {
                        resolved.insert(name.clone(), (*x, *y));
                        rules.remove(&key);
                    }
                    Rule::RelPoint(name, (dx, dy), from) => {
                        if let Some(&(fx, fy)) = resolved.get(from) {
                            resolved.insert(name.clone(), (fx + dx, fy + dy));
                            rules.remove(&key);
                        }
                        if let Some(&(fx, fy)) = resolved.get(name) {
                            resolved.insert(from.clone(), (fx - dx, fy - dy));
                            rules.remove(from);
                        }
                    }
                    Rule::Between(name, a, b) => {
                        if let Some(&(ax, ay)) = resolved.get(a) {
                            if let Some(&(bx, by) ) = resolved.get(b) {
                                resolved.insert(name.clone(), ((ax + bx) / 2, (ay + by) / 2));
                                rules.remove(&key);
                            }
                        }

                        if let Some(&(zx, zy)) = resolved.get(name) {
                            if let Some(&(ax, ay)) = resolved.get(a) {
                                let bx = 2 * zx - ax;
                                let by = 2 * zy - ay;
                                resolved.insert(b.clone(), (bx, by));
                                rules.remove(b);
                            }
                        }

                        if let Some(&(zx, zy)) = resolved.get(name) {
                            if let Some(&(bx, by)) = resolved.get(b) {
                                let ax = 2 * zx - bx;
                                let ay = 2 * zy - by;
                                resolved.insert(a.clone(), (ax, ay));
                                rules.remove(a);
                            }
                        }

                    }
                    _ => {}
                    // Rule::InverseBetween(name, a, b) => {
                    //     if let Some(&(ax, ay)) = resolved.get(a) {
                    //         if let Some(&(bx, by)) = resolved.get(b) {
                    //             resolved.insert(name.clone(), (2 * ax - bx, 2 * ay - by));
                    //             rules.remove(&key);
                    //         }
                    //     }
                    // }
                }
            }
        }

        if current_rules.len() == rules.len() {
            break;
        }
        println!("Resolved {} rules", current_rules.len() - rules.len());
    }

    (resolved, rules)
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
        assert!(rules.contains_key("SHOVEL"));
        let shovel = resolve_rule("SHOVEL", &rules, Vec::new());
        println!("SHOVEL is at {:?}", shovel);
        assert_eq!(shovel, Some((10185, 13797)));
    }
}