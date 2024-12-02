use std::fs;

fn is_safe(report: &Vec<i32>) -> bool {
    let mut report = report.clone();
    let mut previous_level = report.remove(0);
    let decreasing = previous_level > report[0];
    let mut is_safe = true;

    for &current_level in &report {
        if (previous_level - current_level).abs() < 4 
        && (previous_level - current_level).abs() > 0
        && ((previous_level > current_level && decreasing) || (previous_level < current_level && !decreasing)) {
            previous_level = current_level;
        }
        else {
            is_safe = false;
            break;
        }
    }
    return is_safe;
}

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    for line in input.lines() {
        let report = line
        .split(" ")
        .collect::<Vec<&str>>()
        .iter()
        .map(|x| x.parse().unwrap())
        .collect::<Vec<i32>>();
        
        if is_safe(&report) {
            result+= 1;
        }
        else {
            for i in 0..report.len() {
                let mut report_clone = report.clone();
                report_clone.remove(i);
                if is_safe(&report_clone) {
                    result+= 1;
                    break;
                }
            }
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
    assert_eq!(solve("./src/bin/part2/example.txt"), 4);
}
