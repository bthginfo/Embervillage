//! The player's house: going in and out, the furniture set down inside (on a grid, turned four ways), wallpaper and
//! floor, the house made bigger at the carpenter's (the first time with a kitchen), and cooking in that kitchen.

use super::craft::Recipe;
use super::items::{Cat, Item, Stack};
use super::shop::ShopId;
use super::skills::Skill;
use super::talents::Talent;
use super::{no, Ev, Game, No};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A cell of the floor inside (x to the east, y to the south), counted from the north-west corner.
pub type Cell = (i32, i32);

/// The floor's size (cells of 2 m) for each stage of the house.
pub const SIZES: [(i32, i32); 3] = [(6, 5), (8, 6), (10, 8)];
/// Where the bed stands at first.
pub const BED_CELL: Cell = (0, 0);

pub const WALLS: [(&str, u64); 4] = [("Weißer Putz", 0), ("Rosentapete", 800), ("Grüne Streifen", 800), ("Holzvertäfelung", 1500)];
pub const FLOORS: [(&str, u64); 4] = [("Dielen", 0), ("Helle Dielen", 600), ("Steinfliesen", 1000), ("Roter Teppich", 1200)];

/// What making the house bigger costs: money, wood, stone, hardwood.
pub fn upgrade_cost(next: u8) -> Option<(u64, u32, u32, u32)> {
    Some(match next {
        1 => (10_000, 300, 100, 0),
        2 => (30_000, 200, 200, 50),
        _ => return None,
    })
}

/// The house (saved).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Home {
    pub level: u8,
    /// what stands where, and how it is turned (0..4)
    #[serde(with = "super::farm::pairs")]
    pub furniture: BTreeMap<Cell, (Item, u8)>,
    pub wall: u8,
    pub floor: u8,
}

impl Default for Home {
    fn default() -> Home {
        let mut furniture = BTreeMap::new();
        furniture.insert(BED_CELL, (Item::Bed, 0));
        Home { level: 0, furniture, wall: 0, floor: 0 }
    }
}

impl Home {
    pub fn size(&self) -> (i32, i32) {
        SIZES[self.level.min(2) as usize]
    }
    /// The cell inside the door (kept free).
    pub fn door(&self) -> Cell {
        let (w, h) = self.size();
        (w / 2, h - 1)
    }
    /// The kitchen's cell (from the first stage on): the north-east corner.
    pub fn kitchen(&self) -> Option<Cell> {
        (self.level >= 1).then(|| (self.size().0 - 1, 0))
    }
    pub fn inside(&self, c: Cell) -> bool {
        let (w, h) = self.size();
        c.0 >= 0 && c.1 >= 0 && c.0 < w && c.1 < h
    }
    /// Whether something may be set down here.
    pub fn free(&self, c: Cell) -> bool {
        self.inside(c) && c != self.door() && Some(c) != self.kitchen() && !self.furniture.contains_key(&c)
    }
    pub fn beds(&self) -> usize {
        self.furniture.values().filter(|(i, _)| matches!(i, Item::Bed | Item::BigBed)).count()
    }
}

/// What can be cooked in the kitchen.
pub const COOKING: &[Recipe] = &[
    Recipe { out: Item::Omelet, count: 1, needs: &[(Item::Egg, 1), (Item::Milk, 1)], learn: None },
    Recipe { out: Item::BakedPotato, count: 1, needs: &[(Item::Potato, 1), (Item::Milk, 1)], learn: None },
    Recipe { out: Item::Salad, count: 1, needs: &[(Item::WildGarlic, 1), (Item::Dandelion, 1)], learn: None },
    Recipe { out: Item::Tea, count: 1, needs: &[(Item::Chamomile, 2)], learn: None },
    Recipe { out: Item::Bread, count: 1, needs: &[(Item::Flour, 2)], learn: None },
    Recipe { out: Item::VeggieSoup, count: 1, needs: &[(Item::Turnip, 1), (Item::Potato, 1), (Item::Cauliflower, 1)], learn: Some((Skill::Farming, 3)) },
    Recipe { out: Item::MushroomPan, count: 1, needs: &[(Item::Porcini, 1), (Item::Morel, 1)], learn: Some((Skill::Foraging, 3)) },
    Recipe { out: Item::BerryTart, count: 1, needs: &[(Item::Flour, 1), (Item::Raspberry, 2), (Item::Blackberry, 2)], learn: Some((Skill::Foraging, 4)) },
    Recipe { out: Item::StrawberryCake, count: 1, needs: &[(Item::Flour, 2), (Item::Strawberry, 3), (Item::Egg, 1)], learn: Some((Skill::Farming, 5)) },
    Recipe { out: Item::PumpkinSoup, count: 1, needs: &[(Item::Pumpkin, 1), (Item::Milk, 1)], learn: Some((Skill::Farming, 6)) },
    Recipe { out: Item::FishStew, count: 1, needs: &[(Item::Trout, 1), (Item::Perch, 1), (Item::Potato, 1)], learn: Some((Skill::Fishing, 3)) },
];

