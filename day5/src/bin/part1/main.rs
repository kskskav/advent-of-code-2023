use std::fs;
use regex::Regex;

fn return_middle_if_correct(rules: &Vec<(i32, i32)>, update: Vec<i32>) -> i32 {
    for rule in rules {
        let first_index = update.iter().position(|&x| x == rule.0);
        let second_index = update.iter().position(|&x| x == rule.1);
        if first_index.is_some() && second_index.is_some() && second_index < first_index {
            //println!("return zero {} {}", first_index.unwrap(), second_index.unwrap());
            return 0;
        }
    }
    return update[update.len() / 2];
}

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut rules: Vec<(i32, i32)> = Vec::new();
    let rule_regex = Regex::new(r"(\d{2})\|(\d{2})").unwrap();

    for line in input.lines() {
        if line.contains("|") {
            let Some(caps) = rule_regex.captures(line) else {
                println!("no match!");
                return 0;
            };
            rules.push((caps[1].parse().unwrap(), caps[2].parse().unwrap()));
        }
        if line.contains(",") {
            let update = line
                .split(",")
                .collect::<Vec<&str>>()
                .iter()
                .map(|x| x.parse().unwrap())
                .collect::<Vec<i32>>();
            result += return_middle_if_correct(&rules, update.clone());

            //println!("{:?}", update);
        }
    }

    return result;
}

fn main() {
    let  result = solve("./src/bin/part1/input.txt");
    println!("{}", result);
}

#[cfg(test)]
#[test]
fn example_works() {
    // change second parameter accordingly 
    assert_eq!(solve("./src/bin/part1/example.txt"), 0);
}
