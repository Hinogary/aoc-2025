use store_interval_tree::IntervalTree;
use store_interval_tree::Interval;
use std::ops::Bound::*;

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut interval_tree = IntervalTree::<usize, ()>::new();
    let mut accumulator = 0;
    for line in stdin.lock().lines(){
        let content = line.unwrap();
        if content == ""{
            break
        }
        let [f, t] = content.split('-').map(|x| x.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        interval_tree.insert(Interval::new(Included(f), Included(t)), ());
    }

    //part 1
    /*
    for line in stdin.lock().lines(){
        let content = line.unwrap();
        if interval_tree.overlaps(&Interval::point(content.parse().unwrap())).is_some() {
            accumulator += 1;
        };
    }
    */

    //part 2
    let min: usize = match interval_tree.min().unwrap().low() {
        Included(x) => *x,
        _ => unreachable!(),
    };
    let max: usize = match interval_tree.max().unwrap().high() {
        Included(x) => *x,
        _ => unreachable!(),
    };
    let mut i = min;
    accumulator = 1;
    while let Some(min) = interval_tree.min(){
        let low = match min.low(){
            Included(x) => *x,
            _ => unreachable!(),
        };
        let high = match min.high(){
            Included(x) => *x,
            _ => unreachable!(),
        };
        if high > i && low <= i{
            accumulator += high - i;
            i = high;
        }else if high > i && low > i{
            i = high;
            accumulator += high - low + 1;
        }
        interval_tree.delete_min();
    }

    println!("{:?}", accumulator)
}
