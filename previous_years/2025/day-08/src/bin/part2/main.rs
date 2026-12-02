use core::borrow;
use std::{collections::BTreeSet, fs};
use std::cmp::Ordering;
use union_find::{QuickFindUf, QuickUnionUf, UnionByRank, UnionBySize, UnionFind};

#[derive(Debug)]
struct Distance {
    a: (i128, i128, i128),
    b: (i128, i128, i128),
    distance: i128
}

impl Ord for Distance {
    fn cmp(&self, other: &Self) -> Ordering {
        self.distance.cmp(&other.distance)
            .then(self.a.cmp(&other.a))
            .then(self.b.cmp(&other.b))
    }
}

impl PartialEq for Distance {
    fn eq(&self, other: &Self) -> bool {
        self.distance == other.distance &&
        self.a == other.a &&
        self.b == other.b
    }
}

impl Eq for Distance {}

impl PartialOrd for Distance {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn solve(file_path: &str) -> i128 {
    let input = fs::read_to_string(file_path).unwrap();
    let mut result = 0;
    
    let mut boxes = Vec::new();
    for line in input.lines() {
        let coordinate = line.split(",").map(|x| x.parse::<i128>().unwrap()).collect::<Vec<i128>>();
        boxes.push((coordinate[0], coordinate[1], coordinate[2]));
    }

    let mut distances = BTreeSet::new();
    for i in 0..boxes.len() {
        for j in i+1..boxes.len() {
            let box1 = boxes[i];
            let box2 = boxes[j];
            let distance = (box1.0 - box2.0).abs().pow(2) + (box1.1 - box2.1).abs().pow(2) + (box1.2 - box2.2).abs().pow(2);
            distances.insert(Distance { a: box1, b: box2, distance });
        }
    }

    let mut connections = QuickFindUf::<UnionByRank>::new(boxes.len());
    let mut max_size = 1;
    let mut last_pair = ((0,0,0), (0,0,0));
    while max_size != boxes.len() {
        let entry = distances.pop_first().unwrap();
        last_pair = (entry.a, entry.b);
        let index_of_a = boxes.iter().position(|&x| x == entry.a).unwrap();
        let index_of_b = boxes.iter().position(|&x| x == entry.b).unwrap();
        connections.union(index_of_a, index_of_b);

        let mut counts = vec![0; boxes.len()];
        for i in 0..boxes.len() {
            let parent = connections.find(i);
            counts[parent] += 1;
        }

        counts.sort();
        max_size = counts[boxes.len() - 1];

    }


    return last_pair.0.0 * last_pair.1.0;
}

fn main() {
    let  result = solve("./src/bin/part2/input.txt");
    println!("{}", result);
}

#[cfg(test)]
#[test]
fn example_works() {
    // change second parameter accordingly 
    assert_eq!(solve("./src/bin/part2/example.txt"), 25272);
}
