use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    part1();
    part2();
}

fn part1() {
    let file = BufReader::new(File::open("input.txt").unwrap());

    let size = 141;
    let mut forest = HashMap::new();
    for (y, line) in file.lines().map(|l| l.unwrap()).enumerate() {
        for (x, space) in line.chars().enumerate() {
            forest.insert((x, y), space);
        }
    }

    let mut squares = 0;
    for y in 0..size {
        for x in 0..size {
            let space = forest.get(&(x, y)).unwrap();
            if *space == '#' {
                for d in 1..(size - x) {
                    let ur = forest.get(&(x + d, y)).copied().unwrap_or_default();
                    let dr = forest.get(&(x + d, y + d)).copied().unwrap_or_default();
                    let dl = forest.get(&(x, y + d)).copied().unwrap_or_default();

                    if ur == '#' && dr == '#' && dl == '#' {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("{squares}");
}

fn part2() {
    let file = BufReader::new(File::open("input.txt").unwrap());

    let size: i32 = 141;
    let mut forest = HashMap::new();
    for (y, line) in file.lines().map(|l| l.unwrap()).enumerate() {
        for (x, space) in line.chars().enumerate() {
            forest.insert((x as i32, y as i32), space);
        }
    }

    let mut squares = 0;
    for y in 0..size {
        for x in 0..size {
            let space = forest.get(&(x, y)).unwrap();
            if *space == '#' {
                for dy in 0..(size - y) {
                    for dx in 1..(size - x) {
                        let ur = forest.get(&(x + dx, y + dy)).copied().unwrap_or_default();
                        let dr = forest
                            .get(&(x + dx - dy, y + dy + dx))
                            .copied()
                            .unwrap_or_default();
                        let dl = forest.get(&(x - dy, y + dx)).copied().unwrap_or_default();

                        if ur == '#' && dr == '#' && dl == '#' {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{squares}");
}
