use std::fs::File;
use std::io::Read;

fn main() {
    part1();
    part2();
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

fn part2() {
    let mut file = File::open("input.txt").unwrap();

    let mut path = String::new();
    file.read_to_string(&mut path).unwrap();
    let mut potential_path = path.chars().collect::<Vec<_>>();

    fn atoi(a: char) -> i32 {
        match a {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => !unreachable!("oh no"),
        }
    }

    fn dist(a: char, b: char) -> i32 {
        let d = atoi(b) - atoi(a);
        if d < 1 { d + 6 } else { d }
    }

    let mut path = vec!['r'];
    while !potential_path.is_empty() {
        let b = potential_path
            .iter()
            .enumerate()
            .max_by(|a, b| {
                dist(*path.last().unwrap(), *a.1).cmp(&dist(*path.last().unwrap(), *b.1))
            })
            .unwrap();
        path.push(*b.1);
        potential_path.remove(b.0);
    }

    let mut track = "roygbv".chars().cycle().enumerate();
    let mut last = None;
    for waypoint in path.into_iter() {
        last = track.find(|p| p.1 == waypoint);
    }

    println!("{}", last.unwrap().0);
}
