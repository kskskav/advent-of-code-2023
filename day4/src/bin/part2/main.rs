use std::fs;
use regex::Regex;

fn find_multiple_matches(regex: Regex, mut input: String) -> i32{
    let mut mattch = regex.find(&input);
    let mut count = 0;
    while mattch.is_some() {
        count += 1;
        input.replace_range(..mattch.unwrap().start() + 1, "");
        mattch = regex.find(&input);
    }
    return count;
}

fn solve(file_path: &str) -> i32 {
    let input = fs::read_to_string(file_path).unwrap();
    let schemes = Vec::from([
        // M.S
        // .A.
        // M.S
        Regex::new(r"M(.)S(.|\n){139}A(.|\n){139}M(.)S").unwrap(),
        // S.M
        // .A.
        // S.M
        Regex::new(r"S(.)M(.|\n){139}A(.|\n){139}S(.)M").unwrap(),
        // M.M
        // .A.
        // S.S
        Regex::new(r"M(.)M(.|\n){139}A(.|\n){139}S(.)S").unwrap(),
        // S.S
        // .A.
        // M.M
        Regex::new(r"S(.)S(.|\n){139}A(.|\n){139}M(.)M").unwrap(),
    ]);
    let mut result = 0;
    for regex in  schemes {
        result += find_multiple_matches(regex, input.clone());
    }
    return result;
}

fn main() {
    let  result = solve("./src/bin/part2/input.txt");
    println!("{}", result);
}