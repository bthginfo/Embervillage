//! The numbers that set how the game feels, in one place.

/// Real seconds for ten minutes of the game's clock (a day from 6:00 to 2:00 is 120 steps: about 14 minutes).
pub const REAL_SECONDS_PER_10_MIN: f32 = 7.0;
pub const START_MONEY: u64 = 500;
pub const START_ENERGY: f32 = 200.0;
/// energy for one swing of a plain tool (less with skill and better tools)
pub const TOOL_ENERGY: f32 = 2.0;
/// how much water the can holds, by its level
pub const CAN_CAPACITY: [u32; 5] = [40, 55, 70, 85, 100];
pub const STUMP_HP: u32 = 6;
pub const BOULDER_HP: u32 = 8;
pub const TREE_HP: u32 = 8;
/// walking and running speed (m/s)
pub const WALK_SPEED: f32 = 4.2;
pub const RUN_SPEED: f32 = 6.6;
/// how far in front of the player the tool lands (m)
pub const REACH: f32 = 1.3;
/// blows for a fallen log, a rock and an ore rock in the wild (a better tool hits harder)
pub const WILD_LOG_HP: u32 = 5;
pub const WILD_ROCK_HP: u32 = 3;
pub const WILD_ORE_HP: u32 = 5;
