use std::io::Write;
use std::time::{Duration, Instant};
use crate::game::Game;
use crate::strategies::STRATEGIES;

const COMMANDS: [&str; 4] = [
    "help",
    "quit",
    "list",
    "run <strategy_number>",
];

pub struct Tui;
impl Tui {
    pub fn start() {
        println!("Running Hex FRVR in headless mode.");

        loop {
            let mut input = String::new();

            print!("> ");
            std::io::stdout().flush().unwrap();

            match std::io::stdin().read_line(&mut input).unwrap() {
                0 => break,  // EOF
                _ => {
                    let input = input.trim();
                    match input.split_whitespace().collect::<Vec<_>>().as_slice() {
                        ["run", strategy_num] => Self::run(strategy_num),
                        ["list"] => Self::list(),
                        ["help"] => Self::help(),
                        ["quit"] => break,
                        [] => Self::no_input(),
                        _ => Self::unrecognized_command(input),
                    }
                }
            }
        }
    }

    fn run(strategy_num: &str) {
        let Ok(strategy_num) = strategy_num.parse::<usize>() else {
            return println!("{} is not a valid number.", strategy_num)
        };

        if strategy_num >= STRATEGIES.len() {
            return println!("Please enter a valid strategy number.")
        }

        let strategy = STRATEGIES[strategy_num];
        let mut game = Game::new();
        let mut last = Instant::now();
        loop {
            match game.play_strategy(&strategy) {
                Ok(_) => {
                    if last.elapsed() >= Duration::from_millis(500) {
                        println!("Current score: {}", game.move_count());
                        last = Instant::now();
                    }
                },
                Err(_) => {
                    println!("Game over! Final score: {}", game.move_count());
                    break;
                }
            }
        }
    }

    fn list() {
        println!("Available strategies:");
        STRATEGIES
            .iter()
            .enumerate()
            .for_each(|(i, strategy)|
                println!("{}: {}", i, strategy.name)
            )
    }

    fn help() {
        println!("Available commands:");
        COMMANDS
            .iter()
            .for_each(|cmd| println!("{cmd:}"))
    }

    fn no_input() {
        println!("Please enter a command.")
    }

    fn unrecognized_command(command: &str) {
        println!("Command \"{command:}\" not recognized.")
    }
}