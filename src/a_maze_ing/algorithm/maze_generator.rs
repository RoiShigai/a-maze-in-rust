use crate::a_maze_ing::algorithm::hunt_kill::{HuntNKill};
use crate::a_maze_ing::maze_map::map::{Map};

pub enum GeneratorType {
    HuntAndKill,
}

pub trait MazeGenerator {
    fn generate(&self, m: &mut Map);
}

pub fn run_generator(
    generator: &dyn MazeGenerator,
    map: &mut Map) {
    generator.generate(map);
}

pub fn create_generator(kind: GeneratorType) -> Box<dyn MazeGenerator> {
    match kind {
        GeneratorType::HuntAndKill => Box::new(HuntNKill)
    }
}
