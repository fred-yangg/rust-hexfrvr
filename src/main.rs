use std::env;


mod game;
use crate::game::Gui;


fn main() {
    let args: Vec<String> = env::args().collect();
    let headless = args.contains(&"--headless".to_string());

    if headless {
        println!("Running in headless mode");
    } else {
        macroquad::Window::from_config(Gui::window_conf(), async {
            let mut gui = Gui::new();
            gui.run().await;
        });
    }
}
