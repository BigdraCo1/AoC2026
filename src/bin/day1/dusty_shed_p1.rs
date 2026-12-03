use std::{
    collections::{BTreeMap, HashMap},
    fs::read_to_string,
};

fn main() {
    let filename = "./src/bin/day1/dusty_shed.txt";
    let n = 3;
    let mut map = HashMap::new();
    let mut tree_map: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    let binding = read_to_string(filename).unwrap();
    for line in binding.lines() {
        let val = line.parse::<i32>().unwrap_or(0);
        map.entry(val).and_modify(|score| *score += 1).or_insert(1);
        if let Some(&score) = map.get(&val) {
            tree_map
                .entry(score)
                .and_modify(|v| v.push(val))
                .or_insert(vec![val]);
        }
    }

    for (_, value) in tree_map.iter().rev() {
        let mut acc = 1;
        if value.len() == n {
            for v in value {
                acc = acc * v;
            }
            println!("{:?}", acc);
            break;
        }
    }
}
