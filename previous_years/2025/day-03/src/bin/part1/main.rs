use std::fs;

fn solve(file_path: &str) -> u32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    for line in input.lines() {
        let mut iter = line.chars().rev();
        let second_digit = iter.next().unwrap();
        let first_digit = iter.next().unwrap();

        let mut biggest_digit = std::cmp::max(first_digit, second_digit);
        let mut biggest_number = first_digit.to_digit(10).unwrap() * 10 + second_digit.to_digit(10).unwrap();
        for c in iter {
            biggest_number = std::cmp::max(biggest_number, c.to_digit(10).unwrap() * 10 + biggest_digit.to_digit(10).unwrap());
            biggest_digit = std::cmp::max(biggest_digit, c);
            
        }
        println!("number {biggest_number}");
        result += biggest_number;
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
    assert_eq!(solve("./src/bin/part1/example.txt"), 357);
}
