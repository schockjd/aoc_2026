fn main() {
    let data = include_str!("input.txt");
    let instructions = parse_instructions(data);
    //print_instructions(&instructions);
    let mut machine = Machine::new(2026);
    for instruction in &instructions {
        machine.execute(instruction);
    }
    println!("Final accumulator value: {}", machine.acc);
}

#[derive(Debug)]
enum Conditional {
    LessThan(isize),
    GreaterThan(isize),
}

#[derive(Debug)]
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

struct Machine {
    acc: isize,
}

impl Machine {
    fn new(acc: isize) -> Self {
        Machine { acc }
    }

    fn execute(&mut self, instruction: &Instruction) {
        //println!("executing instruction - acc {}, instruction {:?}", self.acc, instruction);
        match instruction {
            Instruction::Add(value, cond) => {
                if let Some(c) = cond {
                    match c {
                        Conditional::LessThan(threshold) => {
                            if self.acc < *threshold {
                                self.acc += *value;
                            }
                        }
                        Conditional::GreaterThan(threshold) => {
                            if self.acc > *threshold {
                                self.acc += *value;
                            }
                        }
                    }
                } else {
                    self.acc += *value;
                }
            }
            Instruction::Sub(value, cond) => {
                if let Some(c) = cond {
                    match c {
                        Conditional::LessThan(threshold) => {
                            if self.acc < *threshold {
                                self.acc  = *value - self.acc;
                            }
                        }
                        Conditional::GreaterThan(threshold) => {
                            if self.acc > *threshold {
                                self.acc = *value - self.acc;
                            }
                        }
                    }
                } else {
                    self.acc = *value - self.acc;
                }
            }
        }
    }
}