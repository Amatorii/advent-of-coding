use std::env;
use std::fs;
use std::collections::BTreeMap;

fn main() {
    let path = r"H:\Documents\CodingStuff\AdventOfCoding\advent-of-coding\day-one\src\ids.txt";
    let contents = fs::read_to_string(path)
        .expect("Should be a list of numbers");

    let mut id_collection: BTreeMap<usize, usize> = BTreeMap::new();

    for entry in contents.split_whitespace(){
        let id: usize = entry.parse().unwrap();
        *id_collection.entry(id).or_insert(0) += 1;
    }

    let sorted_map: BTreeMap<usize, usize> = id_collection.iter().map(|(k, v)| ((*k) + (*v * 10000), *k)).collect();

    for (entry, count) in &sorted_map {
        println!("{entry} : {count}");
    }
    let answer: usize = sorted_map.values().take(3).product();
    println!("{answer}");
}
