use core::range::RangeInclusive;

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

    let mut acc = vec![RangeInclusive::from(2026..=2026)];

    for (idx, instruction) in instructions.iter().enumerate() {
        println!(
            "Processing instruction {}/{}: {:?}",
            idx + 1,
            instructions.len(),
            instruction
        );
        let mut next_acc = Vec::with_capacity(acc.len() * 2);
        let elapsed = std::time::Instant::now();
        for range in &acc {
            next_acc.extend(execute_backwards(range, instruction));
            //next_acc = merge_ranges(next_acc);
        }
        println!("Processing instruction took: {:?}", elapsed.elapsed());

        let elapsed = std::time::Instant::now();
        acc = merge_ranges(next_acc);
        println!("Merging ranges took: {:?}", elapsed.elapsed());
        let sum = acc.iter().map(|r| r.last - r.start + 1).sum::<isize>();
        println!(
            "After processing instruction {}/{}: acc({}) = {}",
            idx + 1,
            instructions.len(),
            acc.len(),
            sum
        );
    }
    //println!("Backwards results: ({:?})", acc);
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
                    instructions.push(Instruction::Add(
                        value,
                        Some(Conditional::LessThan(cond_value)),
                    ));
                } else if let Some(gt_caps) = gt_cond_re.captures(cond.as_str()) {
                    let cond_value = gt_caps[1].parse::<isize>().unwrap();
                    instructions.push(Instruction::Add(
                        value,
                        Some(Conditional::GreaterThan(cond_value)),
                    ));
                }
            } else {
                instructions.push(Instruction::Add(value, None));
            }
        } else if let Some(caps) = sub_re.captures(line) {
            let value = caps[1].parse::<isize>().unwrap();
            if let Some(cond) = caps.get(2) {
                if let Some(lt_caps) = lt_cond_re.captures(cond.as_str()) {
                    let cond_value = lt_caps[1].parse::<isize>().unwrap();
                    instructions.push(Instruction::Sub(
                        value,
                        Some(Conditional::LessThan(cond_value)),
                    ));
                } else if let Some(gt_caps) = gt_cond_re.captures(cond.as_str()) {
                    let cond_value = gt_caps[1].parse::<isize>().unwrap();
                    instructions.push(Instruction::Sub(
                        value,
                        Some(Conditional::GreaterThan(cond_value)),
                    ));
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

fn execute(acc: isize, instruction: &Instruction) -> isize {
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

fn merge_ranges(mut ranges: Vec<RangeInclusive<isize>>) -> Vec<RangeInclusive<isize>> {
    ranges.sort_unstable_by(|a, b| a.start.cmp(&b.start).then_with(|| a.last.cmp(&b.last)));
    let mut merged: Vec<RangeInclusive<isize>> = Vec::new();
    for range in ranges {
        if let Some(prev) = merged.last_mut()
            && prev.last >= range.start - 1
        {
            *prev = RangeInclusive::from(prev.start..=prev.last.max(range.last));
            continue;
        }
        merged.push(range);
    }
    merged
}

fn execute_backwards(
    acc: &RangeInclusive<isize>,
    instruction: &Instruction,
) -> Vec<RangeInclusive<isize>> {
    //println!("executing instruction - acc {}, instruction {:?}", acc, instruction);
    let mut results = Vec::new();
    let (new_range, conditional) = match instruction {
        Instruction::Add(value, cond) => {
            let new_range_start = acc.start - *value;
            let new_range_end = acc.last - *value;
            (RangeInclusive::from(new_range_start..=new_range_end), cond)
        }
        Instruction::Sub(value, cond) => {
            let new_range_end = *value - acc.start;
            let new_range_start = *value - acc.last;
            (RangeInclusive::from(new_range_start..=new_range_end), cond)
        }
    };
    //println!("new_range: {:?}, conditional: {:?}", new_range, conditional);
    match conditional {
        Some(Conditional::LessThan(cond_value)) => {
            if new_range.last < *cond_value {
                //println!("new_range is entirely less than conditional value: {:?}", cond_value);
                results.push(new_range);
            } else if new_range.start < *cond_value {
                //println!("new_range overlaps conditional value: {:?}", cond_value);
                results.push(RangeInclusive::from(new_range.start..=*cond_value - 1));
            }
            if acc.start >= *cond_value {
                results.push(*acc);
            } else if acc.last > *cond_value {
                results.push(RangeInclusive::from(*cond_value..=acc.last));
            }
        }
        Some(Conditional::GreaterThan(cond_value)) => {
            if new_range.start > *cond_value {
                //println!("new_range is entirely greater than conditional value: {:?}", cond_value);
                results.push(new_range);
            } else if new_range.last > *cond_value {
                //println!("new_range overlaps conditional value: {:?}", cond_value);
                results.push(RangeInclusive::from(*cond_value + 1..=new_range.last));
            }
            //println!("acc: {:?}, cond_value: {:?}", acc, cond_value);
            if acc.last < *cond_value {
                //println!("acc is entirely less than or equal to conditional value: {:?}", cond_value);
                results.push(*acc);
            } else if acc.start <= *cond_value {
                //println!("acc overlaps conditional value: {:?}", cond_value);
                results.push(RangeInclusive::from(acc.start..=*cond_value));
            }
        }
        None => {
            results.push(new_range);
        }
    }
    for r in merge_ranges(results.clone()) {
        //println!("checking result range: {:?}", r);
        assert!(acc.contains(&execute(r.start, instruction)));
        if !acc.contains(&execute(r.last, instruction)) {
            println!("acc: {:?}", acc);
            println!("violating range: {:?}", r);
        }
        assert!(acc.contains(&execute(r.last, instruction)));
        assert!(!acc.contains(&execute(r.start - 1, instruction)));
        if acc.contains(&execute(r.last + 1, instruction)) {
            println!("acc: {:?}", acc);
            println!("results: {:?}", results);
            println!("violating range: {:?}", r);
        }
        assert!(!acc.contains(&execute(r.last + 1, instruction)));
    }
    //println!("results after executing backwards: {:?}", results);
    results
}
