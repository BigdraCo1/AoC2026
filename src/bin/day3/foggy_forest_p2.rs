use std::fs::read_to_string;

fn check_points(top_left: u8, top_right: u8, bottom_left: u8, bottom_right: u8) -> bool {
    [top_left, top_right, bottom_left, bottom_right] == [b'#'; 4]
}

fn main() {
    let filename = "./src/bin/day3/foggy_forest.txt";
    let content = read_to_string(filename).unwrap_or(String::from(""));
    let mut grid: Vec<Vec<u8>> = Vec::new();
    let sz = content.lines().next().unwrap().len();
    let mut c_sz = sz;
    for line in content.lines() {
        grid.push(line.as_bytes().to_vec());
    }
    let mut acc = 0;
    while c_sz > 1 {
        let mut c_row = 0;
        while c_row + c_sz - 1 < sz {
            let mut c_col = 0;
            while c_col + c_sz - 1 < sz {
                for t in 0..c_sz - 1 {
                    if check_points(
                        grid[c_row][c_col + t],
                        grid[c_row + t][c_col + c_sz - 1],
                        grid[c_row + c_sz - 1 - t][c_col],
                        grid[c_row + c_sz - 1][c_col + c_sz - 1 - t],
                    ) {
                        acc += 1;
                    }
                }
                c_col += 1;
            }
            c_row += 1;
        }
        c_sz -= 1;
    }
    println!("acc: {:?}", acc);
}