impl Game {
    pub(super) fn enter_house(&mut self, ev: &mut Vec<Ev>) -> Result<(), No> {
        if self.mine.floor > 0 {
            return no("Du bist in der Mine.");
        }
        self.inside = true;
        ev.push(Ev::Inside(true));
        Ok(())
    }

    pub(super) fn leave_house(&mut self, ev: &mut Vec<Ev>) {
        self.inside = false;
        ev.push(Ev::Inside(false));
    }

    pub(super) fn place_furniture(&mut self, at: Cell, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.inside {
            return no("Möbel kommen ins Haus.");
        }
        let Some(st) = self.in_hand() else { return no("Du hast nichts in der Hand.") };
        if st.item.cat() != Cat::Furniture {
            return no(format!("{} ist kein Möbelstück.", st.item.name()));
        }
        if !self.home.free(at) {
            return no("Dort ist kein Platz.");
        }
        self.home.furniture.insert(at, (st.item, 0));
        self.inv.take_slot(self.selected, 1);
        ev.push(Ev::Furnished(at, Some(st.item)));
        Ok(())
    }

    pub(super) fn take_furniture(&mut self, at: Cell, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.inside {
            return no("Du bist nicht im Haus.");
        }
        let Some((item, _)) = self.home.furniture.get(&at).copied() else { return no("Dort steht nichts.") };
        if matches!(item, Item::Bed | Item::BigBed) && self.home.beds() <= 1 {
            return no("Ohne Bett kannst du nicht schlafen.");
        }
        if self.inv.room_for(Stack::new(item, 1)) == 0 {
            return no("Dein Rucksack ist voll.");
        }
        self.home.furniture.remove(&at);
        self.give(Stack::new(item, 1), ev);
        ev.push(Ev::Furnished(at, None));
        Ok(())
    }

    pub(super) fn turn_furniture(&mut self, at: Cell, ev: &mut Vec<Ev>) -> Result<(), No> {
        let Some(f) = self.home.furniture.get_mut(&at) else { return no("Dort steht nichts.") };
        f.1 = (f.1 + 1) % 4;
        let item = f.0;
        ev.push(Ev::Furnished(at, Some(item)));
        Ok(())
    }

    fn carpenter_open(&self) -> Result<(), No> {
        if !ShopId::Carpenter.open(self.hour(), self.weekday_n()) {
            return no("Die Schreinerei hat geschlossen.");
        }
        Ok(())
    }

    /// The cost of the next stage of the house, with the builder's talent.
    pub fn home_upgrade_cost(&self) -> Option<(u64, u32, u32, u32)> {
        let (m, w, s, h) = upgrade_cost(self.home.level + 1)?;
        let k = if self.has_talent(Talent::Baumeister) { 0.75 } else { 1.0 };
        Some(((m as f32 * k) as u64, (w as f32 * k) as u32, (s as f32 * k) as u32, (h as f32 * k) as u32))
    }

    pub(super) fn upgrade_home(&mut self, ev: &mut Vec<Ev>) -> Result<(), No> {
        self.carpenter_open()?;
        let Some((m, w, s, h)) = self.home_upgrade_cost() else { return no("Größer geht es nicht.") };
        if self.money < m || !self.inv.has(Item::Wood, w) || !self.inv.has(Item::Stone, s) || !self.inv.has(Item::Hardwood, h) {
            let hw = if h > 0 { format!(", {h} Hartholz") } else { String::new() };
            return no(format!("Dafür braucht Greta {m} Taler, {w} Holz, {s} Stein{hw}."));
        }
        self.money -= m;
        self.stats.spent += m;
        self.inv.take(Item::Wood, w);
        self.inv.take(Item::Stone, s);
        self.inv.take(Item::Hardwood, h);
        self.home.level += 1;
        // (the new kitchen corner and the door stay free: what stood there comes back)
        let blocked: Vec<Cell> = self.home.furniture.keys().copied().filter(|c| Some(*c) == self.home.kitchen() || *c == self.home.door()).collect();
        for c in blocked {
            if let Some((it, _)) = self.home.furniture.remove(&c) {
                self.give(Stack::new(it, 1), ev);
            }
        }
        ev.push(Ev::Money(-(m as i64)));
        ev.push(Ev::HomeUpgraded(self.home.level));
        Ok(())
    }

