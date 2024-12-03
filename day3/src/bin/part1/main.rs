use std::fs;
use regex::Regex;

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let re = Regex::new(r"(mul\([0-9]?[0-9]?[0-9],[0-9]?[0-9]?[0-9]\))").unwrap();

    let mut correct_operations: Vec<&str> = re.find_iter(&input).map(|m| m.as_str()).collect();
    
    let result = correct_operations.iter_mut()
    .map(|s| s.trim_start_matches("mul("))
    .map(|s| s.trim_end_matches(")"))
    .map(|s| s.split_once(",").unwrap())
    .map(|(a,b)| (a.parse().unwrap(), b.parse().unwrap()))
    .fold(0, |sum, (a,b): (i32, i32) | sum + a*b);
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
    assert_eq!(solve("./src/bin/part1/example.txt"), 161);
}
