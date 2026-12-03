use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::read_to_string,
};

fn main() {
    let filename = "./src/bin/day1/dusty_shed.txt";
    let n = 3;
    let mut map = HashMap::new();
    let mut tree_map: BTreeMap<i32, HashSet<i32>> = BTreeMap::new();
    let binding = read_to_string(filename).unwrap();
    for line in binding.lines() {
        let val = line.parse::<i32>().unwrap_or(0);
        map.entry(val).and_modify(|score| *score += 1).or_insert(1);
        if let Some(&score) = map.get(&val) {
            tree_map
                .entry(score)
                .and_modify(|v| {
                    v.insert(val);
                })
                .or_insert(HashSet::from([val]));
        }
    }
    let mut acc: HashSet<i32> = HashSet::new();
    if let Some((&k_last, _)) = tree_map.last_key_value() {
        for i in 1..k_last {
            if let Some(set_i) = tree_map.get(&i) {
                if let Some(set_ii) = tree_map.get(&(i + 1)) {
                    let diff: HashSet<i32> = set_i.difference(set_ii).copied().collect();
                    acc.extend(&diff);
                }
            }
            if acc.len() == n {
                let mut res = 1;
                for val in acc.iter() {
                    res = res * val;
                }
                println!("{:?}", res);
                break;
            }
        }
    }
}
