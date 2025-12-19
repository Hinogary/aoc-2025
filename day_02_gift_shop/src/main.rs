use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut accumulator: usize = 0;
    for line in stdin.lock().lines(){
        let content = line.unwrap();
        let vec: Vec<[usize; 2]> = content.split(',').map(|x| x.split('-').map(|x| x.parse::<usize>().unwrap()).collect::<Vec<_>>().try_into().unwrap()).collect();
        for [f, t] in &vec{
            let mut f_str = format!("{}", f);
            let len = f_str.len();
            if len % 2 != 0 {
                f_str = format!("1{}",
                    (0..len).into_iter().map(|_| '0').collect::<String>(),
                );
            }
            let len = f_str.len();
            let left_half = &f_str[..len/2].parse::<usize>().unwrap();
            let right_half = &f_str[len/2..].parse::<usize>().unwrap();

            let f = if left_half < right_half {
                left_half + 1
            } else {
                *left_half
            };
            let mut t_str = format!("{}", t);
            let len = t_str.len();
            if len % 2 != 0 {
                t_str = format!("{}",
                    (0..len-1).into_iter().map(|_| '9').collect::<String>(),
                );
            }
            let len = t_str.len();
            let left_half = &t_str[..len/2].parse::<usize>().unwrap();
            let right_half = &t_str[len/2..].parse::<usize>().unwrap();
            let t = if left_half > right_half {
                left_half - 1
            } else {
                *left_half
            };
            for i in f..=t {
                accumulator += format!("{}{}", i, i).parse::<usize>().unwrap();
            }
        }
    }
    println!("{}", accumulator);
}
