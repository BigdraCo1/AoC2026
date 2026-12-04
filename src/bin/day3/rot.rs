use std::fs::read_to_string;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

fn main() {
    let filename = "./src/bin/day3/foggy_forest_test_3.txt";
    let content = read_to_string(filename).unwrap_or(String::from(""));
    let sz = content.lines().next().unwrap().len();
    let mut row = vec![b'.'; sz];
    row.push(b'\n');
    let mut grid: Vec<Vec<u8>> = vec![row.clone(); sz];
    let mut stdout = io::stdout();
    for t in 0..sz - 1 {
        let last = sz - 1;
        let top_left = (t, 0);
        let top_right = (last, t);
        let bottom_left = (0, last - t);
        let bottom_right = (last - t, last);
        for (y, item) in grid.iter_mut().enumerate() {
            for (x, c) in item.iter_mut().enumerate() {
                if (x == top_left.0 && y == top_left.1)
                    || (x == top_right.0 && y == top_right.1)
                    || (x == bottom_left.0 && y == bottom_left.1)
                    || (x == bottom_right.0 && y == bottom_right.1)
                {
                    *c = b'#'
                }
            }
        }
        if t > 0 {
            print!("\x1b[{sz}A\r");
        }
        for it in grid.iter() {
            for t in it.iter() {
                print!("{}", *t as char);
            }
        }
        stdout.flush().unwrap();
        thread::sleep(Duration::from_millis(500));
        grid = vec![row.clone(); sz];
    }
}
