# Game of Life in Rust

A small terminal implementation of Conway's Game of Life written in Rust.

## Requirements

- rustc
- cargo

## Run

```sh
cargo run
```

`cargo run` builds the executable and runs 50 generations by default.

To run a different number of generations:

```sh
cargo run -- <options>
```

**Options:**
- `-g`: generations (default `100`)
- `-f`: file (default: `input`)
- `-s`: speed (default `1`)

## Input format

To define the starting grid:

- `#` = live cell
- `.` = dead cell

**Glider input:**
```
.....................
.....................
.....................
......#..............
.....#...............
.....###.............
.....................
.....................
.....................
.....................
.....................
.....................
.....................
```

