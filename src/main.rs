
mod helper_functions;
use crate::helper_functions::*;
mod projects;
use projects::*;
fn main() {
    loop {
        let input = get_i32("exit[0] bank[1] shape[2] game[3] serde[4] word_counter[5] ecs[6] stuff[7] game of life[8] logic_parser[9]: ");

        match input {
            0 => return,
            1 => bank(),
            2 => shape_menu(),
            3 => game_menu(),
            4 => serde(),
            5 => word(),
            6 => ecs(),
            7 => play_1(),
            8 => game_of_life(),
            9 => logical_parser(),
            _ => println!("end"),
        }
    }
}


// cargo run --bin main