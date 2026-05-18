use macroquad::rand::srand;

mod game;
mod strategies;

use crate::game::{Game, Gui, Tui};
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    headless: bool,
}

fn main() {
    let args = Args::parse();
    srand(macroquad::miniquad::date::now() as u64);

    if args.headless {
        Tui::start();
    } else {
        macroquad::Window::from_config(Gui::window_conf(), async {
            let game = Game::new();
            let mut gui = Gui::new(game);
            gui.run().await;
        });
    }
}
