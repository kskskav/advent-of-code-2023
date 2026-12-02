use std::fs;
use regex::Regex;

fn is_in_range(number: i64, start: i64, end: i64) -> bool {
    number <= end && number >= start
}

fn solve(file_path: &str) -> i64 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    for interval in Regex::new(r"(?P<start>\d*)-(?P<end>\d*)").unwrap().captures_iter(&input) {
        let start = &interval["start"];
        let end =  &interval["end"];

        let test_current;
        let test_end;
        if start.len() % 2 == 0 {
            test_current = start[0..start.len() / 2].parse::<i64>().unwrap();
        } else {
            test_current = ("1".to_owned() + &"0".repeat(start.len() / 2)).parse::<i64>().unwrap();
        }
        if end.len() % 2 == 0 {
            test_end = end[0..end.len() / 2].parse::<i64>().unwrap();
        } else {
            test_end = ("9".repeat(end.len() / 2)).parse::<i64>().unwrap();
        }
        for i in test_current..=test_end {
            let num = i.to_string().repeat(2).parse::<i64>().unwrap();
            if is_in_range(num, start.parse().unwrap(), end.parse().unwrap()) {
                println!("{num}");
                result += num;
            }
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
