use std::env::Args;

pub struct Config {
    pub generation: u32,
    pub speed: u32,
}

impl Config {
    pub fn from_args(args: Args) -> Self {
        let mut config = Self {
            generation: 100,
            speed: 1,
        };

        args.skip(1)
            .collect::<Vec<String>>()
            .chunk_by(|a, b| a.starts_with('-') && !b.starts_with('-'))
            .for_each(|chunk| {
                if chunk.len() != 2 {
                    return;
                }

                let flag = &chunk[0];
                let value = &chunk[1];
                match flag.as_str() {
                    "-g" | "--generation" => {
                        config.generation = value.parse().unwrap_or(config.generation)
                    }
                    "-s" | "--speed" => config.speed = value.parse().unwrap_or(config.speed),
                    _ => {}
                }
            });
        config
    }
}
