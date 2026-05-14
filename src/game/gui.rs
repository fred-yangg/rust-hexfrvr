use macroquad::color::{Color, DARKGRAY, SKYBLUE};
use macroquad::input::{is_key_down, is_key_pressed, KeyCode};
use macroquad::prelude::{clear_background, draw_rectangle, draw_text, next_frame, screen_height, screen_width, Conf};

struct Colors;
impl Colors {
    const BG_COLOUR: Color = Color::from_hex(0x4e4e6e);
    const EMPTY_COLOUR: Color = Color::from_hex(0x333333);
    const CLEARED_COLOUR: Color = Color::from_hex(0x555555);
    const PLACED_CLEARED_COLOUR: Color = Color::from_hex(0x556655);
    const PLACED_COLOUR: Color = Color::from_hex(0xaaffaa);
    const FULL_COLOUR: Color = Color::from_hex(0xffffff);
    const TEXT_COLOUR: Color = Color::from_hex(0x7e7e9e);
    const ERROR_COLOUR: Color = Color::from_hex(0xff0000);
}

pub struct Gui {}
impl Gui {
    pub fn window_conf() -> Conf {
        Conf {
            window_title: "Hex FRVR".to_string(),
            window_width: 800,
            window_height: 800,
            window_resizable: false,
            ..Default::default()
        }
    }

    pub(crate) fn new() -> Self { Self {} }

    pub(crate) async fn run(&mut self) {
        loop {
            clear_background(Colors::BG_COLOUR);

            let cx = screen_width() / 2.0;
            let cy = screen_height() / 2.0;
            let size = 200.0;

            draw_rectangle(cx - size / 2.0, cy - size / 2.0, size, size, SKYBLUE);
            draw_text("Hello, Macroquad!", cx - 100.0, cy, 24.0, DARKGRAY);

            if is_key_pressed(KeyCode::Space) {
                println!("Space pressed!");
            }

            if is_key_down(KeyCode::LeftSuper) && is_key_pressed(KeyCode::W) {
                break;
            }

            next_frame().await;
        }
    }
}