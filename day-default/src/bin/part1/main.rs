use std::fs;

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    for line in input.lines() {
        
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