    /// What the greenhouse costs: money, wood, stone, copper bars.
    pub fn greenhouse_cost(&self) -> (u64, u32, u32, u32) {
        let k = if self.has_talent(Talent::Baumeister) { 0.75 } else { 1.0 };
        ((20_000.0 * k) as u64, (300.0 * k) as u32, (100.0 * k) as u32, (10.0 * k) as u32)
    }

    pub(super) fn build_greenhouse(&mut self, ev: &mut Vec<Ev>) -> Result<(), No> {
        self.carpenter_open()?;
        if self.farm.greenhouse {
            return no("Du hast schon ein Gewächshaus.");
        }
        let (m, w, s, c) = self.greenhouse_cost();
        if self.money < m || !self.inv.has(Item::Wood, w) || !self.inv.has(Item::Stone, s) || !self.inv.has(Item::CopperBar, c) {
            return no(format!("Dafür braucht Greta {m} Taler, {w} Holz, {s} Stein und {c} Kupferbarren."));
        }
        self.money -= m;
        self.stats.spent += m;
        self.inv.take(Item::Wood, w);
        self.inv.take(Item::Stone, s);
        self.inv.take(Item::CopperBar, c);
        self.farm.greenhouse = true;
        // (an older farm may still have weeds or stones on the plot)
        // (the plot and a strip around it are cleared: no tree grows into the glass)
        self.farm.objs.retain(|t, _| {
            let d = (super::farm::world_of(*t) - crate::world::layout::GREENHOUSE_POS).abs();
            !(d.x < crate::world::layout::GREENHOUSE_HALF.x + 2.5 && d.y < crate::world::layout::GREENHOUSE_HALF.y + 2.5)
        });
        ev.push(Ev::Money(-(m as i64)));
        ev.push(Ev::GreenhouseBuilt);
        Ok(())
    }

    pub(super) fn decorate(&mut self, wall: bool, style: u8, ev: &mut Vec<Ev>) -> Result<(), No> {
        self.carpenter_open()?;
        let list = if wall { &WALLS } else { &FLOORS };
        let Some((_, cost)) = list.get(style as usize).copied() else { return no("Das gibt es nicht.") };
        let now = if wall { self.home.wall } else { self.home.floor };
        if now == style {
            return no("Das hast du schon.");
        }
        if self.money < cost {
            return no("Dafür reicht dein Geld nicht.");
        }
        self.money -= cost;
        self.stats.spent += cost;
        if wall {
            self.home.wall = style;
        } else {
            self.home.floor = style;
        }
        if cost > 0 {
            ev.push(Ev::Money(-(cost as i64)));
        }
        ev.push(Ev::Decorated);
        Ok(())
    }

