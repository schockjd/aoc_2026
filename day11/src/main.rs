use std::collections::HashSet;

fn main() {
    let data = include_str!("input.txt");
    let instructions = parse_instructions(data);
    //print_instructions(&instructions);
    let mut acc = 2026;
    for instruction in &instructions {
        acc = execute(acc, instruction);
    }
    println!("Final accumulator value: {}", acc);

    let mut instructions = instructions.clone();
    instructions.reverse();
    let mut acc = HashSet::new();
    acc.insert(2026);
    for (idx, instruction) in instructions.iter().enumerate() {
        let mut next_acc = HashSet::new();
        for &a in &acc {
            let backward_results = execute_backwards(a, &instruction);
            //for &b in &backward_results {
            //    assert_eq!(execute(b, &instruction), a);
            //}
            next_acc.extend(backward_results);
        }
        acc = next_acc;
        println!("After processing instruction {}/{}: acc = {}", idx+1, instructions.len(), acc.len());
    }
    println!("Backwards results: ({})", acc.len());

}

#[derive(Debug, Clone)]
enum Conditional {
    LessThan(isize),
    GreaterThan(isize),
}

impl Conditional {
    fn is_satisfied(&self, acc: isize) -> bool {
        match self {
            Conditional::LessThan(threshold) => acc < *threshold,
            Conditional::GreaterThan(threshold) => acc > *threshold,
        }
    }
}

#[derive(Debug, Clone)]
enum Instruction {
    Add(isize, Option<Conditional>),
    Sub(isize, Option<Conditional>),
}

const ADD_REGEX: &str = r"acc = acc \+ (-?\d+)(?: if (.+))?";
const SUB_REGEX: &str = r"acc = (-?\d+) - acc(?: if (.+))?";
const LT_CONDITIONAL_REGEX: &str = r"acc < (-?\d+)";
const GT_CONDITIONAL_REGEX: &str = r"acc > (-?\d+)";

fn parse_instructions(input: &str) -> Vec<Instruction> {
    let add_re = regex::Regex::new(ADD_REGEX).unwrap();
    let sub_re = regex::Regex::new(SUB_REGEX).unwrap();
    let lt_cond_re = regex::Regex::new(LT_CONDITIONAL_REGEX).unwrap();
    let gt_cond_re = regex::Regex::new(GT_CONDITIONAL_REGEX).unwrap();
    let mut instructions = Vec::new();
    for line in input.lines() {
        if let Some(caps) = add_re.captures(line) {
            let value = caps[1].parse::<isize>().unwrap();
            if let Some(cond) = caps.get(2) {
                if let Some(lt_caps) = lt_cond_re.captures(cond.as_str()) {
                    let cond_value = lt_caps[1].parse::<isize>().unwrap();
                    instructions.push(Instruction::Add(value, Some(Conditional::LessThan(cond_value))));
                } else if let Some(gt_caps) = gt_cond_re.captures(cond.as_str()) {
                    let cond_value = gt_caps[1].parse::<isize>().unwrap();
                    instructions.push(Instruction::Add(value, Some(Conditional::GreaterThan(cond_value))));
                }
            } else {
                instructions.push(Instruction::Add(value, None));
            }
        } else if let Some(caps) = sub_re.captures(line) {
            let value = caps[1].parse::<isize>().unwrap();
            if let Some(cond) = caps.get(2) {
                if let Some(lt_caps) = lt_cond_re.captures(cond.as_str()) {
                    let cond_value = lt_caps[1].parse::<isize>().unwrap();
                    instructions.push(Instruction::Sub(value, Some(Conditional::LessThan(cond_value))));
                } else if let Some(gt_caps) = gt_cond_re.captures(cond.as_str()) {
                    let cond_value = gt_caps[1].parse::<isize>().unwrap();
                    instructions.push(Instruction::Sub(value, Some(Conditional::GreaterThan(cond_value))));
                }
            } else {
                instructions.push(Instruction::Sub(value, None));
            }
        }
    }
    instructions
}


#[allow(dead_code)]
fn print_instructions(instructions: &[Instruction]) {
    for instruction in instructions {
        println!("{:?}", instruction);
    }
}


fn execute(acc: isize, instruction: &Instruction) -> isize{
    //println!("executing instruction - acc {}, instruction {:?}", acc, instruction);
    match instruction {
        Instruction::Add(value, cond) => {
            if let Some(c) = cond {
                if c.is_satisfied(acc) {
                    acc + *value
                } else {
                    acc
                }
            } else {
                acc + *value
            }
        }
        Instruction::Sub(value, cond) => {
            if let Some(c) = cond {
                if c.is_satisfied(acc) {
                    *value - acc
                } else {
                    acc
                }
            } else {
                *value - acc
            }
        }
    }
}

fn execute_backwards(acc: isize, instruction: &Instruction) -> Vec<isize> {
    //println!("executing instruction - acc {}, instruction {:?}", acc, instruction);
    let mut results = Vec::new();
    if execute(acc, &instruction) == acc {
        results.push(acc);
    }
    let new_value = match instruction {
        Instruction::Add(value, _) => {
            acc - *value
        }
        Instruction::Sub(value, _) => {
            *value - acc
        }
    };
    if execute(new_value, &instruction) == acc {
        results.push(new_value);
    }
    //println!("results after executing backwards: {:?}", results);
    results
}
