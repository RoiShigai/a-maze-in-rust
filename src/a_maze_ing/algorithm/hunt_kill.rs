use rand::prelude::*;
use crate::a_maze_ing::maze_map::cell::VisitedState;
use crate::a_maze_ing::algorithm::maze_generator::{MazeGenerator};
use crate::a_maze_ing::maze_map::map::{Map};

pub struct HuntNKill;

impl MazeGenerator for HuntNKill {
    fn generate(&self, m: &mut Map) {
        let mut rng = rand::rng();
        while let Some(mut curr_pos) = m.find_hunt_start() {
             m.map[curr_pos.1][curr_pos.0].state = VisitedState::Visited;
             let mut neighbours: Vec<(usize, usize)> = m.get_unvisited_neighbours(curr_pos.0,
                                                                         curr_pos.1);
             while !neighbours.is_empty() {
            
                 let next_pos: (usize, usize) = neighbours[
                         rng
                         .random_range(0..neighbours.len())
                 ];
                 m.carve_wall(curr_pos, &next_pos);
                 curr_pos = next_pos;
                 m.map[curr_pos.1][curr_pos.0].state = VisitedState::Visited;
                 neighbours = m.get_unvisited_neighbours(curr_pos.0,
                                                        curr_pos.1);
            } 
        }
    }
}
