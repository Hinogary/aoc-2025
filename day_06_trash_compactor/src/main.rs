use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut accumulator = 0;
    let mut numbers: Vec<Vec<usize>> = Vec::new();
    let mut operations: String = String::new();
    for line in stdin.lock().lines(){
        let contents: String = line.unwrap().into();
        let first_char = contents.chars().next();
        if first_char == Some('*') || first_char == Some('+'){
            operations = contents;
            break
        }
        let array = contents.trim()
            .split(' ')
            .filter(|s| !s.is_empty())
            .map(|x| x.parse().unwrap())
            .collect::<Vec<usize>>();
        numbers.push(array);
    }
    let operations = operations.split(' ').filter(|s|!s.is_empty()).collect::<Vec<&str>>();
    for i in 0..operations.len(){
        let operation = operations[i];
        accumulator += match operation{
            "*" => {
                let mut acc = 1;
                for j in 0..numbers.len(){
                    acc *= numbers[j][i];
                }
                acc
            },
            "+" => {
                let mut acc = 0;
                for j in 0..numbers.len(){
                    acc += numbers[j][i];
                }
                acc
            },
            _ => unreachable!(),
        };
    }
    println!("{}", accumulator)
}
