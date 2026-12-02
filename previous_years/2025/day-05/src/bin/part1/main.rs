use std::fs;

fn solve(file_path: &str) -> u128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut intervals = Vec::new();
    let mut reading_intervals = true;
    for line in input.lines() {
        if line == "" {
            reading_intervals = false;
            continue;
        }
        if reading_intervals {
            let borders = line.split("-").map(|x| x.parse::<u128>().unwrap()).collect::<Vec<u128>>();
            intervals.push((borders[0], borders[1]));
            continue;
        }
        
        let number = line.parse::<u128>().unwrap();
        for &(start, end) in intervals.iter() {
            if number >= start && number <= end {
                result += 1;
                break;
            }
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
    assert_eq!(solve("./src/bin/part1/example.txt"), 3);
}
