use core::num;
use std::{fmt::Error, fs};

fn solve(file_path: &str) -> u128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut numbers = Vec::new();
    let mut operations = Vec::new();
    for line in input.lines() {
        if line.contains("+") {
            operations = line.split(" ").filter(|x| !x.is_empty()).collect::<Vec<&str>>();
       } else {
            numbers.push(line.split(" ").filter(|x| !x.is_empty()).map(|x| x.parse::<u128>().unwrap()).collect::<Vec<u128>>());
        
        }
    }

    for i in 0..numbers[0].len() {
        let mut column = Vec::new();
        for j in 0..numbers.len() {
            column.push(numbers[j][i]);
        }

        if operations[i] == "+" {
            result += column.iter().fold(0, |acc, x| acc + x);
        } else {
            result += column.iter().fold(1, |acc, x| acc * x);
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
