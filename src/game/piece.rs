// use std::sync::Mutex;

// static ID_COUNTER: Mutex<u32> = Mutex::new(0);


pub type Position = (i32, i32);
pub type Piece = [Position; 4];

// pub struct Piece {
//     hexes: Vec<Position>,
//     id: u32,
// }
// impl Piece {
//     pub fn new(hexes: &[Position]) -> Self {
//         let mut counter = ID_COUNTER.lock().unwrap();
//         let id = *counter;
//         *counter += 1;
// 
//         Self {
//             hexes: Vec::from(hexes),
//             id
//         }
//     }
// }