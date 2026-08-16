use crate::helper_functions::*;


pub fn play_1() {
    let input = get_i32("input: [1] [2] [3]: ");

    match input {
        1 => pattern(),
        2 => factorial(),
        3 => something(),
        _ => println!("Other"),
    }
}

fn pattern() {
    let mut empty: Vec<String> = vec![];
    let mut filled: Vec<i32> = vec![];
    let input = get_i32("input number: ");

    for _ in 0..input {
    empty.push("".to_string());
    }

    let mut i = 1;
    
    while filled.len() < input as usize {
        filled.push(i);
        empty.pop();
        println!("{:?} {:?}", empty, filled);    
        i += 1;
    }

    while filled.len() > 1 {
        filled.pop();
        empty.push("".to_string());
        println!("{:?} {:?}", empty, filled);
    }
}

fn factorial() {
    let input = get_i32("number: ");

    let mut stuff: Vec<i32> = vec![];
    for i in 1..=input {
        stuff.push(i);
    }
    let sum: i32 = stuff.iter().sum();
    println!("sum {}", sum);
}

fn something() {
    let test: u32 = generic_int("insert int: ");
    let output: u32 = test + 5;
    println!("{} + {} = {}", test, 5, output);
}


