use std::fs;

fn count_from_position(matrix: &Vec<Vec<char>>, i: usize, j: usize, current_char: char, mut count: i32, direction: char) -> i32 {
    let next_char = match current_char {
        'X' => 'M',
        'M' => 'A',
        'A' => 'S',
        _ => '_',
    };

    // N
    if (direction == 'N' || current_char == 'X') && i > 0 && matrix[i - 1][j] == next_char {
        count = count_from_position(matrix, i - 1, j, next_char, count, 'N');
    }
    // S
    if (direction == 'S' || current_char == 'X') && i + 1 < matrix.len() && matrix[i + 1][j] == next_char {
        count = count_from_position(matrix, i + 1, j, next_char, count, 'S');
    }
    // W
    if (direction == 'W' || current_char == 'X') && j > 0 && matrix[i][j - 1] == next_char {
        count = count_from_position(matrix, i, j - 1, next_char, count, 'W');
    }
    // E
    if (direction == 'E' || current_char == 'X') && j + 1 < matrix[0].len() && matrix[i][j + 1] == next_char {
        count = count_from_position(matrix, i, j + 1, next_char, count, 'E');
    }

    // NW
    if (direction == '1' || current_char == 'X') && i > 0 && j > 0 && matrix[i - 1][j - 1] == next_char {
        count = count_from_position(matrix, i - 1, j - 1, next_char, count, '1');
    }
    // NE
    if (direction == '2' || current_char == 'X') && i > 0 && j + 1 < matrix[0].len() && matrix[i - 1][j + 1] == next_char {
        count = count_from_position(matrix, i - 1, j + 1, next_char, count, '2');
    }
    // SW
    if (direction == '3' || current_char == 'X') && i + 1 < matrix.len() && j > 0 && matrix[i + 1][j - 1] == next_char {
        count = count_from_position(matrix, i + 1, j - 1, next_char, count, '3');
    }
    // SE
    if (direction == '4' || current_char == 'X') && i + 1 < matrix.len() && j + 1 < matrix[0].len() && matrix[i + 1][j + 1] == next_char {
        count = count_from_position(matrix, i + 1, j + 1, next_char, count, '4');
    }

    if current_char == 'S' {
        return  count + 1;
    } else {
        return count;
    }
}

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut matrix : Vec<Vec<char>> = Vec::new();
    for line in input.lines() {
        let parsed_line = line
        .chars()
        .collect::<Vec<char>>();
        matrix.push(parsed_line);
    }

    for i in 0..matrix.len() {
        for j in  0..matrix[0].len() {
            if matrix[i][j] == 'X' {
                result += count_from_position(&matrix, i, j, 'X', 0, ' ');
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
    assert_eq!(solve("./src/bin/part1/example.txt"), 18);
}
