use std::fs;
use std::collections::HashMap;

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut sum = 0;
    
    let mut left = Vec::new();
    let mut right: HashMap<i32, i32> = HashMap::new();
    for line in input.lines() {
        let all_numbers = line.split(" ").collect::<Vec<&str>>();
        let second_number = all_numbers[3].parse::<i32>().unwrap();
        let first_number = all_numbers[0].parse::<i32>().unwrap();
        left.push(first_number);

        match right.remove_entry(&second_number) {
            Some(entry) => {
                right.insert(entry.0, entry.1+ 1)},
            None => {right.insert(second_number, 1)}
        };
    }

    for i in 0..left.len() {
        let multiplicity = match right.get(&left[i]){
            Some(t) => t.to_owned(),
            None => 0
        };
        sum += left[i] * multiplicity;
    }
    return sum;
}

fn main() {
    let  sum = solve("./src/bin/part2/input.txt");
    println!("{}", sum);
}

#[cfg(test)]
#[test]
fn example_works() {
    assert_eq!(solve("./src/bin/part2/example.txt"), 31);
}
