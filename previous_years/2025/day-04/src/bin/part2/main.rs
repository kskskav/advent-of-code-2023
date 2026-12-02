use std::fs;

fn inspect_position(pos: (isize, isize), map: &Vec<Vec<char>>) -> i32 {
    map.get(pos.0 as usize).map_or(Vec::new(), |v| v.to_vec()).get(pos.1 as usize).map_or(0, |&c| if c == '@' {1} else {0})
}

fn count_neigbour_boxes(pos: (isize, isize), map: &Vec<Vec<char>>) -> i32 {
    let mut result = 0;
    result += inspect_position((pos.0 - 1, pos.1 - 1), map);
    result += inspect_position((pos.0 - 1, pos.1), map);
    result += inspect_position((pos.0 - 1, pos.1 + 1), map);
    result += inspect_position((pos.0, pos.1 - 1), map);
    result += inspect_position((pos.0, pos.1 + 1), map);
    result += inspect_position((pos.0 + 1, pos.1 - 1), map);
    result += inspect_position((pos.0 + 1, pos.1), map);
    result += inspect_position((pos.0 + 1, pos.1 + 1), map);
    result
}

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut map: Vec<Vec<char>> = Vec::new();
    for line in input.lines() {
        map.push(line.chars().collect())
    }

    let mut changes_possible = true;
    while changes_possible {
        changes_possible = false;
        for i in 0..map.len() {
            for j in 0..map[0].len() {
                let boxes = count_neigbour_boxes((i as isize, j as isize), &map);
                if boxes < 4 && map[i][j] == '@' {
                    result += 1;
                    map[i][j] = '.';
                    changes_possible = true;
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
    assert_eq!(solve("./src/bin/part2/example.txt"), 43);
}
