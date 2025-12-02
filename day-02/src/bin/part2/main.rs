use std::{collections::HashMap, fs};
use multimap::MultiMap;
use regex::Regex;

fn is_in_range(number: u128, start: u128, end: u128) -> bool {
    number <= end && number >= start
}

fn solve(file_path: &str) -> u128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    let mut inserted_numbers = Vec::new();

    for interval in Regex::new(r"(?P<start>\d*)-(?P<end>\d*)").unwrap().captures_iter(&input) {
        let start = &interval["start"];
        let end =  &interval["end"];

        
        let mut testable_combinations = MultiMap::new();
        for num_repetitions in 2..=end.len() {
            let test_current;
            let test_end;
            if start.len() % num_repetitions == 0 {
                test_current = start[0..start.len() / num_repetitions].parse::<u128>().unwrap();
            } else {
                test_current = ("1".to_owned() + &"0".repeat(start.len() / num_repetitions)).parse::<u128>().unwrap();
            }
            if end.len() % num_repetitions == 0 {
                test_end = end[0..end.len() / num_repetitions].parse::<u128>().unwrap();
            } else {
                test_end = ("9".repeat(end.len() / num_repetitions)).parse::<u128>().unwrap();
            }
            testable_combinations.insert(num_repetitions, (test_current, test_end));
        }
        
        for (&times_to_repeat, &(test_current, test_end)) in testable_combinations.iter() {
            for i in test_current..=test_end {
                println!("{} {} {} {}", i, times_to_repeat, test_current, test_end);
                let num = i.to_string().repeat(times_to_repeat).parse::<u128>().unwrap();
                println!("{num}");
                if is_in_range(num, start.parse().unwrap(), end.parse().unwrap()) && !inserted_numbers.contains(&num) {
                    result += num;
                    inserted_numbers.push(num);
                    println!("Added {num}, result {result}");
                }
            }
        }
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
    assert_eq!(solve("./src/bin/part2/example.txt"), 0);
}
