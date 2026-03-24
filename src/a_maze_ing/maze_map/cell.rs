#[derive(PartialEq, Clone, Debug)]
pub enum VisitedState {
    Visited,
    NotVisited,
}

#[derive(PartialEq, Clone)]
pub enum SolvedState {
    Solved,
    Unsolved,
}

pub struct Cell {
    position: (usize, usize),
    walls: u8,
    pub state: VisitedState,
    solved: SolvedState,
    entry: bool,
    exit: bool
}

impl Cell {
    pub fn new(coord: (usize, usize)) -> Self {
        Self {
            position: coord,
            walls: 0,
            state: VisitedState::NotVisited,
            solved: SolvedState::Unsolved,
            entry: false,
            exit: false,
        }
    }

    pub fn set_entry(&mut self, val: bool) {
        self.entry = val;
    }

    pub fn set_exit(&mut self, val: bool) {
        self.exit = val;
    }
    
    pub fn get_walls_val(&self) -> u8 {
        if self.entry || self.exit {
            return self.walls + 1;
        }
        self.walls
    }

    pub fn update_walls(&mut self, value: u8) {
        self.walls += value;
    }

    pub fn is_visited(&self) -> bool {
        self.state == VisitedState::Visited
    }
}
