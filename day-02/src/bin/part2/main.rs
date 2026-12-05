use std::{collections::HashMap, fs, println, vec};

fn create_coordinates_map(map_str: &str) -> HashMap<char, Vec<usize>> {
    let mut result: HashMap<char, Vec<usize>> = HashMap::new();

    for (i, c) in map_str.chars().enumerate() {
        if let Some(coordinates_for_this_c) = result.get_mut(&c) {
            coordinates_for_this_c.push(i);
        } else {
            result.insert(c, vec![i]);
        }
    }

    result
}

fn find_nearest_waypoint(
    map: &HashMap<char, Vec<usize>>,
    current_position: usize,
    next_char: char,
) -> usize {
    let coordinates = map.get(&next_char).unwrap();
    println!("coordinates {:?}", coordinates);
    let middle_point_index = coordinates.binary_search_by(|&probe| probe.cmp(&current_position));
    println!("middle_point_index {:?}", middle_point_index);
    if let Ok(middle_point_index) = middle_point_index {
        if middle_point_index == 0 {
            return coordinates[middle_point_index + 1];
        } else if middle_point_index + 1 == coordinates.len() {
            return coordinates[middle_point_index - 1];
        } else if current_position - coordinates[middle_point_index - 1]
            > coordinates[middle_point_index + 1] - current_position
        {
            return coordinates[middle_point_index + 1];
        } else {
            return coordinates[middle_point_index - 1];
        }
    } else {
        let middle_point_index = middle_point_index.unwrap_err();
        if middle_point_index == 0 {
            return coordinates[middle_point_index];
        } else if middle_point_index == coordinates.len() {
            return coordinates[middle_point_index - 1];
        } else if current_position - coordinates[middle_point_index - 1]
            > coordinates[middle_point_index] - current_position
        {
            return coordinates[middle_point_index];
        } else {
            return coordinates[middle_point_index - 1];
        }
    }
}

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let directions = input.lines().next().unwrap();
    let mut result = 0;

    let coordinates_map =
        create_coordinates_map("roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv");

    let mut current_position = 0;
    for c in directions.chars() {
        let next_position = find_nearest_waypoint(&coordinates_map, current_position, c);
        println!("next_position {}", next_position);
        result += (current_position as i32 - next_position as i32).abs();
        current_position = next_position;
        println!("current_position = {}", current_position);
    }

    return result;
}

fn main() {
    let result = solve("./src/bin/part1/input.txt");
    println!("{}", result);
}

#[cfg(test)]
#[test]
fn example_works() {
    // change second parameter accordingly
    assert_eq!(solve("./src/bin/part1/example.txt"), 0);
}
