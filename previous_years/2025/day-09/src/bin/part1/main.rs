use std::{cmp, fs};

fn solve(file_path: &str) -> i128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut largest_area = 0;
    
    let mut coordinates: Vec<(i128, i128)> = Vec::new();
    for line in input.lines() {
        let coordinate = line.split(",").map(|x| x.parse::<i128>().unwrap()).collect::<Vec<i128>>();

        for other_coordinate in coordinates.iter() {
            let one_side = ((coordinate[0] - other_coordinate.0).abs() + 1);
            let second_side = ((coordinate[1] - other_coordinate.1).abs() + 1);
            let area =  one_side * second_side;
            largest_area = cmp::max(area, largest_area);
            println!("coordinate {:?} other coordinate {:?} largest area {} first side {} second side {}", coordinate, other_coordinate, area, one_side, second_side);
        }

        coordinates.push((coordinate[0], coordinate[1]));
    }

    return largest_area;
}

fn main() {
    let  result = solve("./src/bin/part1/input.txt");
    println!("{}", result);
}
