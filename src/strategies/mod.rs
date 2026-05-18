mod random;
mod void_cohesion;

pub use random::*;
pub use void_cohesion::*;
use crate::game::Strategy;

pub const STRATEGIES: [Strategy; 4] = [
    RANDOM,
    VOID_COHESION_D1,
    VOID_COHESION_D2,
    VOID_COHESION_D3,
];