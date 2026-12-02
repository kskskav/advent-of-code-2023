use std::fs;

fn solve(file_path: &str) -> u128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut numbers = Vec::new();
    let mut operations = Vec::new();
    let mut lines = Vec::new();
    for line in input.lines() {
        if line.contains("+") {
            operations = line.split(" ").filter(|x| !x.is_empty()).collect::<Vec<&str>>();
       } else {
            lines.push(line);
        
        }
    }

    let mut current_set = Vec::new();
    for j in 0..lines[0].len() {
        let mut all_whitespace  = true;
        let mut current_number: u128 = 0;
        for i in 0..lines.len() {
            if lines[i].chars().nth(j).unwrap() != ' ' {
                current_number = current_number * 10 + lines[i].chars().nth(j).unwrap().to_digit(10).unwrap() as u128;
                all_whitespace = false;
            }
        }
        if all_whitespace {
            numbers.push(current_set);
            current_set = Vec::new();
        } else {
            current_set.push(current_number);
        }
    }
    numbers.push(current_set);

    println!("{:?}", numbers);

    for i in 0..numbers.len() {
        let column = numbers[i].clone();

        if operations[i] == "+" {
            println!("{}", column.iter().fold(0, |acc, x| acc + x));
            result += column.iter().fold(0, |acc, x| acc + x);
        } else {
            println!("{}", column.iter().fold(1, |acc, x| acc * x));
            result += column.iter().fold(1, |acc, x| acc * x);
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
    assert_eq!(solve("./src/bin/part2/example.txt"), 3263827);
}
