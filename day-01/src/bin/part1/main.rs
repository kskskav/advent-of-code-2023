use std::fs;
use regex::Regex;

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut current_count = 50;
    for line in input.lines() {
        let captures = Regex::new(r"(?P<direction>[L|R])(?P<number>\d*)").unwrap().captures(line).unwrap();
        let direction = &captures["direction"];
        let number:i32 = captures["number"].parse().unwrap();

        current_count = match direction {
            "L" => (current_count - number).rem_euclid(100),
            "R" => (current_count + number).rem_euclid(100),
            _ => current_count
        };

        if current_count == 0 {
            result += 1;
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
    assert_eq!(solve("./src/bin/part1/example.txt"), 3);
}
