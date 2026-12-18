//! The farm's land, tile by tile: tilled soil and what grows in it, and what lies about (weeds, twigs, stones,
//! stumps, boulders, young trees) or has been set down.

use super::crops::{CropId, Season};
use super::items::Item;
use super::tuning;
use super::Weather;
use crate::util::{hash2, value_noise, Rng};
use crate::world::layout::{tile_center, BARN_HALF, BARN_POS, COOP_HALF, COOP_POS, GREENHOUSE_HALF, GREENHOUSE_POS, FARM_H, FARM_POND, FARM_W, HOUSE_DOOR, HOUSE_POS, SHIP_BIN, TILE};
use bevy::math::{IVec2, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A farm tile (x east, y south), counted from the farm's north-west corner.
pub type Tile = (i32, i32);

pub fn on_farm(t: Tile) -> bool {
    t.0 >= 0 && t.1 >= 0 && t.0 < FARM_W && t.1 < FARM_H
}

pub fn world_of(t: Tile) -> Vec2 {
    tile_center(IVec2::new(t.0, t.1))
}

/// Ripening: days grown, waiting to bear again, dead in the wrong season.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Crop {
    pub id: CropId,
    pub age: u32,
    pub regrow_wait: u32,
    pub harvests: u32,
    pub dead: bool,
}

impl Crop {
    pub fn new(id: CropId) -> Self {
        Crop { id, age: 0, regrow_wait: 0, harvests: 0, dead: false }
    }
    pub fn grown(&self) -> bool {
        self.age >= self.id.def().days()
    }
    pub fn ripe(&self) -> bool {
        !self.dead && self.grown() && self.regrow_wait == 0
    }
    /// 0 (a seed) to 4 (grown).
    pub fn stage(&self) -> u32 {
        let mut acc = 0;
        for (i, d) in self.id.def().stages.iter().enumerate() {
            acc += d;
            if self.age < acc {
                return i as u32;
            }
        }
        4
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Soil {
    pub watered: bool,
    pub crop: Option<Crop>,
    #[serde(default)]
    pub fert: bool,
}

/// What lies on a tile.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Obj {
    Weed,
    Twig,
    Stone,
    Stump(u32),
    Boulder(u32),
    /// a tree: its strength left and its look
    Tree(u32, u8),
    /// something to pick up
    Forage(Item),
    /// set down by the player
    Placed(Item),
}

impl Obj {
    /// The tool that clears it (None: picked up by hand).
    pub fn needs(self) -> Option<Item> {
        match self {
            Obj::Weed => Some(Item::Scythe),
            Obj::Twig | Obj::Stump(_) | Obj::Tree(..) => Some(Item::Axe),
            Obj::Stone | Obj::Boulder(_) | Obj::Placed(_) => Some(Item::Pickaxe),
            Obj::Forage(_) => None,
        }
    }
    /// The tool level it needs.
    pub fn min_level(self) -> u8 {
        match self {
            Obj::Boulder(_) => 1,
            _ => 0,
        }
    }
    /// Whether one can walk through it.
    pub fn blocks(self) -> bool {
        !matches!(self, Obj::Weed | Obj::Forage(_) | Obj::Placed(Item::WoodPath | Item::StonePath))
    }
    pub fn name(self) -> &'static str {
        match self {
            Obj::Weed => "Unkraut",
            Obj::Twig => "Ast",
            Obj::Stone => "Stein",
            Obj::Stump(_) => "Baumstumpf",
            Obj::Boulder(_) => "Felsbrocken",
            Obj::Tree(..) => "Baum",
            Obj::Forage(i) | Obj::Placed(i) => i.name(),
        }
    }
}

