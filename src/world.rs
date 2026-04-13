use std::fmt::Display;
use std::{fmt, iter, slice};

#[derive(Clone)]
pub enum CellState {
    Alive,
    Dead,
}

impl Display for CellState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CellState::Alive => write!(f, "██"),
            CellState::Dead => write!(f, "▒▒"),
        }
    }
}

#[derive(Clone)]
pub struct Cell {
    pub x: usize,
    pub y: usize,
    pub state: CellState,
}

impl Cell {
    pub fn new(x: usize, y: usize, state: u8) -> Self {
        let state = if state == 1 {
            CellState::Alive
        } else {
            CellState::Dead
        };
        Cell { x, y, state }
    }

    pub fn new_alive(x: usize, y: usize) -> Self {
        Cell {
            x,
            y,
            state: CellState::Alive,
        }
    }

    pub fn new_dead(x: usize, y: usize) -> Self {
        Cell {
            x,
            y,
            state: CellState::Dead,
        }
    }

    pub fn kill(&mut self) {
        self.state = CellState::Dead;
    }

    pub fn bring_to_life(&mut self) {
        self.state = CellState::Alive;
    }

    pub fn should_live(&self, live_neighbors: u8) -> bool {
        match self.state {
            CellState::Alive => live_neighbors == 2 || live_neighbors == 3,
            CellState::Dead => live_neighbors == 3,
        }
    }

    pub fn set_next_state(&mut self, live_neighbors: u8) -> &mut Self {
        if self.should_live(live_neighbors) {
            self.state = CellState::Alive;
        } else {
            self.state = CellState::Dead;
        }
        self
    }

    pub fn parse_state(&self) -> u8 {
        match self.state {
            CellState::Alive => 1,
            CellState::Dead => 0,
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.state)
    }
}

#[derive(Clone)]
pub struct World {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<Cell>>,
}

impl World {
    pub fn from_string(content: String) -> Self {
        let grid_data = content
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| {
                line.chars()
                    .map(|c| if c == '#' { 1 } else { 0 })
                    .collect::<Vec<u8>>()
            })
            .collect::<Vec<Vec<u8>>>();

        Self::new(grid_data)
    }

    pub fn new(grid_data: Vec<Vec<u8>>) -> Self {
        let height = grid_data.len();
        let width = if height > 0 { grid_data[0].len() } else { 0 };

        let mut grid = Vec::new();

        for y in 0..height {
            let mut row = Vec::new();
            for x in 0..width {
                row.push(Cell::new(x, y, grid_data[y][x]));
            }
            grid.push(row);
        }
        World {
            width,
            height,
            grid,
        }
    }

    pub fn get_cell(&self, x: isize, y: isize) -> Option<&Cell> {
        if x >= 0 && x < self.width as isize && y >= 0 && y < self.height as isize {
            Some(&self.grid[y as usize][x as usize])
        } else {
            None
        }
    }

    pub fn get_neighbor_cells_for(&self, x: usize, y: usize) -> Vec<&Cell> {
        let mut neighbors = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                match self.get_cell(x as isize + dx, y as isize + dy) {
                    Some(neighbor) => neighbors.push(neighbor),
                    None => {}
                }
            }
        }
        neighbors
    }

    fn count_live_neighbors(&self, x: usize, y: usize) -> u8 {
        self.get_neighbor_cells_for(x, y)
            .iter()
            .map(|cell| cell.parse_state())
            .sum()
    }

    pub fn next_gen(&mut self) {
        let snapshot = self.clone();
        for cell in self {
            let live_neighbors = snapshot.count_live_neighbors(cell.x, cell.y);
            cell.set_next_state(live_neighbors);
        }
    }
}

impl Display for World {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for col in &self.grid {
            for cell in col {
                write!(f, "{}", cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<'a> IntoIterator for &'a mut World {
    type Item = &'a mut Cell;
    type IntoIter = iter::Flatten<slice::IterMut<'a, Vec<Cell>>>;

    fn into_iter(self) -> Self::IntoIter {
        self.grid.iter_mut().flatten()
    }
}
