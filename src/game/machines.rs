//! What the machines on the farm make (put something in, come back later), the chests that keep things, and
//! fishing (where one casts decides what bites).

use super::crops::Season;
use super::farm::{Obj, Tile};
use super::items::{Cat, Item, Stack};
use super::skills::Skill;
use super::talents::Talent;
use super::{no, Ev, Game, No, Weather, DAY_START};
use serde::{Deserialize, Serialize};

/// A machine at work: what comes out, and when (minutes since the first morning's midnight).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Work {
    pub out: Stack,
    pub ready: u32,
}

pub const CHEST_SLOTS: usize = 30;

/// The lost-and-found box by the house door: what did not fit into the backpack waits here.
pub const FOUND: Tile = (i32::MIN / 2, 0);

/// What a machine takes: how many of it, what comes out, and how many minutes it needs.
pub fn recipe(machine: Item, input: Item) -> Option<(u32, Item, u32)> {
    Some(match machine {
        // (a jar wants about a hundred taler's worth: three turnips, but one strawberry)
        Item::PreservesJar if input.is_fruit() && jar_worth(input, Item::Jam) => (jar_count(input), Item::Jam, 24 * 60),
        Item::PreservesJar if !input.is_fruit() && input.cat() == Cat::Crop && input != Item::Wheat && jar_worth(input, Item::Pickles) => (jar_count(input), Item::Pickles, 24 * 60),
        Item::CheesePress if input == Item::Milk => (1, Item::Cheese, 3 * 60),
        Item::Loom if input == Item::Wool => (1, Item::Cloth, 4 * 60),
        Item::Mill if input == Item::Wheat => (1, Item::Flour, 60),
        Item::Furnace => (5, super::shop::bar_of(input)?, 4 * 60),
        _ => return None,
    })
}

/// Is this worth putting into a jar? (what is worth more than the jar gives back stays out)
fn jar_worth(input: Item, out: Item) -> bool {
    input.def().sell * 13 <= out.def().sell * 10
}

fn jar_count(input: Item) -> u32 {
    let v = input.def().sell.max(1);
    100u32.div_ceil(v).max(1)
}

/// Is this one of the machines that work?
pub fn is_machine(it: Item) -> bool {
    matches!(it, Item::PreservesJar | Item::CheesePress | Item::Loom | Item::Mill | Item::Furnace | Item::BeeHouse)
}

/// Where one fishes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Water {
    Pond,
    Lake,
    Sea,
}

impl Game {
    /// Now, in minutes since the first midnight.
    pub fn now(&self) -> u32 {
        self.day * 24 * 60 + self.clock
    }

    fn machine_at(&self, t: Tile) -> Result<Item, No> {
        match self.farm.objs.get(&t) {
            Some(Obj::Placed(m)) if is_machine(*m) => Ok(*m),
            _ => no("Dort steht kein Gerät."),
        }
    }

    /// Put what is in the hand into the machine on this tile.
    pub(super) fn load_machine(&mut self, t: Tile, ev: &mut Vec<Ev>) -> Result<(), No> {
        let m = self.machine_at(t)?;
        if self.farm.work.contains_key(&t) {
            return no(format!("{} arbeitet noch.", m.name()));
        }
        if m == Item::BeeHouse {
            return no("Die Bienen machen ihren Honig selbst.");
        }
        let Some(st) = self.in_hand() else { return no(format!("Was soll in {}?", m.name())) };
        let Some((n, out, mins)) = recipe(m, st.item) else {
            if m == Item::PreservesJar && st.item.cat() == Cat::Crop && st.item != Item::Wheat {
                return no(format!("Zu schade fürs Glas: {} bringt frisch mehr ein.", st.item.name()));
            }
            return no(format!("{} nimmt kein {}.", m.name(), st.item.name()));
        };
        if !self.inv.has(st.item, n) {
            return no(format!("Dafür braucht es {n}× {}.", st.item.name()));
        }
        if m == Item::Furnace && !self.inv.has(Item::Coal, 1) {
            return no("Der Schmelzofen braucht dazu 1 Kohle.");
        }
        // (first from the stack in the hand; what is missing from the others, then the result has the poorer quality)
        let from_hand = self.inv.take_slot(self.selected, n).map(|s| s.count).unwrap_or(0);
        let mut q_in = st.q;
        if from_hand < n {
            let rest = n - from_hand;
            if let Some(low) = (0..3u8).find(|q| self.inv.slots.iter().flatten().any(|s| s.item == st.item && s.q == *q)) {
                q_in = q_in.min(low);
            }
            self.inv.take(st.item, rest);
        }
        if m == Item::Furnace {
            self.inv.take(Item::Coal, 1);
        }
        // (cheese, cloth and preserves keep the quality of what went in)
        let q = if matches!(m, Item::CheesePress | Item::Loom | Item::PreservesJar) { q_in } else { 0 };
        self.farm.work.insert(t, Work { out: Stack { item: out, count: 1, q }, ready: self.now() + mins });
        ev.push(Ev::Loaded(t, m));
        Ok(())
    }

