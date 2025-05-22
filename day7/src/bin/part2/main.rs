use std::fs;

fn is_possible(left_side: i64, right_side: &Vec<i64>, index: usize, sum: i64) -> bool {
    if index >= right_side.len() {
        return left_side == sum;
    }
    let sum_concatenated = (sum.to_string() + &right_side[index].to_string()).parse::<i64>().unwrap();
    return is_possible(left_side, right_side, index +1, sum + right_side[index]) || 
    is_possible(left_side, right_side, index +1, sum * right_side[index]) ||
    is_possible(left_side, right_side, index +1, sum_concatenated);
}

fn solve(file_path: &str) -> i64 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    for line in input.lines() {
        let (left_side, right_side) = line.rsplit_once(": ").unwrap();
        let left_side = left_side.parse::<i64>().unwrap();
        let right_side = right_side.split(" ").map(|x| x.parse::<i64>().unwrap()).collect::<Vec<i64>>();
        if is_possible(left_side, &right_side, 1, right_side[0]) {
            result += left_side;
            println!("true");
        } else {
            println!("false");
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
    assert_eq!(solve("./src/bin/part1/example.txt"), 0);
}
