#![feature(linked_list_remove)]

use core::num;
use std::{collections::LinkedList, fs};

fn solve(file_path: &str) -> u128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    for line in input.lines() {
        let mut iter = line.chars().rev();
        let mut numbers = LinkedList::new();
        for _ in 0..12 {
            numbers.push_front(iter.next().unwrap());
        }

        for c in iter {
            if c >= *numbers.front().unwrap() {
                let mut smaller_digit_found = false;
                println!("bigger digit {c}");
                for (i, digit) in numbers.iter().enumerate() {
                    println!("numbers {:?} digit {} next number {:?}", numbers, digit, numbers.iter().nth(i + 1));
                    if i + 1 < numbers.len() && digit < numbers.iter().nth(i + 1).unwrap(){
                        numbers.remove(i);
                        numbers.push_front(c);
                        println!("numbers after update {:?}", numbers);
                        smaller_digit_found = true;
                        break;
                    }
                }
                if !smaller_digit_found {
                    numbers.pop_back();
                    numbers.push_front(c);
                }
            }
        }
        let mut biggest_number: u128 = 0;
        for &i in numbers.iter() {
            biggest_number = biggest_number * 10 + i.to_digit(10).unwrap() as u128;
        }
        println!("number {biggest_number}");
        result += biggest_number;
        println!("{:?}", numbers);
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
    assert_eq!(solve("./src/bin/part2/example.txt"), 3121910778619);
}
