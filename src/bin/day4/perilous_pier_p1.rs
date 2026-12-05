use std::fs::read_to_string;

fn main() {
    let filename = "./src/bin/perilous_pier.txt";
    let content = read_to_string(filename).unwrap_or(String::from(""));
    let mut acc = 0;
    for line in content.lines() {
        let mut v_line: Vec<u8> = Vec::from(line);
        let mut mask: Vec<usize> = vec![];
        let mut stride = 1;
        let mut c_index = 0;
        let mut pair_index = c_index + stride;
        loop {
            if pair_index >= v_line.len() || c_index >= v_line.len() {
                acc += stride;
                break;
            }
            if v_line[c_index] != v_line[pair_index] {
                if v_line[c_index] == 63 {
                    v_line[c_index] = v_line[pair_index];
                    mask.push(c_index);
                    c_index += 1;
                } else if v_line[pair_index] == 63 {
                    v_line[pair_index] = v_line[c_index];
                    mask.push(pair_index);
                    c_index += 1;
                } else {
                    for x in mask.iter() {
                        v_line[*x] = 63;
                    }
                    stride += 1;
                    c_index = 0;
                    mask = vec![];
                }
            } else {
                c_index += 1;
            }
            pair_index = c_index + stride;
        }
        println!("{:?} : {}", v_line, stride);
    }
    println!("{acc}");
}