pub(super) mod pairs {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S: Serializer, V: Serialize>(m: &BTreeMap<(i32, i32), V>, s: S) -> Result<S::Ok, S::Error> {
        let v: Vec<(&(i32, i32), &V)> = m.iter().collect();
        v.serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>, V: Deserialize<'de>>(d: D) -> Result<BTreeMap<(i32, i32), V>, D::Error> {
        let v: Vec<((i32, i32), V)> = Vec::deserialize(d)?;
        Ok(v.into_iter().collect())
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Farm {
    #[serde(with = "pairs")]
    pub soil: BTreeMap<Tile, Soil>,
    #[serde(with = "pairs")]
    pub objs: BTreeMap<Tile, Obj>,
    /// the greenhouse has been built
    #[serde(default)]
    pub greenhouse: bool,
    /// machines at work
    #[serde(default, with = "pairs")]
    pub work: BTreeMap<Tile, super::machines::Work>,
    /// what lies in the chests
    #[serde(default, with = "pairs")]
    pub chests: BTreeMap<Tile, Vec<Option<super::items::Stack>>>,
}

/// The greenhouse's plot, walls included.
fn on_greenhouse_plot(p: Vec2) -> bool {
    let d = (p - GREENHOUSE_POS).abs();
    d.x < GREENHOUSE_HALF.x + 0.6 && d.y < GREENHOUSE_HALF.y + 0.6
}

/// Inside the greenhouse's walls (where one can till).
pub fn in_greenhouse(t: Tile) -> bool {
    let d = (world_of(t) - GREENHOUSE_POS).abs();
    d.x < GREENHOUSE_HALF.x - 0.7 && d.y < GREENHOUSE_HALF.y - 0.7
}

/// Tiles where nothing may be tilled or set down: the pond, the house and its yard, the shipping bin, the fence.
pub fn reserved(t: Tile) -> bool {
    if !on_farm(t) || t.0 == 0 || t.1 == 0 || t.0 == FARM_W - 1 || t.1 == FARM_H - 1 {
        return true;
    }
    let p = world_of(t);
    let (pc, pr) = FARM_POND;
    p.distance(pc) < pr + 1.2
        || (p - HOUSE_POS).abs().max_element() < 5.5
        || p.distance(SHIP_BIN) < 1.6
        || (p.distance(HOUSE_DOOR) < 2.4)
        || (p - COOP_POS).abs().max_element() < COOP_HALF + 0.6
        || (p - BARN_POS).abs().max_element() < BARN_HALF + 0.6
        || on_greenhouse_plot(p)
}

impl Farm {
    /// A neglected farm: weeds, twigs and stones everywhere, stumps and boulders here and there, young trees round
    /// the edges; the yard before the house is clear.
    pub fn new(seed: u64) -> Farm {
        let mut f = Farm::default();
        let mut r = Rng::new(seed ^ 0xFA_2A);
        let s = seed as u32;
        for y in 0..FARM_H {
            for x in 0..FARM_W {
                let t = (x, y);
                if reserved(t) {
                    continue;
                }
                let p = world_of(t);
                // (the yard before the house, and a first field beside it, are clear)
                if p.distance(HOUSE_DOOR + Vec2::new(0.0, 9.0)) < 13.0 {
                    continue;
                }
                let edge = (x.min(FARM_W - 1 - x).min(y).min(FARM_H - 1 - y)) as f32;
                let wild = value_noise(x as f32 * 0.09, y as f32 * 0.09, s ^ 0x51);
                let roll = r.f();
                let tree_p = if edge < 6.0 { 0.09 } else { 0.012 } * (0.5 + wild);
                let obj = if roll < tree_p {
                    Some(Obj::Tree(tuning::TREE_HP, (hash2(x, y, s) * 6.0) as u8))
                } else if roll < tree_p + 0.006 {
                    Some(Obj::Stump(tuning::STUMP_HP))
                } else if roll < tree_p + 0.010 {
                    Some(Obj::Boulder(tuning::BOULDER_HP))
                } else if roll < tree_p + 0.010 + 0.05 * wild {
                    Some(Obj::Stone)
                } else if roll < tree_p + 0.010 + 0.09 * wild {
                    Some(Obj::Twig)
                } else if roll < tree_p + 0.010 + 0.24 * wild {
                    Some(Obj::Weed)
                } else {
                    None
                };
                if let Some(o) = obj {
                    // (a tree or a big thing needs room round it)
                    if matches!(o, Obj::Tree(..) | Obj::Stump(_) | Obj::Boulder(_)) && f.big_near(t) {
                        continue;
                    }
                    f.objs.insert(t, o);
                }
            }
        }
        f
    }

    fn big_near(&self, t: Tile) -> bool {
        (-1..=1).any(|dx| (-1..=1).any(|dy| matches!(self.objs.get(&(t.0 + dx, t.1 + dy)), Some(Obj::Tree(..) | Obj::Stump(_) | Obj::Boulder(_)))))
    }

    pub fn tillable(&self, t: Tile) -> bool {
        !reserved(t) || (self.greenhouse && in_greenhouse(t))
    }

