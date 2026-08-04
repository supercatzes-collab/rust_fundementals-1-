use serde::{Serialize, Deserialize};
use std::{fs};
use crate::{helper_functions::*};
use rand::Rng;

pub fn serde() {
    let mut sheet: Vec<Account> = Vec::new();
    loop {
        let input = get_i32("exit[0] write[1] print[2]: ");
        let _state = State::Write;

        match input {
            0 => break,
            1 => sign_run(&mut sheet, State::Write),
            2 => sign_run(&mut sheet, State::Read),
            _ => println!("err"),
        }
    }   
}

enum State {
    Write,
    Read,
}

fn sign_run(sheet: &mut Vec<Account>, state: State) {
    match state {
        State::Write => {
            match sign_input(sheet) {
                Some(account) => {
                    sheet.push(account);
                    write(sheet);
                }
                None => println!("hell"),
            }
        }
        State::Read => show(state),
    }
}

fn sign_input(_sheet: &mut Vec<Account>) -> Option<Account> {
    let name = get_input_string("Item: ");
    let password = get_input_string( "State: ");
    let id = rand::thread_rng().gen_range(1..=99);
    Some(Account::new(id, name, password))
}

fn show(_state: State) {
    match read() {
        Ok(acccounts) => println!("sheet {:?}", acccounts),
        Err(e) => println!("error {}", e),
    }
}

fn read() -> Result<Vec<Account>, Box<dyn  std::error::Error>> {
    let data = fs::read_to_string("Accounts.json")?;
    let accounts: Vec<Account> = serde_json::from_str(&data)?;
    Ok(accounts)
}

fn write(sheet: &mut Vec<Account>) {
    match serde_json::to_string(&sheet) {
        Ok(json) => {
            match fs::write("Accounts.json", json) {
                Ok(_) => println!("saved!"),
                Err(e) => println!("failed to write {}", e),
            }
        }
        Err(e) => println!("failed to located {}", e),
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Account {
    id: i32,
    name: String,
    password: String,
}

impl Account {
    fn new(id: i32, name: String, password: String) -> Self {
        Account {id, name, password}
    }
}