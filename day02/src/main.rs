use std::fs::File;
use std::io::Read;

fn main() {
    part1();
}

fn part1() {
    let mut file = File::open("input.txt").unwrap();

    let mut path = String::new();
    file.read_to_string(&mut path).unwrap();

    let mut track = "roygbv".chars().cycle().enumerate().skip(1);
    let mut last = None;
    for waypoint in path.chars() {
        last = track.find(|p| p.1 == waypoint);
    }

    println!("{}", last.unwrap().0);
}
