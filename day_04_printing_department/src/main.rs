use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut map: Vec::<Vec<bool>> = Vec::new();
    let mut accumulator: usize = 0;
    for line in stdin.lock().lines(){
        let mut vec = Vec::new();
        for ch in line.unwrap().chars(){
            vec.push(ch=='@');
        }
        map.push(vec);
    }
    let investigate = |x: usize, y: usize, map: &Vec<Vec<bool>>| {
        let mut n = 0;
        if x > 0 {
            if y > 0 {
                if map[x - 1][y - 1]{
                    n += 1;
                }
            }
            if map[x - 1][y] {
                n += 1;
            }
            if y < map[0].len() - 1 {
                if map[x - 1][y + 1]{
                    n += 1;
                }
            }
        }
        if y > 0 {
            if map[x][y - 1]{
                n += 1;
            }
        }
        if y < map[0].len() - 1 {
            if map[x][y + 1]{
                n += 1;
            }
        }
        if x < map.len() - 1 {
            if y > 0 {
                if map[x + 1][y - 1]{
                    n += 1;
                }
            }
            if map[x + 1][y] {
                n += 1;
            }
            if y < map[0].len() - 1 {
                if map[x + 1][y + 1]{
                    n += 1;
                }
            }
        }
        return n
    };
    loop{
        let on_loop_start_acc = accumulator;
        for x in 0..map.len() {
            for y in 0..map[0].len() {
                if map[x][y] && investigate(x, y, &map) < 4 {
                    accumulator += 1;
                    map[x][y] = false;
                }
            }
        }
        if accumulator == on_loop_start_acc{
            break
        }
    }
    println!("{}", accumulator)
}
