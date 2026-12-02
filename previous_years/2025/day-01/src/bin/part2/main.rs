use std::fs;
use regex::Regex;

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut current_count = 50;
    for line in input.lines() {
        let captures = Regex::new(r"(?P<direction>[L|R])(?P<number>\d*)").unwrap().captures(line).unwrap();
        let direction = &captures["direction"];
        let mut number:i32 = captures["number"].parse().unwrap();

        while number > 0 {
            current_count = match direction {
                "L" => current_count - 1,
                "R" => current_count + 1,
                _ => current_count
            };

            if current_count < 0 {
                current_count = 99;
            } else if current_count > 99 {
                current_count = 0;
            }

			if current_count == 0 {
				result += 1;
			}
			number -= 1;
        }
        
        println!("line {} result {} current count {}", line, result, current_count);
    }

    return result;
}

fn main() {
    let  result = solve("./src/bin/part2/input.txt");
    println!("{}", result);
}

#[cfg(test)]
#[test]
fn example_works() {
    // change second parameter accordingly 
    assert_eq!(solve("./src/bin/part2/example.txt"), 6);
}
