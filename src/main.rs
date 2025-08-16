// use std::collections::{HashMap, HashSet};

struct Solution {}

fn main() {
    println!("{}", Solution::maximum69_number(669));
}

impl Solution {
    pub fn maximum69_number(num: i32) -> i32 {

        let mut v:Vec<i32> = num.abs() // handle negatives
            .to_string()
            .chars()
            .map(|c| c.to_digit(10).unwrap() as i32)
            .collect();

        for n in v.iter_mut() {
            if *n == 6 {
                *n = 9;
                break;
            }
        }



        v.into_iter().fold(0, |acc, d| acc * 10 + d)

    }
}
