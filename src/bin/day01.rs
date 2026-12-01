use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();
    let parsed_list = parse(&input);
    let data_collections = create_collection(parsed_list);
    let results = part_one(&data_collections);
    println!("Part 1: {}", results);
    let results_p2 = part_two(&data_collections);
    println!("Part 2: {}", results_p2);
}

fn parse(input: &str) -> Vec<&str>{
    input.lines().collect()
}

fn create_collection(input_list: Vec<&str>) -> HashMap<&str, i64>{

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

    let results = id_collections;

    results

}


fn part_one(id_collections: &HashMap<&str, i64>) -> i64{

    let mut sorted: Vec<_> = id_collections.iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let mut result = 1;

    for (key, _) in sorted.iter().take(3) {
        let key_int: i64 = key.parse().unwrap();
        result *= key_int;
    }

    result
}


fn part_two(id_collections: &HashMap<&str, i64>) -> i64{

    let mut sorted: Vec<_> = id_collections.iter().collect();

    sorted.sort_by(|a, b| a.1.cmp(b.1));

    let mut result = 1;

    for (key, _) in sorted.iter().take(3) {
        let key_int: i64 = key.parse().unwrap();
        result *= key_int;
    }

    result
}