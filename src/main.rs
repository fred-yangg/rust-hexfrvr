use macroquad::rand::srand;

mod game;
mod strategies;
#[cfg(not(target_arch = "wasm32"))]
mod browser_solver;

use crate::game::{Game, Gui, Tui};
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    headless: bool,
    /// Serve moves for the live browser player over stdin/stdout.
    #[cfg(not(target_arch = "wasm32"))]
    #[arg(long, conflicts_with = "headless")]
    browser_solver: bool,
}

fn main() {
    let args = Args::parse();
    srand(macroquad::miniquad::date::now() as u64);

    #[cfg(not(target_arch = "wasm32"))]
    if args.browser_solver {
        if let Err(error) = browser_solver::serve() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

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
