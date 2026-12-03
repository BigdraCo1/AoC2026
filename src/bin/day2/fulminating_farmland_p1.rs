use std::fs::read_to_string;

fn main() {
    let filename = "./src/bin/day2/fulminating_farmland.txt";
    let content = read_to_string(filename).unwrap_or(String::from(""));
    let str_content = content.as_str();
    let mut c_chars = "roygbv".chars().cycle();
    let mut p_chars = str_content.trim().chars();
    let mut p = p_chars.next().unwrap();
    let mut first = true;
    let mut dist = 0;
    while let Some(c) = c_chars.next() {
        println!("{c}, {p}");
        if !first {
            if c == p {
                println!("Match!");
                match p_chars.next() {
                    Some(next_p) => p = next_p,
                    None => break,
                }
            }
        }
        println!("{:?}", dist);
        dist = dist + 1;
        first = false;
    }
    println!("{:?}", dist);
}
