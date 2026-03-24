mod a_maze_ing;
use a_maze_ing::maze_map::map::{Map, setup};
use a_maze_ing::algorithm::maze_generator::{GeneratorType, create_generator};


fn main() {
    let mut m = Map::new(10, 5, (0,0), (9,4));
    setup(&mut m);
    m.display_map();
    create_generator(GeneratorType::HuntAndKill).generate(&mut m);

    println!("Finito!");
    m.display_map();
}
