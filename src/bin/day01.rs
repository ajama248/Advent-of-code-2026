use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();
    let parsed_list = parse(&input);
    let results = part_one(parsed_list);
    println!("Part 1: {}", results);
}

fn parse(input: &str) -> Vec<&str>{
    input.lines().collect()
}


fn part_one(input_list: Vec<&str>) -> i64{

    let mut id_collections = HashMap::new();

    for element in input_list {

        if id_collections.contains_key(element){
            let value = id_collections[element];

            id_collections.insert(element, value + 1);
        }
        else{
            id_collections.insert(element, 1);
        }

    }

    let mut sorted: Vec<_> = id_collections.iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let mut result = 1;

    for (key, _) in sorted.iter().take(3) {
        let key_int: i64 = key.parse().unwrap();
        result *= key_int;
    }

    result
}