    /// Whether the player can stand on this tile.
    pub fn blocked(&self, t: Tile) -> bool {
        self.objs.get(&t).is_some_and(|o| o.blocks())
    }

    /// The night on the farm (the new day's date, season and weather given).
    pub fn night(&mut self, day: u32, season: Season, weather: Weather, seed: u64) {
        let mut r = Rng::new(seed ^ (day as u64).wrapping_mul(0x51_7CC1));
        let mut gone = Vec::new();
        for (t, soil) in self.soil.iter_mut() {
            if let Some(c) = soil.crop.as_mut() {
                if !c.dead && !c.id.grows_in(season) && !in_greenhouse(*t) {
                    c.dead = true;
                } else if !c.dead && soil.watered {
                    if c.grown() {
                        c.regrow_wait = c.regrow_wait.saturating_sub(1);
                    } else {
                        c.age += 1;
                        // (fertilized soil sometimes gives a day for free)
                        if soil.fert && !c.grown() && r.chance(0.15) {
                            c.age += 1;
                        }
                    }
                }
            } else if !soil.watered && !soil.fert && r.chance(0.12) {
                gone.push(*t);
            }
            soil.watered = weather.wets() && !in_greenhouse(*t);
        }
        for t in gone {
            self.soil.remove(&t);
        }
        // sprinklers water round themselves in the morning
        let sprinklers: Vec<(Tile, Item)> = self.objs.iter().filter_map(|(t, o)| if let Obj::Placed(i @ (Item::Sprinkler | Item::GoodSprinkler)) = o { Some((*t, *i)) } else { None }).collect();
        for (t, kind) in sprinklers {
            let around: &[(i32, i32)] = if kind == Item::GoodSprinkler { &[(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] } else { &[(0, -1), (-1, 0), (1, 0), (0, 1)] };
            for d in around {
                if let Some(s) = self.soil.get_mut(&(t.0 + d.0, t.1 + d.1)) {
                    s.watered = true;
                }
            }
        }
        // the wild comes back a little: weeds, and in their season things to find
        if season != Season::Winter {
            for _ in 0..r.int(1, 5) {
                let t = (r.int(1, FARM_W - 2), r.int(1, FARM_H - 2));
                if !reserved(t) && !self.objs.contains_key(&t) && !self.soil.contains_key(&t) && world_of(t).distance(HOUSE_DOOR) > 8.0 {
                    self.objs.insert(t, Obj::Weed);
                }
            }
        }
        let finds: &[Item] = match season {
            Season::Spring => &[Item::WildGarlic, Item::Dandelion],
            Season::Summer => &[Item::Raspberry, Item::Chamomile],
            Season::Autumn => &[Item::Blackberry, Item::Hazelnut, Item::Porcini],
            Season::Winter => &[Item::WinterRoot],
        };
        for _ in 0..r.int(0, 2) {
            let t = (r.int(1, FARM_W - 2), r.int(1, FARM_H - 2));
            if !reserved(t) && !self.objs.contains_key(&t) && !self.soil.contains_key(&t) {
                self.objs.insert(t, Obj::Forage(*r.pick(finds)));
            }
        }
    }
}

/// The tile in front of a point, facing a direction (world xz).
pub fn tile_ahead(pos: Vec2, facing: Vec2) -> Tile {
    let p = pos + facing.normalize_or_zero() * tuning::REACH;
    let l = (p - crate::world::layout::FARM_ORIGIN) / TILE;
    (l.x.floor() as i32, l.y.floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_farm_is_overgrown_but_its_yard_is_clear() {
        let f = Farm::new(1);
        assert!(f.objs.len() > 600, "only {} things on the farm", f.objs.len());
        assert!(f.objs.values().filter(|o| matches!(o, Obj::Tree(..))).count() > 40);
        for t in f.objs.keys() {
            assert!(world_of(*t).distance(HOUSE_DOOR) > 5.0, "{t:?} is in the yard");
            assert!(!reserved(*t));
        }
    }

    #[test]
    fn crop_stages_follow_its_days() {
        let mut c = Crop::new(CropId::Potato);
        assert_eq!(c.stage(), 0);
        c.age = 1;
        assert_eq!(c.stage(), 1);
        c.age = 6;
        assert_eq!(c.stage(), 4);
        assert!(c.ripe());
    }
}
