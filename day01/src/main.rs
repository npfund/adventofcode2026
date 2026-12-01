use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    part1();
    part2();
}

fn part1() {
    let file = BufReader::new(File::open("input.txt").unwrap());

    let counts: HashMap<String, i32> = file.lines().fold(HashMap::new(), |mut acc, line| {
        let line = line.unwrap();

        *acc.entry(line).or_default() += 1;

        acc
    });

    let mut counts = counts.iter().collect::<Vec<_>>();

    counts.sort_by(|a, b| a.1.cmp(b.1).reverse());

    let top = counts.iter().take(3).collect::<Vec<_>>();

    let answer = top
        .iter()
        .fold(1, |acc, t| acc * t.0.parse::<i32>().unwrap());

    println!("{answer}");
}

fn part2() {
    let file = BufReader::new(File::open("input.txt").unwrap());

    let counts: HashMap<String, i32> = file.lines().fold(HashMap::new(), |mut acc, line| {
        let line = line.unwrap();

        *acc.entry(line).or_default() += 1;

        acc
    });

    let mut counts = counts.iter().collect::<Vec<_>>();

    counts.sort_by(|a, b| a.1.cmp(b.1));

    let top = counts.iter().take(3).collect::<Vec<_>>();

    let answer = top
        .iter()
        .fold(1, |acc, t| acc * t.0.parse::<i32>().unwrap());

    println!("{answer}");
}
