//! The map of the island of Embervillage: its regions, the farm, the village, the roads, and the gates under the earth.
//!
//! x runs east, z runs south (north is -z, the top of the map). One unit is one metre.

use bevy::prelude::*;

/// Half the side of the square the land is generated in (the sea goes on beyond it).
pub const WORLD_HALF: f32 = 1216.0;
/// The radius of the island (its coast wanders round this).
pub const ISLAND_R: f32 = 1040.0;
pub const WATER_Y: f32 = 0.0;

/// Where the places under the earth and inside houses lie: far east of the island, out of the map.
pub const UNDER_X: f32 = 3000.0;

/// The regions of the island. Each has its own ground, plants, things to gather, music and light.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[repr(u8)]
pub enum ZoneId {
    #[default]
    Meadow = 0,
    Forest = 1,
    Autumn = 2,
    Mountain = 3,
    Lake = 4,
    Farm = 5,
    Coast = 6,
    Moor = 7,
    Village = 8,
    Blossom = 9,
    Frost = 10,
    /// under the earth (the mines and ruins)
    Under = 11,
    /// inside a house
    Indoor = 12,
}

impl ZoneId {
    pub const ALL: [ZoneId; 13] = [
        ZoneId::Meadow,
        ZoneId::Forest,
        ZoneId::Autumn,
        ZoneId::Mountain,
        ZoneId::Lake,
        ZoneId::Farm,
        ZoneId::Coast,
        ZoneId::Moor,
        ZoneId::Village,
        ZoneId::Blossom,
        ZoneId::Frost,
        ZoneId::Under,
        ZoneId::Indoor,
    ];
    pub fn from_u8(v: u8) -> ZoneId {
        ZoneId::ALL.get(v as usize).copied().unwrap_or(ZoneId::Meadow)
    }
    pub fn name(self) -> &'static str {
        match self {
            ZoneId::Meadow => "Wiesenland",
            ZoneId::Forest => "Flüsterwald",
            ZoneId::Autumn => "Herbsthain",
            ZoneId::Mountain => "Kupferberge",
            ZoneId::Lake => "Spiegelsee",
            ZoneId::Farm => "Dein Hof",
            ZoneId::Coast => "Sonnenküste",
            ZoneId::Moor => "Nebelmoor",
            ZoneId::Village => "Glimmbach",
            ZoneId::Blossom => "Blütenhügel",
            ZoneId::Frost => "Frostgipfel",
            ZoneId::Under => "Unter der Erde",
            ZoneId::Indoor => "Drinnen",
        }
    }
    /// Which of the four painted kinds of land it is (meadow, forest, autumn, frost), as the ground shaders read them.
    pub fn biome(self) -> usize {
        match self {
            ZoneId::Forest | ZoneId::Moor => 1,
            ZoneId::Autumn => 2,
            ZoneId::Frost => 3,
            _ => 0,
        }
    }
}

/// A region's heart: where it is, how high the land lies there and how hilly it is.
pub struct ZoneCenter {
    pub center: Vec2,
    pub zone: ZoneId,
    pub base: f32,
    pub hills: f32,
}

