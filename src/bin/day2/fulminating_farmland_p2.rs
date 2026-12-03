use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let filename = "./src/bin/day2/fulminating_farmland.txt";
    let content = read_to_string(filename).unwrap_or(String::from(""));
    let str_content = content.as_str();
    let field = "roygbv";
    let mut chars = field.chars();
    let mut c_chars = field.chars().cycle();
    let mut p_chars = str_content.trim().chars();
    let mut count_ch: HashMap<char, u32> = HashMap::new();
    while let Some(p) = p_chars.next() {
        count_ch.entry(p).and_modify(|v| *v += 1).or_insert(1);
    }
    let sz = field.len();
    let mut ct = 0;
    let mut rearrage_s = String::new();
    while ct < sz {
        match ct {
            0 => {
                if let Some(front) = chars.next() {
                    if let Some(val) = count_ch.get(&front) {
                        rearrage_s.extend(std::iter::repeat_n(front, *val as usize));
                    }
                }
            }
            _ => {
                if let Some(last) = chars.next_back() {
                    if let Some(val) = count_ch.get(&last) {
                        rearrage_s.extend(std::iter::repeat_n(last, *val as usize));
                    }
                }
            }
        }
        ct += 1;
    }
    let mut first = true;
    let mut dist = 0;
    let arraged_p_chars = rearrage_s.as_str();
    let mut pp_chars = arraged_p_chars.chars();
    let mut p = pp_chars.next().unwrap();
    while let Some(c) = c_chars.next() {
        if !first {
            if c == p {
                match pp_chars.next() {
                    Some(next_p) => p = next_p,
                    None => break,
                }
            }
        }
        dist = dist + 1;
        first = false;
    }
    println!("{:?}", dist);
    println!("{:?}", arraged_p_chars);
}
