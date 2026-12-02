use std::fs;

fn solve(file_path: &str) -> usize {
    let input = fs::read_to_string(file_path).unwrap();
    let max_number = 999;
    let mut id_count_map = vec![0; max_number];

    for line in input.lines() {
        let id: usize = line.parse().unwrap();
        id_count_map[id] += 1;
    }

    let mut biggest_three = Vec::new();
    for (id, count) in id_count_map.iter().enumerate() {
        if *count != 0 {
            biggest_three.push((id, *count));
            biggest_three.sort_by(|a, b| a.1.cmp(&b.1));
            if biggest_three.len() > 3 {
                biggest_three.pop();
            }
        }
    }

    return biggest_three[0].0 * biggest_three[1].0 * biggest_three[2].0;
}

fn main() {
    let result = solve("./src/bin/part2/input.txt");
    println!("{}", result);
}

#[cfg(test)]
#[test]
fn example_works() {
    // change second parameter accordingly
    assert_eq!(solve("./src/bin/part2/example.txt"), 0);
}
