//! What grows on the fields: when it may be sown, how long each stage takes, whether it bears again, what it gives.

use super::items::Item;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub const ALL: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
    pub fn name(self) -> &'static str {
        match self {
            Season::Spring => "Frühling",
            Season::Summer => "Sommer",
            Season::Autumn => "Herbst",
            Season::Winter => "Winter",
        }
    }
    pub fn of_day(day: u32) -> Season {
        Season::ALL[((day / super::DAYS_PER_SEASON) % 4) as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CropId {
    Turnip,
    Potato,
    Strawberry,
    Cauliflower,
    Tomato,
    Corn,
    Melon,
    Blueberry,
    Pumpkin,
    Eggplant,
    Beet,
    Grape,
    Kale,
    SnowRoot,
    Wheat,
}

/// How a crop looks when grown (see `farm::crop_mesh`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// leaves in a rosette, the root's top showing
    Root,
    /// a bush with round fruit hanging in it
    Bush,
    /// a tall stalk (corn, wheat)
    Tall,
    /// a big fruit lying on the ground among leaves
    Ground,
    /// a vine on a stake
    Vine,
    /// a head of leaves
    Head,
}

pub struct CropDef {
    pub name: &'static str,
    pub seed: Item,
    pub harvest: Item,
    pub seasons: &'static [Season],
    /// days in each stage before it is ripe
    pub stages: &'static [u32],
    /// days until it bears again after a harvest (0: it is gone once harvested)
    pub regrow: u32,
    /// how many come off at once
    pub yield_n: u32,
    pub look: Look,
    /// the colour of its leaves and of its fruit
    pub leaf: u32,
    pub fruit: u32,
}

impl CropDef {
    pub fn days(&self) -> u32 {
        self.stages.iter().sum()
    }
}

use Season::*;

impl CropId {
    pub const ALL: [CropId; 15] = [
        CropId::Turnip,
        CropId::Potato,
        CropId::Strawberry,
        CropId::Cauliflower,
        CropId::Tomato,
        CropId::Corn,
        CropId::Melon,
        CropId::Blueberry,
        CropId::Pumpkin,
        CropId::Eggplant,
        CropId::Beet,
        CropId::Grape,
        CropId::Kale,
        CropId::SnowRoot,
        CropId::Wheat,
    ];
    pub fn def(self) -> &'static CropDef {
        match self {
            CropId::Turnip => &CropDef { name: "Rübe", seed: Item::TurnipSeeds, harvest: Item::Turnip, seasons: &[Spring], stages: &[1, 1, 1, 1], regrow: 0, yield_n: 1, look: Look::Root, leaf: 0x5ab040, fruit: 0xf0e8f8 },
            CropId::Potato => &CropDef { name: "Kartoffel", seed: Item::PotatoSeeds, harvest: Item::Potato, seasons: &[Spring], stages: &[1, 2, 1, 2], regrow: 0, yield_n: 1, look: Look::Root, leaf: 0x4a9a3a, fruit: 0xc8a060 },
            CropId::Strawberry => &CropDef { name: "Erdbeere", seed: Item::StrawberrySeeds, harvest: Item::Strawberry, seasons: &[Spring], stages: &[1, 2, 2, 3], regrow: 4, yield_n: 1, look: Look::Bush, leaf: 0x3a9a3a, fruit: 0xe83040 },
            CropId::Cauliflower => &CropDef { name: "Blumenkohl", seed: Item::CauliflowerSeeds, harvest: Item::Cauliflower, seasons: &[Spring], stages: &[1, 2, 3, 4], regrow: 0, yield_n: 1, look: Look::Head, leaf: 0x6ab048, fruit: 0xf4f0e0 },
            CropId::Tomato => &CropDef { name: "Tomate", seed: Item::TomatoSeeds, harvest: Item::Tomato, seasons: &[Summer], stages: &[2, 2, 2, 3], regrow: 4, yield_n: 1, look: Look::Vine, leaf: 0x3a8a3a, fruit: 0xe84030 },
            CropId::Corn => &CropDef { name: "Mais", seed: Item::CornSeeds, harvest: Item::Corn, seasons: &[Summer, Autumn], stages: &[2, 3, 3, 4], regrow: 4, yield_n: 1, look: Look::Tall, leaf: 0x6aa040, fruit: 0xf8d848 },
            CropId::Melon => &CropDef { name: "Melone", seed: Item::MelonSeeds, harvest: Item::Melon, seasons: &[Summer], stages: &[2, 3, 3, 4], regrow: 0, yield_n: 1, look: Look::Ground, leaf: 0x4a9a3a, fruit: 0x6ab858 },
            CropId::Blueberry => &CropDef { name: "Blaubeere", seed: Item::BlueberrySeeds, harvest: Item::Blueberry, seasons: &[Summer], stages: &[2, 3, 4, 4], regrow: 4, yield_n: 3, look: Look::Bush, leaf: 0x2a7a4a, fruit: 0x4a5ad0 },
            CropId::Pumpkin => &CropDef { name: "Kürbis", seed: Item::PumpkinSeeds, harvest: Item::Pumpkin, seasons: &[Autumn], stages: &[2, 3, 4, 4], regrow: 0, yield_n: 1, look: Look::Ground, leaf: 0x5a9a3a, fruit: 0xf08828 },
            CropId::Eggplant => &CropDef { name: "Aubergine", seed: Item::EggplantSeeds, harvest: Item::Eggplant, seasons: &[Autumn], stages: &[1, 1, 1, 2], regrow: 5, yield_n: 1, look: Look::Vine, leaf: 0x4a8a3a, fruit: 0x7a3aa0 },
            CropId::Beet => &CropDef { name: "Rote Bete", seed: Item::BeetSeeds, harvest: Item::Beet, seasons: &[Autumn], stages: &[1, 1, 2, 2], regrow: 0, yield_n: 1, look: Look::Root, leaf: 0x5aa040, fruit: 0xb02040 },
            CropId::Grape => &CropDef { name: "Trauben", seed: Item::GrapeSeeds, harvest: Item::Grape, seasons: &[Autumn], stages: &[1, 2, 3, 4], regrow: 3, yield_n: 1, look: Look::Vine, leaf: 0x4a8a3a, fruit: 0x7a4ab0 },
            CropId::Kale => &CropDef { name: "Grünkohl", seed: Item::KaleSeeds, harvest: Item::Kale, seasons: &[Winter], stages: &[1, 2, 2, 3], regrow: 0, yield_n: 1, look: Look::Head, leaf: 0x3a8a4a, fruit: 0x9ad070 },
            CropId::SnowRoot => &CropDef { name: "Schneerübe", seed: Item::SnowRootSeeds, harvest: Item::SnowRoot, seasons: &[Winter], stages: &[1, 1, 2, 2], regrow: 0, yield_n: 1, look: Look::Root, leaf: 0x6a9a8a, fruit: 0xf0f8ff },
            CropId::Wheat => &CropDef { name: "Weizen", seed: Item::WheatSeeds, harvest: Item::Wheat, seasons: &[Spring, Summer, Autumn], stages: &[1, 1, 1, 1], regrow: 0, yield_n: 1, look: Look::Tall, leaf: 0x8ab048, fruit: 0xe8c860 },
        }
    }
    pub fn grows_in(self, s: Season) -> bool {
        self.def().seasons.contains(&s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_crop_ripens_within_its_seasons() {
        for c in CropId::ALL {
            let d = c.def();
            assert_eq!(d.stages.len(), 4, "{c:?}");
            assert!(d.days() <= super::super::DAYS_PER_SEASON * d.seasons.len() as u32 - 1, "{c:?} cannot ripen in time");
            assert_eq!(d.seed.crop(), Some(c));
        }
    }
}