    pub(super) fn cook(&mut self, out: Item, ev: &mut Vec<Ev>) -> Result<(), No> {
        if self.home.kitchen().is_none() {
            return no("Dafür brauchst du eine Küche (Hausausbau bei Greta).");
        }
        if !self.inside {
            return no("Gekocht wird in deiner Küche.");
        }
        let Some(r) = COOKING.iter().find(|r| r.out == out) else { return no("Dafür gibt es kein Rezept.") };
        if !r.known(self) {
            let (s, l) = r.learn.expect("learn");
            return no(format!("Das lernst du mit {} Stufe {}.", s.name(), l));
        }
        if !r.needs.iter().all(|(i, n)| self.inv.has(*i, *n)) {
            return no("Dafür fehlen dir noch Zutaten.");
        }
        let st = Stack::new(out, r.count);
        let mut trial = self.inv.clone();
        for (i, n) in r.needs {
            trial.take(*i, *n);
        }
        if trial.room_for(st) < r.count {
            return no("Dein Rucksack ist voll.");
        }
        self.inv = trial;
        self.give(st, ev);
        self.stats.cooked += 1;
        ev.push(Ev::Crafted(out));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    fn at_carpenter() -> Game {
        let mut g = Game::new(5, "T", "H", 0);
        g.clock = 11 * 60;
        g
    }

    #[test]
    fn furniture_goes_in_and_comes_out() {
        let mut g = at_carpenter();
        assert!(g.home.furniture.contains_key(&BED_CELL));
        g.apply(Cmd::Pick(Item::Chair, 1)).unwrap();
        let slot = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::Chair)).unwrap();
        g.selected = slot;
        // (only inside)
        assert!(g.apply(Cmd::PlaceFurniture((2, 1))).is_err());
        g.apply(Cmd::EnterHouse).unwrap();
        assert!(g.apply(Cmd::PlaceFurniture(g.home.door())).is_err(), "the door stays free");
        assert!(g.apply(Cmd::PlaceFurniture(BED_CELL)).is_err(), "the bed is there");
        g.apply(Cmd::PlaceFurniture((2, 1))).unwrap();
        assert_eq!(g.home.furniture.get(&(2, 1)), Some(&(Item::Chair, 0)));
        assert!(!g.inv.has(Item::Chair, 1));
        g.apply(Cmd::TurnFurniture((2, 1))).unwrap();
        assert_eq!(g.home.furniture[&(2, 1)].1, 1);
        g.apply(Cmd::TakeFurniture((2, 1))).unwrap();
        assert!(g.inv.has(Item::Chair, 1));
        assert!(g.apply(Cmd::TakeFurniture(BED_CELL)).is_err(), "the only bed stays");
        // a seed is no furniture
        g.selected = 5;
        assert!(g.apply(Cmd::PlaceFurniture((3, 1))).is_err());
    }

    #[test]
    fn the_house_grows_and_gets_a_kitchen() {
        let mut g = at_carpenter();
        assert!(g.apply(Cmd::UpgradeHome).is_err(), "too poor");
        g.money = 50_000;
        g.apply(Cmd::Pick(Item::Wood, 300)).unwrap();
        g.apply(Cmd::Pick(Item::Stone, 100)).unwrap();
        g.apply(Cmd::Pick(Item::Egg, 1)).unwrap();
        g.apply(Cmd::Pick(Item::Milk, 1)).unwrap();
        g.apply(Cmd::EnterHouse).unwrap();
        assert!(g.apply(Cmd::Cook(Item::Omelet)).is_err(), "no kitchen yet");
        g.apply(Cmd::UpgradeHome).unwrap();
        assert_eq!(g.home.level, 1);
        assert_eq!(g.home.size(), (8, 6));
        assert_eq!(g.money, 40_000);
        assert!(!g.home.free(g.home.kitchen().unwrap()));
        g.apply(Cmd::Cook(Item::Omelet)).unwrap();
        assert!(g.inv.has(Item::Omelet, 1));
        assert!(!g.inv.has(Item::Egg, 1));
        assert!(g.apply(Cmd::Cook(Item::Omelet)).is_err(), "no more eggs");
        assert!(g.apply(Cmd::Cook(Item::FishStew)).is_err(), "not learnt");
        // wallpaper
        g.apply(Cmd::Decorate { wall: true, style: 1 }).unwrap();
        assert_eq!(g.home.wall, 1);
        assert!(g.apply(Cmd::Decorate { wall: true, style: 1 }).is_err());
        // closed at night
        g.clock = 22 * 60;
        assert!(g.apply(Cmd::Decorate { wall: false, style: 2 }).is_err());
    }

    #[test]
    fn the_greenhouse_grows_out_of_season() {
        use crate::game::farm::in_greenhouse;
        let mut g = at_carpenter();
        let t = (0..crate::world::layout::FARM_W).flat_map(|x| (0..crate::world::layout::FARM_H).map(move |y| (x, y))).find(|t| in_greenhouse(*t)).expect("a greenhouse tile");
        assert!(!g.farm.tillable(t), "not before it is built");
        g.money = 30_000;
        for (it, n) in [(Item::Wood, 300), (Item::Stone, 100), (Item::CopperBar, 10), (Item::MelonSeeds, 1)] {
            g.apply(Cmd::Pick(it, n)).unwrap();
        }
        g.apply(Cmd::BuildGreenhouse).unwrap();
        assert!(g.farm.tillable(t));
        g.farm.soil.insert(t, crate::game::farm::Soil { watered: false, crop: None, fert: false });
        g.selected = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::MelonSeeds)).unwrap();
        // (a summer crop in spring, inside)
        g.apply(Cmd::UseOn(t)).unwrap();
        assert!(g.farm.soil[&t].crop.is_some());
        g.farm.soil.get_mut(&t).unwrap().watered = true;
        g.apply(Cmd::Sleep).unwrap();
        let c = g.farm.soil[&t].crop.unwrap();
        assert!(!c.dead);
        assert_eq!(c.age, 1);
        assert!(!g.farm.soil[&t].watered, "rain does not water inside");
    }

    #[test]
    fn one_wakes_in_bed() {
        let mut g = at_carpenter();
        assert!(!g.inside);
        g.apply(Cmd::Sleep).unwrap();
        assert!(g.inside);
    }
}
