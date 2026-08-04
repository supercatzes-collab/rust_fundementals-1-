use crate::helper_functions::*;
use std::collections::HashMap;
use rand::Rng;

pub fn game_menu() {
    //We store the rooms within a vec inside the "World" struct.
    //They also have their own HashMaps storing direction and index of the next room.
    let mut world = World {
        rooms: vec![
            Room { name: "Jail".to_string(), item: Vec::new(), enemy: None, exits: HashMap::new() },
            Room { name: "dungeon".to_string(), item: Vec::new(), enemy: None, exits: HashMap::new() },
            Room { name: "dog room".to_string(), item: Vec::new(), enemy: Some(Enemy { name: "Cringus".to_string(), hp: 30, attack: 10 }), exits: HashMap::new() },
            Room { name: "master of dog".to_string(), item: Vec::new(), enemy: Some(Enemy { name: "Noitro".to_string(), hp: 20, attack: 30 }), exits: HashMap::new() },
            Room { name: "throne room".to_string(), item: vec![Item { name: "crown".to_string() }], enemy: Some(Enemy { name: "King watsurious".to_string(), hp: 10, attack: 50 }), exits: HashMap::new() },
        ],
    };

    //hardcoded rooms so that the room that the player starts in already exist.
    world.rooms[0].exits.insert(Direction::North, 1); //jail room -> dungeon
    world.rooms[1].exits.insert(Direction::East, 2);  //dungeon -> dog room
    world.rooms[2].exits.insert(Direction::East, 3);  //dog room -> master of dog    
    world.rooms[3].exits.insert(Direction::South, 1); //master of dog -> dungeon
    world.rooms[1].exits.insert(Direction::West, 4);  //dungeon -> throne room
    world.rooms[4].exits.insert(Direction::North, 1); //throne room -> dungeon

    let mut game_state = GameState::Exploring;

    //The player starts in room1 where the only direction is to go north to room2 with index 1.
    let mut player  = Player {
        current_room: 0,
        hp: 100,
        inventory: Vec::new(),
    };

    loop {
        match game_state {
        GameState::Exploring => explore(&mut player, &mut world, &mut game_state),
        GameState::InCombat => in_combat(&mut player, &mut world, &mut game_state),
        GameState::GameOver => {break;},
        GameState::Victory => {println!("watsurious"); break;},
        }
    }
}

//Looks for the index of the room inside the vec. (Within the world struct)
//Then we open the HashMap (exits is the HashMap) then looks up the direction enum inside the hashmap which returns and Option<> value.
//If it does exist then we change the room of the Player struct.
//Otherwise we don't
fn move_player(player: &mut Player, world: &World, direction: Direction, game_state: &mut GameState) {
    let exit = world.rooms[player.current_room].exits.get(&direction); 
    if let Some(&next_room) = exit {                                          
        player.current_room = next_room;
        println!("You are now in: {}", world.rooms[player.current_room].name);
        if world.rooms[player.current_room].enemy.is_some() {
            *game_state = GameState::InCombat; //Since we passed game state as a mutable reference we have to deference it using an asterisk to change value of GameState instead of changing the value stored in the reference.
        } 
    } else {
        println!("No exit that way!");                                                
    }
}

fn in_combat(player: &mut Player, world: &mut World, game_state: &mut GameState) {
    if let Some(mut enemy) = world.rooms[player.current_room].enemy.take() {
        let enemy_damage = rand::thread_rng().gen_range(1..=enemy.attack);
        let player_damage = rand::thread_rng().gen_range(0..=50);

        enemy.hp -= player_damage;
        player.hp -= enemy_damage;
        println!("You deal {} damage to {}!", player_damage, enemy.name);
        println!("{} deals {} damage to you!", enemy.name, enemy_damage);
        println!("Enemy HP: {}", enemy.hp);
        println!("Your HP: {}", player.hp);
        
        if enemy.hp <= 0 {
            loot(player, world);
            println!("{} died.", enemy.name);
            if player.current_room == 4 {
                *game_state = GameState::Victory;
            } else {
                world.rooms[player.current_room].enemy = Some(enemy);
                *game_state = GameState::Exploring;
            }
        }

        if player.hp <= 0 {
            println!("failure.");
            *game_state = GameState::GameOver;
        }
    } else {
        *game_state = GameState::Exploring;
    }
}

fn loot(player: &mut Player, world: &mut World) {
    let room = &mut world.rooms[player.current_room];
    if room.item.is_empty() {
        println!("no item here bozo");
    } else {
        let item = room.item.remove(0);
        println!("picked up {}", item.name);
        player.inventory.push(item);
    }
}

fn explore(player: &mut Player, world: &mut World, game_state: &mut GameState) {
    let action = get_i32("north[1] south[2] east[3] west[4]: ");
    //Each match case tells the game in which direction the player will move.
    //We reference the mut of the player variable because we want to change the values within it. Im this case the room. Without also taking owernship.
    //Then we reference the world struct beacause we want to check if the room we're currently in actually has the valid exit in the given direction.
    //Actual checking dealt within "move_player()"
    match action {
        1 => move_player(player, &world, Direction::North, game_state),
        2 => move_player(player, &world, Direction::South, game_state),
        3 => move_player(player, &world, Direction::East, game_state),
        4 => move_player(player, &world, Direction::West, game_state),
        _ => println!("Invalid choice"),
    }
}

//tells the name of the room and where it leads to.
struct Room {
    name: String,
    exits: HashMap<Direction, usize>, //We store the direction as a string then usize is the index of the room it leads to.
    item: Vec<Item>,
    enemy: Option<Enemy>,
}

#[derive(Debug, Hash, PartialEq, Eq)]
enum Direction {
    North,
    South,
    East,
    West,
}

enum GameState {
    Exploring,
    InCombat,
    GameOver,
    Victory,
}

//tells all the rooms within it.
struct World {
    rooms: Vec<Room>, 
}

//tells the room where the player currently is in.
struct Player {
    current_room: usize,
    hp: i32,
    inventory: Vec<Item>,
}

struct Enemy {
    name: String,
    hp: i32,
    attack: i32,
}

struct Item {
    name: String,
}