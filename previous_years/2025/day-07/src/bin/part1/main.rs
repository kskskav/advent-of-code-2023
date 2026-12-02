use std::fs;

fn solve(file_path: &str) -> usize {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut previous_line = Vec::new();
    for line in input.lines() {
        let mut new_line = line.chars().collect::<Vec<char>>();
        if previous_line.is_empty() {
            previous_line = line.replace('S', "|").chars().collect();
            continue;
        }
        for i in 0..previous_line.len() {
            if previous_line[i] == '|' {
                if new_line[i] == '.' {
                    new_line[i] = '|'; 
                } else if new_line[i] == '^' {
                    let mut splits = 0;
                    if i as i32 - 1  >= 0 && new_line[i - 1] != '|'{
                        new_line[i - 1] = '|';
                        splits += 1;
                    };
                    if i + 1 < new_line.len() && new_line[i + 1] != '|'{
                        new_line[i + 1] = '|';
                        splits += 1;
                    };
                    if splits > 0 {
                        result += 1;
                    }
                }
                println!("{:?}",new_line);
            }
        }
        previous_line = new_line;
        println!("after line{:?}",previous_line);
    }

    println!("ende {:?}",previous_line);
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
    assert_eq!(solve("./src/bin/part1/example.txt"), 21);
}
