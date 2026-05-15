use std::env;
use macroquad::rand::srand;

mod game;
mod strategies;

use crate::game::{Game, Gui};


fn main() {
    let args: Vec<String> = env::args().collect();
    let headless = args.contains(&"--headless".to_string());
    srand(macroquad::miniquad::date::now() as u64);

    if headless {
        println!("Running in headless mode");
    } else {
        macroquad::Window::from_config(Gui::window_conf(), async {
            let game = Game::new();
            let mut gui = Gui::new(game);
            gui.run().await;
        });
    }
}
