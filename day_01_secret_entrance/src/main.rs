use std::io::{self, BufRead};
use regex::Regex;

fn main() {
    let mut position: isize = 50;
    let stdin = io::stdin();
    let re = Regex::new(r"^(L|R)(\d+)$").unwrap();
    let mut opened: isize = 0;
    for line in stdin.lock().lines(){
        match line {
            Ok(content) => {
                if let Some(caps) = re.captures(&content){
                    let negative = &caps[1] == "L";
                    let n = caps[2].parse::<isize>().unwrap();
                    position += if negative {-n} else {n};
                    position %= 100;
                    if position < 0 {
                        position += 100;
                    }
                    if position == 0 {
                        opened += 1;
                    }
                }
            }
            Err(e) => eprintln!("Error reading line: {}", e),
        }
    }
    println!("opened vault: {}", opened);
}