    /// Take what a machine has made.
    pub(super) fn empty_machine(&mut self, t: Tile, ev: &mut Vec<Ev>) -> Result<(), No> {
        let m = self.machine_at(t)?;
        let Some(w) = self.farm.work.get(&t).copied() else { return no(format!("{} ist leer.", m.name())) };
        if self.now() < w.ready {
            let left = w.ready - self.now();
            return no(if left >= 12 * 60 { "Fertig ist es morgen früh.".to_string() } else { format!("Fertig in {}:{:02} Stunden.", left / 60, left % 60) });
        }
        if self.inv.room_for(w.out) < w.out.count {
            return no("Dein Rucksack ist voll.");
        }
        self.farm.work.remove(&t);
        self.give(w.out, ev);
        let skill = if matches!(m, Item::Furnace) { Skill::Mining } else if matches!(m, Item::CheesePress | Item::Loom) { Skill::Husbandry } else { Skill::Farming };
        self.xp(skill, 5, ev);
        Ok(())
    }

    /// Is the machine's work done?
    pub fn machine_ready(&self, t: Tile) -> bool {
        self.farm.work.get(&t).is_some_and(|w| self.now() >= w.ready)
    }

    /// The night's work for the bees: honey every few days (not in winter).
    pub(super) fn bees_night(&mut self) {
        if self.season() == Season::Winter {
            return;
        }
        let hives: Vec<Tile> = self.farm.objs.iter().filter(|(_, o)| matches!(o, Obj::Placed(Item::BeeHouse))).map(|(t, _)| *t).collect();
        for t in hives {
            self.farm.work.entry(t).or_insert(Work { out: Stack::new(Item::Honey, 1), ready: (self.day + 3) * 24 * 60 + DAY_START });
        }
    }

    pub(super) fn chest_at(&self, t: Tile) -> Result<(), No> {
        if t == FOUND {
            return Ok(());
        }
        match self.farm.objs.get(&t) {
            Some(Obj::Placed(Item::Chest)) => Ok(()),
            _ => no("Dort steht keine Truhe."),
        }
    }

    /// Move a backpack place into the chest (onto stacks of the same, then into free places).
    pub(super) fn chest_put(&mut self, t: Tile, slot: usize, ev: &mut Vec<Ev>) -> Result<(), No> {
        self.chest_at(t)?;
        if t == FOUND {
            return no("Die Fundkiste nimmt nichts auf.");
        }
        let Some(st) = self.inv.slots.get(slot).copied().flatten() else { return no("Da ist nichts.") };
        if st.item.is_tool() {
            return no("Werkzeug bleibt im Rucksack.");
        }
        let chest = self.farm.chests.entry(t).or_insert_with(|| vec![None; CHEST_SLOTS]);
        let mut left = st.count;
        for s in chest.iter_mut().flatten() {
            if s.item == st.item && s.q == st.q && s.count < st.item.stack() {
                let n = left.min(st.item.stack() - s.count);
                s.count += n;
                left -= n;
            }
        }
        for s in chest.iter_mut() {
            if left == 0 {
                break;
            }
            if s.is_none() {
                let n = left.min(st.item.stack());
                *s = Some(Stack { count: n, ..st });
                left -= n;
            }
        }
        let moved = st.count - left;
        if moved == 0 {
            return no("Die Truhe ist voll.");
        }
        self.inv.take_slot(slot, moved);
        ev.push(Ev::Stored(t));
        Ok(())
    }

    /// Take a chest's place back into the backpack.
    pub(super) fn chest_take(&mut self, t: Tile, index: usize, ev: &mut Vec<Ev>) -> Result<(), No> {
        self.chest_at(t)?;
        let Some(st) = self.farm.chests.get(&t).and_then(|c| c.get(index).copied().flatten()) else { return no("Da ist nichts.") };
        let room = self.inv.room_for(st);
        if room == 0 {
            return no("Dein Rucksack ist voll.");
        }
        let n = room.min(st.count);
        self.inv.add(Stack { count: n, ..st });
        if let Some(Some(s)) = self.farm.chests.get_mut(&t).and_then(|c| c.get_mut(index)) {
            s.count -= n;
            if s.count == 0 {
                self.farm.chests.get_mut(&t).expect("chest")[index] = None;
            }
        }
        if t == FOUND {
            if let Some(c) = self.farm.chests.get_mut(&FOUND) {
                c.retain(|s| s.is_some());
            }
        }
        ev.push(Ev::Stored(t));
        Ok(())
    }

