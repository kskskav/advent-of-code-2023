use std::fs;

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut sum = 0;
    
    let mut left = Vec::new();
    let mut right = Vec::new();
    for line in input.lines() {
        let all_numbers = line.split(" ").collect::<Vec<&str>>();
        let last_number = all_numbers[3].parse::<i32>().unwrap();
        let first_number = all_numbers[0].parse::<i32>().unwrap();
        left.push(first_number);
        right.push(last_number);
    }


    left.sort();
    right.sort();

    for i in 0..left.len() {
        sum += (left[i] - right[i]).abs();
    }
    return sum;
}

fn main() {
    let  sum = solve("./src/bin/part1/input.txt");
    println!("{}", sum);
}

#[cfg(test)]
#[test]
fn example_works() {
    assert_eq!(solve("./src/bin/part1/example.txt"), 11);
}
