use crate::a_maze_ing::maze_map::cell::{Cell};

pub struct Map {
    x: usize,
    y: usize,
    pub map: Vec<Vec<Cell>>,
    entry: (usize, usize),
    exit: (usize, usize)
}

pub fn create_grid(x: usize, y: usize) -> Vec<Vec<Cell>> {
    (0..y)
        .map(|y| {
            (0..x)
                .map(|x| Cell::new((x, y)))
                .collect::<Vec<Cell>>()
        })
        .collect::<Vec<Vec<Cell>>>()
}

pub fn in_bound(coord: (usize, usize), map: &Map) -> bool {
    (coord.0 <= map.x) && (coord.1 <= map.y)
}

pub fn setup(map: &mut Map) {
    if in_bound(map.entry, &map) {
        map.map[map.entry.1][map.entry.0].set_entry(true);
    }
    if in_bound(map.exit, &map) {
        map.map[map.exit.1][map.exit.0].set_exit(true);
    }
}

impl Map {
    pub fn new(x_val: usize, y_val: usize, start: (usize, usize), end: (usize, usize)) -> Self {

        Self {
            x: x_val,
            y: y_val,
            map: create_grid(x_val, y_val),
            entry: start,
            exit: end
        }
    }

    pub fn display_map(&self) {
        for y in self.map.iter() {
            for x in y.iter() {
                print!("{}, ", x.get_walls_val());
            }
            println!();
        }
        println!("new_iteration");
    }

    pub fn get_unvisited_neighbours(&self, pos_x: usize, pos_y: usize) -> Vec<(usize, usize)> {
        
        let mut res = Vec::new();
        let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for (dx, dy) in directions {
            let nx = pos_x as isize + dx;
            let ny = pos_y as isize + dy;

            if nx >= 0 && ((nx as usize) < self.map[0].len()) &&
                ny >= 0 && ((ny as usize) < self.map.len()) &&
               !self.map[ny as usize][nx as usize].is_visited()
            {
                res.push((nx as usize, ny as usize));
            }
        }
        res
    }

    pub fn carve_wall(&mut self, start: (usize, usize), end: &(usize, usize)) {
        let direction: (i64, i64) = (
            (start.0 as i64 - end.0 as i64),
            (start.1 as i64 - end.1 as i64)
        );

        if direction.0 > 0 {
            self.map[start.1][start.0].update_walls(8);
            self.map[end.1][end.0].update_walls(2);
        }
        if direction.0 < 0 {
            self.map[start.1][start.0].update_walls(2);
            self.map[end.1][end.0].update_walls(8);
        }
        if direction.1 > 0 {
            self.map[start.1][start.0].update_walls(1);
            self.map[end.1][end.0].update_walls(4);
        }
        if direction.1 < 0 {
            self.map[start.1][start.0].update_walls(4);
            self.map[end.1][end.0].update_walls(1);
        }
    }

    pub fn find_hunt_start(&self) -> Option<(usize, usize)> {
           for y in 0..self.y {
               for x in 0..self.x {
                   if !self.map[y][x].is_visited() {
                       let neighbours = self.get_unvisited_neighbours(x, y);
                       if !neighbours.is_empty() {
                           return Some((x, y));
                       }
                   }
               }
           }
           None
    }
}