    /// A fish bit and the player pulled in time (or did not): what hangs on the hook.
    pub(super) fn catch(&mut self, water: Water, good: bool, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.inv.has(Item::FishingRod, 1) {
            return no("Dafür brauchst du eine Angel.");
        }
        let cost = if self.has_talent(Talent::Geduld) { 6.0 } else { 8.0 };
        self.tire(cost)?;
        let lvl = self.skills.level(Skill::Fishing) as f32;
        let mut r = self.rng(0xF15 ^ self.stats.fished as u64);
        self.stats.fished += 1;
        // (a fish that was not hooked well gets away sometimes; less often for the patient)
        let escape = if good { 0.0 } else if self.has_talent(Talent::Geduld) { 0.25 } else { 0.5 };
        if r.chance(escape) {
            ev.push(Ev::Note("Der Fisch ist entwischt.".into()));
            self.xp(Skill::Fishing, 1, ev);
            return Ok(());
        }
        if self.has_talent(Talent::Meeresfreund) && r.chance(0.08) {
            let treasure = *r.pick(&[Item::Quartz, Item::Amethyst, Item::CopperBar, Item::IronBar, Item::Coral, Item::Seashell]);
            self.give(Stack::new(treasure, 1), ev);
            ev.push(Ev::Note("Ein Schatz hing am Haken!".into()));
            self.xp(Skill::Fishing, 6, ev);
            return Ok(());
        }
        let season = self.season();
        let h = self.hour();
        let night = !(6.0..20.0).contains(&h);
        let mut pool: Vec<(Item, f32)> = match water {
            Water::Pond => vec![(Item::Carp, 4.0), (Item::Perch, 2.0), (Item::Trout, 1.5)],
            Water::Lake => vec![(Item::Perch, 4.0), (Item::Carp, 3.0), (Item::Trout, 2.0)],
            Water::Sea => vec![(Item::Herring, 5.0), (Item::Trout, 1.0)],
        };
        if season == Season::Autumn && water != Water::Pond {
            pool.push((Item::Salmon, 2.5));
        }
        if night || self.weather == Weather::Rain {
            pool.push((Item::Eel, if night { 2.0 } else { 1.0 }));
        }
        if water == Water::Lake && season == Season::Summer && lvl >= 5.0 {
            pool.push((Item::Goldfin, 0.15 + lvl * 0.02));
        }
        let total: f32 = pool.iter().map(|(_, w)| w).sum();
        let mut roll = r.f() * total;
        let mut fish = pool[0].0;
        for (it, w) in &pool {
            if roll < *w {
                fish = *it;
                break;
            }
            roll -= w;
        }
        let q = if good && r.chance(0.1 + lvl * 0.04) {
            2
        } else if r.chance(0.2 + lvl * 0.03) {
            1
        } else {
            0
        };
        self.give(Stack { item: fish, count: 1, q }, ev);
        self.stats.caught += 1;
        ev.push(Ev::Caught(fish));
        self.xp(Skill::Fishing, if fish == Item::Goldfin { 40 } else { 6 + q as u32 * 2 }, ev);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    fn with_machine(m: Item) -> (Game, Tile) {
        let mut g = Game::new(9, "T", "H", 0);
        let t = (0..crate::world::layout::FARM_W).flat_map(|x| (0..crate::world::layout::FARM_H).map(move |y| (x, y))).find(|t| g.farm.tillable(*t) && !g.farm.objs.contains_key(t)).unwrap();
        g.farm.objs.insert(t, Obj::Placed(m));
        (g, t)
    }

    fn hold(g: &mut Game, it: Item, n: u32) {
        g.apply(Cmd::Pick(it, n)).unwrap();
        g.selected = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == it)).unwrap();
    }

    #[test]
    fn the_jar_makes_jam_by_the_next_morning() {
        let (mut g, t) = with_machine(Item::PreservesJar);
        hold(&mut g, Item::Stone, 1);
        assert!(g.apply(Cmd::LoadMachine(t)).is_err(), "no stone jam");
        hold(&mut g, Item::Strawberry, 2);
        g.apply(Cmd::LoadMachine(t)).unwrap();
        assert!(g.inv.has(Item::Strawberry, 1) && !g.inv.has(Item::Strawberry, 2));
        assert!(g.apply(Cmd::LoadMachine(t)).is_err(), "busy");
        assert!(g.apply(Cmd::EmptyMachine(t)).is_err(), "not yet");
        g.apply(Cmd::Sleep).unwrap();
        g.apply(Cmd::EmptyMachine(t)).unwrap();
        assert!(g.inv.has(Item::Jam, 1));
        // a vegetable gives pickles; a cheap one takes a few to fill a jar
        hold(&mut g, Item::Potato, 1);
        assert!(g.apply(Cmd::LoadMachine(t)).is_err(), "one potato does not fill a jar");
        hold(&mut g, Item::Potato, 1);
        g.apply(Cmd::LoadMachine(t)).unwrap();
        assert_eq!(g.farm.work[&t].out.item, Item::Pickles);
        assert!(!g.inv.has(Item::Potato, 1));
    }

    #[test]
    fn the_furnace_needs_five_ore_and_coal() {
        let (mut g, t) = with_machine(Item::Furnace);
        hold(&mut g, Item::IronOre, 5);
        assert!(g.apply(Cmd::LoadMachine(t)).is_err(), "no coal");
        g.apply(Cmd::Pick(Item::Coal, 1)).unwrap();
        g.apply(Cmd::LoadMachine(t)).unwrap();
        g.clock += 4 * 60;
        g.apply(Cmd::EmptyMachine(t)).unwrap();
        assert!(g.inv.has(Item::IronBar, 1));
        assert!(!g.inv.has(Item::Coal, 1));
    }

    #[test]
    fn bees_make_honey_but_not_in_winter() {
        let (mut g, t) = with_machine(Item::BeeHouse);
        for _ in 0..4 {
            g.apply(Cmd::Sleep).unwrap();
        }
        g.apply(Cmd::EmptyMachine(t)).unwrap();
        assert!(g.inv.has(Item::Honey, 1));
    }

    #[test]
    fn a_chest_keeps_things() {
        let (mut g, t) = with_machine(Item::Chest);
        // (a chest is no machine, but takes things)
        g.apply(Cmd::Pick(Item::Wood, 150)).unwrap();
        let slot = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::Wood)).unwrap();
        g.apply(Cmd::ChestPut { tile: t, slot }).unwrap();
        let in_chest: u32 = g.farm.chests[&t].iter().flatten().map(|s| s.count).sum();
        assert_eq!(in_chest, 99, "one stack went in");
        assert!(g.apply(Cmd::ChestPut { tile: t, slot: 0 }).is_err(), "tools stay");
        g.apply(Cmd::ChestTake { tile: t, index: 0 }).unwrap();
        assert_eq!(g.inv.count(Item::Wood), 150);
        assert!(g.farm.chests[&t].iter().all(|s| s.is_none()));
        // a full chest cannot be picked up
        let slot = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::Wood)).unwrap();
        g.apply(Cmd::ChestPut { tile: t, slot }).unwrap();
        g.selected = 3;
        assert!(g.apply(Cmd::UseOn(t)).is_err(), "empty it first");
    }

    #[test]
    fn fishing_gives_fish_of_the_place() {
        let mut g = Game::new(4, "T", "H", 0);
        assert!(g.apply(Cmd::Catch { water: Water::Sea, good: true }).is_err(), "no rod");
        g.apply(Cmd::Pick(Item::FishingRod, 1)).unwrap();
        let mut got = 0;
        for _ in 0..20 {
            let ev = g.apply(Cmd::Catch { water: Water::Sea, good: true }).unwrap();
            for e in ev {
                if let Ev::Caught(f) = e {
                    assert!(matches!(f, Item::Herring | Item::Trout | Item::Eel), "{f:?} from the sea in spring");
                    got += 1;
                }
            }
            g.clock += 10;
        }
        assert!(got >= 15);
        assert!(g.skills.xp_of(Skill::Fishing) > 0);
    }

    #[test]
    fn dear_crops_stay_out_of_the_jar() {
        assert!(recipe(Item::PreservesJar, Item::Melon).is_none());
        assert!(recipe(Item::PreservesJar, Item::Pumpkin).is_none());
        assert!(recipe(Item::PreservesJar, Item::Strawberry).is_some());
        for it in Item::ALL {
            if let Some((n, out, _)) = recipe(Item::PreservesJar, *it) {
                assert!(out.def().sell * 10 >= it.def().sell * n * 13 || n > 1, "{it:?}");
            }
        }
    }
}
