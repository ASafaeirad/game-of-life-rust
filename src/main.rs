use std::fs;
use std::process::exit;
use std::time::Duration;
use std::{env, thread};

mod config;
mod world;
use crate::config::Config;
use crate::world::World;

fn main() {
    clear_screen();

    let config = Config::from_args(env::args());
    let path = config.path;

    if fs::metadata(&path).is_err() {
        println!("File \"{}\" not found. Please use -f <file_path>", path);
        exit(1);
    }

    let content = fs::read_to_string(path).expect("Failed to read file");
    let mut world = World::from_string(content);

    for g in 0..=config.generation {
        world.next_gen();
        thread::sleep(Duration::from_millis(2000 / config.speed as u64));
        clear_screen();
        println!("Generation: {}", g);
        println!("{}", world);
    }
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}
