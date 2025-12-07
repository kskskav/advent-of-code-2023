use std::fs;

fn overlap(a: (u128, u128), b: (u128, u128)) -> bool{
    (a.1 >= b.0 && a.1 <= b.1) || (a.0 >= b.0 && a.0 <= b.1) || (a.0 <= b.0 && a.1 >= b.1)
}

fn merge_intervals(intervals: &mut Vec<(u128, u128)>) {
    let mut changes_possible = true;
    while changes_possible {
        changes_possible = false;
        for i in 0..intervals.len() {
            for j in i..intervals.len() {
                if i == j {continue;}
                let first_interval = intervals[i];
                let second_interval = intervals[j];
                if overlap(first_interval, second_interval) {
                    changes_possible = true;
                    let all_borders = vec![first_interval.0, first_interval.1, second_interval.0, second_interval.1];
                    let new_interval = (*all_borders.iter().min().unwrap(), *all_borders.iter().max().unwrap());

                    intervals.remove(j);
                    intervals.remove(i);
                    intervals.push(new_interval);
                }
            }
            if changes_possible {break;}
        }
    }
}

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
            merge_intervals(&mut intervals);
            continue;
        }
        
    }

    for (start, end) in intervals {
        result += end - start + 1;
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
    assert_eq!(solve("./src/bin/part2/example.txt"), 14);
}
