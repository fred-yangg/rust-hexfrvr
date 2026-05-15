use macroquad::color::Color;

pub struct Colors;

impl Colors {
    pub const BG_COLOUR: Color = Color::from_hex(0x4e4e6e);
    pub const EMPTY_COLOUR: Color = Color::from_hex(0x333333);
    pub const CLEARED_COLOUR: Color = Color::from_hex(0x555555);
    pub const PLACED_CLEARED_COLOUR: Color = Color::from_hex(0x556655);
    pub const PLACED_COLOUR: Color = Color::from_hex(0xaaffaa);
    pub const FULL_COLOUR: Color = Color::from_hex(0xffffff);
    pub const TEXT_COLOUR: Color = Color::from_hex(0x7e7e9e);
    pub const ERROR_COLOUR: Color = Color::from_hex(0xff0000);
}