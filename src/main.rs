use std::time::Duration;
use std::{env, thread};

mod config;
mod world;
use crate::config::Config;
use crate::world::World;

fn main() {
    clear_screen();

    let config = Config::from_args(env::args());

    let mut world = World::new(vec![
        vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 1, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 1, 0, 1, 0, 0],
        vec![0, 0, 0, 0, 1, 1, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
    ]);

    for g in 0..config.generation {
        calculate_next_generation(&mut world);
        thread::sleep(Duration::from_millis(2000 / config.speed as u64));
        clear_screen();
        println!("Generation: {}", g);
        println!("{}", world);
    }
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

fn count_live_neighbors(world: &World, x: usize, y: usize) -> u8 {
    world
        .get_neighbor_cells_for(x, y)
        .iter()
        .map(|cell| cell.parse_state())
        .sum()
}

fn calculate_next_generation(world: &mut World) {
    let snapshot = world.clone();
    for cell in world {
        let live_neighbors = count_live_neighbors(&snapshot, cell.x, cell.y);
        cell.set_next_state(live_neighbors);
    }
}