pub const ZONE_CENTERS: [ZoneCenter; 22] = [
    ZoneCenter { center: Vec2::new(40.0, 40.0), zone: ZoneId::Village, base: 6.0, hills: 1.0 },
    ZoneCenter { center: Vec2::new(-230.0, 95.0), zone: ZoneId::Farm, base: 5.0, hills: 0.5 },
    ZoneCenter { center: Vec2::new(-130.0, 330.0), zone: ZoneId::Meadow, base: 5.0, hills: 7.0 },
    ZoneCenter { center: Vec2::new(210.0, 180.0), zone: ZoneId::Meadow, base: 6.0, hills: 8.0 },
    ZoneCenter { center: Vec2::new(-330.0, -120.0), zone: ZoneId::Meadow, base: 7.0, hills: 9.0 },
    ZoneCenter { center: Vec2::new(-560.0, -260.0), zone: ZoneId::Forest, base: 9.0, hills: 12.0 },
    ZoneCenter { center: Vec2::new(-380.0, -520.0), zone: ZoneId::Forest, base: 12.0, hills: 14.0 },
    ZoneCenter { center: Vec2::new(-780.0, -40.0), zone: ZoneId::Forest, base: 8.0, hills: 10.0 },
    ZoneCenter { center: Vec2::new(-760.0, 300.0), zone: ZoneId::Autumn, base: 8.0, hills: 11.0 },
    ZoneCenter { center: Vec2::new(-520.0, 600.0), zone: ZoneId::Autumn, base: 6.0, hills: 8.0 },
    ZoneCenter { center: Vec2::new(60.0, -560.0), zone: ZoneId::Mountain, base: 24.0, hills: 40.0 },
    ZoneCenter { center: Vec2::new(-130.0, -800.0), zone: ZoneId::Mountain, base: 30.0, hills: 44.0 },
    ZoneCenter { center: Vec2::new(280.0, -640.0), zone: ZoneId::Mountain, base: 22.0, hills: 34.0 },
    ZoneCenter { center: Vec2::new(560.0, -760.0), zone: ZoneId::Frost, base: 44.0, hills: 56.0 },
    ZoneCenter { center: Vec2::new(300.0, -250.0), zone: ZoneId::Lake, base: 6.0, hills: 5.0 },
    ZoneCenter { center: Vec2::new(690.0, 60.0), zone: ZoneId::Moor, base: 1.6, hills: 2.0 },
    ZoneCenter { center: Vec2::new(760.0, -280.0), zone: ZoneId::Moor, base: 2.0, hills: 3.0 },
    ZoneCenter { center: Vec2::new(420.0, 600.0), zone: ZoneId::Blossom, base: 8.0, hills: 12.0 },
    ZoneCenter { center: Vec2::new(720.0, 420.0), zone: ZoneId::Blossom, base: 6.0, hills: 9.0 },
    ZoneCenter { center: Vec2::new(-60.0, 820.0), zone: ZoneId::Coast, base: 3.0, hills: 3.0 },
    ZoneCenter { center: Vec2::new(-700.0, 820.0), zone: ZoneId::Coast, base: 3.0, hills: 4.0 },
    ZoneCenter { center: Vec2::new(200.0, 880.0), zone: ZoneId::Coast, base: 2.5, hills: 3.0 },
];

// ------------------------------------------------------------------------------------------------ the farm

/// Size of one farm tile (a square of soil, a crop, a placed thing).
pub const TILE: f32 = 1.25;
/// The farm's land, in tiles: its north-west corner in the world and how many tiles it spans.
pub const FARM_ORIGIN: Vec2 = Vec2::new(-290.0, 52.0);
pub const FARM_W: i32 = 96;
pub const FARM_H: i32 = 72;

pub fn farm_rect() -> Rect {
    Rect::from_corners(FARM_ORIGIN, FARM_ORIGIN + Vec2::new(FARM_W as f32, FARM_H as f32) * TILE)
}

/// The world position of the middle of a farm tile.
pub fn tile_center(t: IVec2) -> Vec2 {
    FARM_ORIGIN + (t.as_vec2() + Vec2::splat(0.5)) * TILE
}

/// The farm tile a world position lies on, if it lies on the farm.
pub fn tile_at(p: Vec2) -> Option<IVec2> {
    let l = (p - FARM_ORIGIN) / TILE;
    let t = IVec2::new(l.x.floor() as i32, l.y.floor() as i32);
    (t.x >= 0 && t.y >= 0 && t.x < FARM_W && t.y < FARM_H).then_some(t)
}

/// The farm's pond (centre, radius): water for the watering can, and fish later.
pub const FARM_POND: (Vec2, f32) = (Vec2::new(-272.0, 127.0), 7.5);

/// The farmhouse: where its door is (the player comes out here in the morning) and where the house stands.
pub const HOUSE_POS: Vec2 = Vec2::new(-214.0, 47.0);
pub const HOUSE_DOOR: Vec2 = Vec2::new(-214.0, 55.5);
/// The shipping bin beside the house: what is put in it is sold over night.
pub const SHIP_BIN: Vec2 = Vec2::new(-205.0, 57.0);
/// The lost-and-found box, on the other side of the door.
pub const FOUND_BOX: Vec2 = Vec2::new(-219.5, 57.0);
/// The plots for the hen house and the barn (east of the yard; kept clear for them), and how far they reach.
pub const COOP_POS: Vec2 = Vec2::new(-190.0, 62.0);
pub const COOP_HALF: f32 = 2.8;
pub const BARN_POS: Vec2 = Vec2::new(-180.0, 81.0);
pub const BARN_HALF: f32 = 4.4;
/// The greenhouse's plot (west of the yard): inside it every crop grows in every season.
pub const GREENHOUSE_POS: Vec2 = Vec2::new(-247.0, 66.0);
pub const GREENHOUSE_HALF: Vec2 = Vec2::new(6.4, 4.6);
/// Where the player wakes when they fainted or came back from below.
pub const WAKE_POS: Vec2 = Vec2::new(-214.0, 58.0);

// ------------------------------------------------------------------------------------------------ the village

pub const VILLAGE: Vec2 = Vec2::new(40.0, 40.0);
pub const VILLAGE_R: f32 = 78.0;
pub const SQUARE: Vec2 = Vec2::new(40.0, 40.0);

