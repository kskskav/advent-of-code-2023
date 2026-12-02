use std::fs;

fn solve(file_path: &str) -> i128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut previous_line = Vec::new();
    for line in input.lines() {
        let mut new_line = line.chars().map(|x| (x, 0)).collect::<Vec<(char, i128)>>();
        if previous_line.is_empty() {
            previous_line = line.replace('S', "|").chars().map(|x| if x == '|' {(x, 1)} else {(x, 0)}).collect();
            continue;
        }
        for i in 0..previous_line.len() {
            if previous_line[i].0 == '|' {
                if new_line[i].0 == '^' {
                    if i as i32 - 1  >= 0 {
                        new_line[i - 1].0 = '|';
                        new_line[i - 1].1 += previous_line[i].1;
                    };
                    if i + 1 < new_line.len() {
                        new_line[i + 1].0 = '|';
                        new_line[i + 1].1 += previous_line[i].1;
                    };
                } else {
                    new_line[i].0 = '|'; 
                    new_line[i].1 += previous_line[i].1; 
                }
            }
        }
        previous_line = new_line;
    }

    result = previous_line.iter().fold(0, |acc, x| acc + x.1);
    println!("{:?}", previous_line);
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
    assert_eq!(solve("./src/bin/part2/example.txt"), 40);
}
