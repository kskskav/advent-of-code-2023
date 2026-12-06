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
    let middle_point_index = coordinates.binary_search_by(|&probe| probe.cmp(&current_position));
    if let Ok(middle_point_index) = middle_point_index {
        return coordinates[middle_point_index + 1];
    } else {
        return coordinates[middle_point_index.unwrap_err()];
    }
}

fn count_directions(input: &str) -> HashMap<char, i32> {
    let mut result = HashMap::new();
    for c in input.chars() {
        if let Some(coordinates_for_this_c) = result.get_mut(&c) {
            *coordinates_for_this_c += 1;
        } else {
            result.insert(c, 1);
        }
    }
    result
}

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let directions = input.lines().next().unwrap();
    let mut result = 0;

    let map_str = &"roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv".repeat(1000);
    let coordinates_map =
        create_coordinates_map(map_str);

    let mut current_position = 0;
    let mut directions = count_directions(directions);
        while !directions.is_empty() {
        let possible_next_chars = directions.keys();
        let mut max_distance = 0;
        let mut next_position = 0;
        let mut next_char = '-';
        for possible_next_char in possible_next_chars {
            let possible_next_position = find_nearest_waypoint(&coordinates_map, current_position, *possible_next_char);
            let possible_distace = (current_position as i32 - possible_next_position as i32).abs();
            if max_distance < possible_distace {
                max_distance = possible_distace;
                next_position = possible_next_position;
                next_char = *possible_next_char;
            }
        }

        let next_char_count = *directions.get(&next_char).unwrap();
        *directions.get_mut(&next_char).unwrap() = next_char_count - 1;
        if *directions.get(&next_char).unwrap() == 0 {
            directions.remove(&next_char);
        }
        result += max_distance;
        current_position = next_position;
    }

    return result;
}

fn main() {
    let result = solve("./src/bin/part2/input.txt");
    println!("{}", result);
}
