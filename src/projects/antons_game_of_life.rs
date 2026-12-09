use std::{collections::HashMap};
use std::thread;
use std::time::Duration;

pub fn game_of_life() {
    let cells: HashMap<(i32, i32), bool> = HashMap::new();

    let mut grid = Grid {
        width: 50,
        height: 50,
        cells,
    };

    let seed = vec![
    (24, 0),
    (22, 1), (24, 1),
    (12, 2), (13, 2), (20, 2), (21, 2), (34, 2), (35, 2),
    (11, 3), (15, 3), (20, 3), (21, 3), (34, 3), (35, 3),
    (0, 4), (1, 4), (10, 4), (16, 4), (20, 4), (21, 4),
    (0, 5), (1, 5), (10, 5), (14, 5), (16, 5), (17, 5), (22, 5), (24, 5),
    (10, 6), (16, 6), (24, 6),
    (11, 7), (15, 7),
    (12, 8), (13, 8),
    ];
    //seed for glider gun

    for (x, y) in seed {
        grid.cells.insert((x, y), true);
    }

    let offset = vec![
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];
        // All possible cells around a cell.

    loop {
        print!("\x1B[2J\x1B[1;1H");
        let mut tally: HashMap<(i32, i32), i32> = HashMap::new();
        for (x, y) in grid.cells.keys() {
            for (dx, dy) in &offset {
                let nx = x + dx;
                let ny = y + dy;
                *tally.entry((nx, ny)).or_insert(0) += 1;
                //Checks if tuple exists in tally, if not create it then add 1
                //If exists but has no value, insert default 0 then add 1
            }
            //Iterate through all the cells around live cells then store them and the amount of neighbors that they have.
        }

        let mut new_gen: HashMap<(i32, i32), bool> = HashMap::new();
        for (cell, count) in tally {
            if count == 3 || (count == 2 && grid.cells.contains_key(&cell)) {
                new_gen.insert(cell, true);
            }
            //if neigbor is exactly 3 insert into new_gen as true.
            //Or if host is alive and has exactly 2 neighbors, insert into new_gen as true.
        }

        grid.cells = new_gen; //update grid.cells

        for row in 0..grid.height {           
            for col in 0..grid.width {
                if grid.cells.contains_key(&(col, row)) {
                    //if the tuple of cells (x, y) matches row and col its considered as alive.
                    print!("[0]");
                } else {
                    print!("[-]");
                }
            }
            println!();
            //creates newline to evict both print! outside of the buffer.
        }
        thread::sleep(Duration::from_millis(300));
    }
}

struct Grid {
    width: i32,
    height: i32,
    cells: HashMap<(i32, i32), bool>,
}