// ------------------------------------------------------------------------------------------------ the gates below

/// The gates to the places under the earth, each a different kind of maze, made anew every time.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GateId {
    /// the copper mines in the mountains: ore, gems, bats and slimes
    Mine,
    /// the overgrown ruins in the whispering wood: old things, spiders, skeletons
    Ruins,
    /// the drowned crypt in the misty moor: the deepest, with the rarest finds
    Crypt,
}

pub struct Gate {
    pub id: GateId,
    pub name: &'static str,
    pub pos: Vec2,
}

pub const GATES: [Gate; 3] = [
    Gate { id: GateId::Mine, name: "Kupferstollen", pos: Vec2::new(46.0, -395.0) },
    Gate { id: GateId::Ruins, name: "Moosruinen", pos: Vec2::new(-470.0, -330.0) },
    Gate { id: GateId::Crypt, name: "Nebelgruft", pos: Vec2::new(705.0, 170.0) },
];

pub fn gate(id: GateId) -> &'static Gate {
    GATES.iter().find(|g| g.id == id).unwrap()
}

// ------------------------------------------------------------------------------------------------ roads

pub const ROAD_HALF_WIDTH: f32 = 2.6;

/// The island's roads, each a line of points.
pub const ROADS: &[&[Vec2]] = &[
    // farm gate → village
    &[Vec2::new(-165.0, 96.0), Vec2::new(-110.0, 90.0), Vec2::new(-50.0, 66.0), Vec2::new(-20.0, 50.0)],
    // village → north to the mines
    &[Vec2::new(40.0, -20.0), Vec2::new(55.0, -110.0), Vec2::new(40.0, -210.0), Vec2::new(70.0, -300.0), Vec2::new(46.0, -385.0)],
    // village → lake → moor → crypt
    &[Vec2::new(100.0, 20.0), Vec2::new(190.0, -60.0), Vec2::new(250.0, -150.0), Vec2::new(390.0, -170.0), Vec2::new(520.0, -60.0), Vec2::new(620.0, 80.0), Vec2::new(700.0, 160.0)],
    // village → south to the coast and the pier
    &[Vec2::new(40.0, 100.0), Vec2::new(20.0, 250.0), Vec2::new(-20.0, 420.0), Vec2::new(-40.0, 600.0), Vec2::new(-50.0, 760.0)],
    // village → the blossom hills
    &[Vec2::new(98.0, 70.0), Vec2::new(200.0, 220.0), Vec2::new(320.0, 420.0), Vec2::new(420.0, 580.0)],
    // farm → the whispering wood → the ruins
    &[Vec2::new(-235.0, 50.0), Vec2::new(-260.0, -40.0), Vec2::new(-330.0, -150.0), Vec2::new(-420.0, -260.0), Vec2::new(-470.0, -320.0)],
    // farm → the autumn grove
    &[Vec2::new(-292.0, 110.0), Vec2::new(-420.0, 160.0), Vec2::new(-560.0, 230.0), Vec2::new(-720.0, 300.0)],
];

/// Named places shown on the map.
pub struct Landmark {
    pub name: &'static str,
    pub pos: Vec2,
}

pub const LANDMARKS: &[Landmark] = &[
    Landmark { name: "Dein Hof", pos: Vec2::new(-230.0, 95.0) },
    Landmark { name: "Glimmbach", pos: VILLAGE },
    Landmark { name: "Kupferstollen", pos: Vec2::new(46.0, -395.0) },
    Landmark { name: "Moosruinen", pos: Vec2::new(-470.0, -330.0) },
    Landmark { name: "Nebelgruft", pos: Vec2::new(705.0, 170.0) },
    Landmark { name: "Spiegelsee", pos: Vec2::new(300.0, -250.0) },
    Landmark { name: "Sonnenküste", pos: Vec2::new(-50.0, 790.0) },
    Landmark { name: "Leuchtturm", pos: LIGHTHOUSE },
    Landmark { name: "Blütenhügel", pos: Vec2::new(420.0, 600.0) },
    Landmark { name: "Herbsthain", pos: Vec2::new(-740.0, 300.0) },
    Landmark { name: "Frostgipfel", pos: Vec2::new(560.0, -760.0) },
    Landmark { name: "Flüsterwald", pos: Vec2::new(-560.0, -260.0) },
];

/// The lake's bowl.
pub const LAKE: (Vec2, f32) = (Vec2::new(300.0, -250.0), 86.0);
/// The pier on the south coast.
pub const PIER: Vec2 = Vec2::new(-50.0, 790.0);
/// The old lighthouse, the Glutlicht, east of the pier.
pub const LIGHTHOUSE: Vec2 = Vec2::new(12.0, 806.0);
