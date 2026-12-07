use std::collections::HashSet;
use crate::Operation::{Append,Multiply,Divide,Replace,Oct,Bksp};
use regex::Regex;

#[derive(Clone, Copy)]
pub enum Operation {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(u32,u32),
    Oct,
    Bksp,
}

fn main() {
    //find_numbers();
    find_nums_to();
}

fn find_numbers() {
    let mut reachable: HashSet<i32> = HashSet::from([0]);
    let mut current: HashSet<i32> = HashSet::from([0]);
    let input = "[oct] [bksp] [0->2] [*7] [9] [/2] [8] [1->9] [*5]";
    let operations: Vec<Operation> = build_operations(input);
    
    for _ in 0..3 {
        let mut next = HashSet::new();
        for &start_num in current.iter() {
            for &op in &operations {

                let mut num = start_num;

                match op {
                   Append(x) =>  num = num * 10 + x,
                   Multiply(x) => num *= x,
                   Divide(x) => num /= x,
                   Replace(x,y) => num = replace(num, (x,y)),
                   Oct => num = oct(num),
                   Bksp => num /= 10,
                }

                if reachable.insert(num) {
                    next.insert(num);
                }
            }
        }
        current = next;
    }
    let mut total = 0;
    for &i in reachable.iter() {
        total += i;
        println!("{i}");
    }

    println!("Total is: {total}");

}

fn find_nums_to() {
    let mut reachable: HashSet<i32> = HashSet::from([0]);
    let mut current: HashSet<i32> = HashSet::from([0]);
    let input = "[oct] [bksp] [0->2] [*7] [9] [/2] [8] [1->9] [*5]";
    let operations: Vec<Operation> = build_operations(input);
    
    while !current.is_empty() {
        let mut next = HashSet::new();
        for &start_num in current.iter() {
            for &op in &operations {

                let mut num = start_num;

                match op {
                   Append(x) =>  num = num * 10 + x,
                   Multiply(x) => num *= x,
                   Divide(x) => num /= x,
                   Replace(x,y) => num = replace(num, (x,y)),
                   Oct => num = oct(num),
                   Bksp => num /= 10,
                }

                if (0..10000).contains(&num) && reachable.insert(num) {
                    next.insert(num);
                }
            }
        }
        current = next;
    }
    let mut total = 0;
    for &i in reachable.iter() {
        total += i;
        println!("{i}");
    }

    println!("Total is: {total}");

}

fn replace(num: i32, replacement: (u32,u32)) -> i32 {

    let num_str = format!("{num}");

    let x_char = char::from_digit(replacement.0, 10).unwrap();
    let y_char = char::from_digit(replacement.1, 10).unwrap();

    let result_str = num_str.replace(x_char, &y_char.to_string());

    let result: i32 = result_str.parse().unwrap();
    println!("Replaced {0} with {1} in {num}",replacement.0,replacement.1);
    println!("Produced: {result}");

    result

}

fn oct(input: i32) -> i32 {

    let mod_input = format!("{:o}", input);

    let result: i32 = mod_input.parse().unwrap();

    result
}


fn build_operations(input: &str) -> Vec<Operation> {

    input.split_whitespace()
        .map(|s| s.trim_matches(['[',']']))
        .map(parse_operation).collect()

}

fn parse_operation(button: &str) -> Operation {
    match button {
        "oct" => Operation::Oct,
        "bksp" => Operation::Bksp,
        _ => {
            if let Some(x) = button.strip_prefix('*') {
                Operation::Multiply(x.parse().unwrap())
            } else if let Some(x) = button.strip_prefix('/') {
                Operation::Divide(x.parse().unwrap())
            } else if let Some((x,y)) = button.split_once("->") {
                Operation::Replace(x.parse().unwrap(), y.parse().unwrap())
            } else {
                Operation::Append(button.parse().unwrap())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_octo() {
        let input = 15;

        let result = oct(input);

        assert_eq!(result,17)
    }

    #[test]
    fn test_replacement() {
        let initial = 81;
        let result = replace(initial, (1,9));

        assert_eq!(result, 89);

    }

    #[test]
    fn test_parse() {
        _ = build_operations("[*9] [1->3]");
    }
}