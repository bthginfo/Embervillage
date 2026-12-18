//! Animals on the farm: the coop (hens) and the barn (cows, sheep), hay, petting, their goods each morning, and
//! young ones when two grown animals of a kind are happy.

use super::items::{Item, Stack};
use super::skills::Skill;
use super::talents::Talent;
use super::{no, Ev, Game, No};
use crate::util::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Kind {
    Hen,
    Cow,
    Sheep,
}

pub struct KindDef {
    pub name: &'static str,
    pub price: u64,
    pub product: Item,
    /// days between two of its goods
    pub every: u32,
    /// days until grown
    pub grown: u32,
    pub house: House,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum House {
    Coop,
    Barn,
}

impl House {
    pub fn name(self) -> &'static str {
        match self {
            House::Coop => "Hühnerstall",
            House::Barn => "Stall",
        }
    }
    /// money, wood, stone
    pub fn cost(self) -> (u64, u32, u32) {
        match self {
            House::Coop => (3000, 150, 50),
            House::Barn => (5000, 250, 100),
        }
    }
    pub fn room(self) -> usize {
        match self {
            House::Coop => 6,
            House::Barn => 6,
        }
    }
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Hen, Kind::Cow, Kind::Sheep];
    pub fn def(self) -> &'static KindDef {
        match self {
            Kind::Hen => &KindDef { name: "Huhn", price: 600, product: Item::Egg, every: 1, grown: 3, house: House::Coop },
            Kind::Cow => &KindDef { name: "Kuh", price: 1500, product: Item::Milk, every: 1, grown: 5, house: House::Barn },
            Kind::Sheep => &KindDef { name: "Schaf", price: 1200, product: Item::Wool, every: 3, grown: 4, house: House::Barn },
        }
    }
}

const NAMES: &[&str] = &["Berta", "Flocke", "Erbse", "Tupfen", "Klara", "Muffin", "Hilde", "Krümel", "Wolke", "Lotte", "Paula", "Knöpfchen", "Frieda", "Socke", "Mimi", "Bruni", "Kiesel", "Anni"];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Animal {
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    pub born: u32,
    /// how much it likes the player (0..1000)
    pub love: i32,
    pub fed: bool,
    pub petted: bool,
    /// its good waits to be taken (quality)
    pub ready: Option<u8>,
    pub last_good: u32,
    /// bought grown (born on the farm otherwise)
    #[serde(default)]
    pub bought: bool,
}

impl Animal {
    pub fn grown(&self, day: u32) -> bool {
        self.bought || day >= self.born + self.kind.def().grown
    }
    pub fn hearts(&self) -> i32 {
        self.love / 200
    }
}

/// The animals and their houses (saved).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Ranch {
    pub coop: bool,
    pub barn: bool,
    pub animals: Vec<Animal>,
    /// hay in the feeders
    pub hay: u32,
    pub next_id: u32,
    /// the houses made bigger
    #[serde(default)]
    pub big: Vec<House>,
}

impl Ranch {
    pub fn has(&self, h: House) -> bool {
        match h {
            House::Coop => self.coop,
            House::Barn => self.barn,
        }
    }
    /// How many fit in this house.
    pub fn room(&self, h: House) -> usize {
        if self.big.contains(&h) {
            h.room() * 2
        } else {
            h.room()
        }
    }
    pub fn count_in(&self, h: House) -> usize {
        self.animals.iter().filter(|a| a.kind.def().house == h).count()
    }
}

impl Game {
    /// What building this house costs this player: money, wood, stone.
    pub fn build_cost(&self, h: House) -> (u64, u32, u32) {
        let (m, w, s) = h.cost();
        let k = if self.has_talent(Talent::Baumeister) { 0.75 } else { 1.0 };
        ((m as f32 * k) as u64, (w as f32 * k) as u32, (s as f32 * k) as u32)
    }

    pub(super) fn build_house(&mut self, h: House, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.shop_open(super::shop::ShopId::Ranch) {
            return no(format!("Martas Tierhof hat gerade zu (geöffnet {}).", super::shop::ShopId::Ranch.hours()));
        }
        if self.ranch.has(h) {
            return no(format!("Du hast schon einen {}.", h.name()));
        }
        let (m, w, s) = self.build_cost(h);
        if self.money < m || !self.inv.has(Item::Wood, w) || !self.inv.has(Item::Stone, s) {
            return no(format!("Ein {} kostet {} Taler, {} Holz und {} Stein.", h.name(), m, w, s));
        }
        self.money -= m;
        self.stats.spent += m;
        self.inv.take(Item::Wood, w);
        self.inv.take(Item::Stone, s);
        match h {
            House::Coop => self.ranch.coop = true,
            House::Barn => self.ranch.barn = true,
        }
        // (an older farm may still have weeds or stones on the plot)
        self.farm.objs.retain(|t, _| !super::farm::reserved(*t));
        self.farm.soil.retain(|t, _| !super::farm::reserved(*t));
        ev.push(Ev::Money(-(m as i64)));
        ev.push(Ev::Built(h));
        Ok(())
    }

    /// What making a house bigger costs: money, wood, stone.
    pub fn enlarge_cost(&self, h: House) -> (u64, u32, u32) {
        let (m, w, s) = match h {
            House::Coop => (4000, 200, 50),
            House::Barn => (7000, 300, 150),
        };
        let k = if self.has_talent(Talent::Baumeister) { 0.75 } else { 1.0 };
        ((m as f32 * k) as u64, (w as f32 * k) as u32, (s as f32 * k) as u32)
    }

    pub(super) fn enlarge(&mut self, h: House, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.shop_open(super::shop::ShopId::Ranch) {
            return no(format!("Martas Tierhof hat gerade zu (geöffnet {}).", super::shop::ShopId::Ranch.hours()));
        }
        if !self.ranch.has(h) {
            return no(format!("Du hast noch keinen {}.", h.name()));
        }
        if self.ranch.big.contains(&h) {
            return no("Größer geht es nicht.");
        }
        let (m, w, s) = self.enlarge_cost(h);
        if self.money < m || !self.inv.has(Item::Wood, w) || !self.inv.has(Item::Stone, s) {
            return no(format!("Dafür braucht Marta {m} Taler, {w} Holz und {s} Stein."));
        }
        self.money -= m;
        self.stats.spent += m;
        self.inv.take(Item::Wood, w);
        self.inv.take(Item::Stone, s);
        self.ranch.big.push(h);
        ev.push(Ev::Money(-(m as i64)));
        ev.push(Ev::Enlarged(h));
        Ok(())
    }

    pub(super) fn buy_animal(&mut self, k: Kind, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.shop_open(super::shop::ShopId::Ranch) {
            return no(format!("Martas Tierhof hat gerade zu (geöffnet {}).", super::shop::ShopId::Ranch.hours()));
        }
        let d = k.def();
        if !self.ranch.has(d.house) {
            return no(format!("Für ein {} brauchst du erst einen {}.", d.name, d.house.name()));
        }
        if self.ranch.count_in(d.house) >= self.ranch.room(d.house) {
            return no(format!("Im {} ist kein Platz mehr.", d.house.name()));
        }
        if self.money < d.price {
            return no("Dafür reicht dein Geld nicht.");
        }
        self.money -= d.price;
        self.stats.spent += d.price;
        ev.push(Ev::Money(-(d.price as i64)));
        let a = self.new_animal(k, self.day);
        if let Some(x) = self.ranch.animals.last_mut() {
            x.bought = true;
            x.last_good = self.day.saturating_sub(1);
        }
        ev.push(Ev::NewAnimal(a));
        Ok(())
    }

    fn new_animal(&mut self, k: Kind, born: u32) -> u32 {
        self.ranch.next_id += 1;
        let id = self.ranch.next_id;
        let used: Vec<&str> = self.ranch.animals.iter().map(|a| a.name.as_str()).collect();
        let mut r = Rng::new(self.seed ^ (id as u64 * 7717));
        let mut name = r.pick(NAMES).to_string();
        for _ in 0..20 {
            if !used.contains(&name.as_str()) {
                break;
            }
            name = r.pick(NAMES).to_string();
        }
        self.ranch.animals.push(Animal { id, kind: k, name, born, love: 100, fed: true, petted: false, ready: None, last_good: self.day, bought: false });
        id
    }

    pub(super) fn pet(&mut self, id: u32, ev: &mut Vec<Ev>) -> Result<(), No> {
        let twice = self.has_talent(Talent::Hirte);
        let Some(a) = self.ranch.animals.iter_mut().find(|a| a.id == id) else { return no("Dieses Tier gibt es nicht.") };
        if a.petted {
            return no(format!("{} ist heute schon gestreichelt.", a.name));
        }
        a.petted = true;
        a.love = (a.love + if twice { 30 } else { 15 }).min(1000);
        ev.push(Ev::Petted(id));
        self.xp(Skill::Husbandry, 5, ev);
        Ok(())
    }

    /// Take its egg, milk or wool.
    pub(super) fn collect(&mut self, id: u32, ev: &mut Vec<Ev>) -> Result<(), No> {
        let Some(a) = self.ranch.animals.iter().find(|a| a.id == id).cloned() else { return no("Dieses Tier gibt es nicht.") };
        let Some(q) = a.ready else { return no(format!("{} hat heute nichts für dich.", a.name)) };
        let item = if a.kind == Kind::Hen && a.love > 700 && q == 2 { Item::BigEgg } else { a.kind.def().product };
        let st = Stack { item, count: 1, q };
        if self.inv.room_for(st) == 0 {
            return no("Dein Rucksack ist voll.");
        }
        if let Some(a) = self.ranch.animals.iter_mut().find(|a| a.id == id) {
            a.ready = None;
        }
        self.give(st, ev);
        self.xp(Skill::Husbandry, 6, ev);
        Ok(())
    }

    pub(super) fn fill_feeder(&mut self, ev: &mut Vec<Ev>) -> Result<(), No> {
        let n = self.inv.count(Item::Hay);
        if n == 0 {
            return no("Du hast kein Heu. Marta verkauft welches.");
        }
        self.inv.take(Item::Hay, n);
        self.ranch.hay += n;
        ev.push(Ev::Note(format!("{n} Heu in die Raufe. Vorrat: {}", self.ranch.hay)));
        Ok(())
    }

    /// The animals' night: they eat (hay, or grass outside in fair weather), grow fond or sad, give their goods,
    /// and sometimes have young.
    pub(super) fn animals_night(&mut self, ev: &mut Vec<Ev>) {
        let day = self.day;
        let grazing = !matches!(self.season(), super::crops::Season::Winter) && !self.weather.wets();
        let lenient = self.has_talent(Talent::Tierfreund);
        let gold_bonus = if self.has_talent(Talent::Kaeser) { 0.15 } else { 0.0 };
        let mut r = self.rng(0xA11);
        for a in self.ranch.animals.iter_mut() {
            // eating
            a.fed = if grazing {
                true
            } else if self.ranch.hay > 0 {
                self.ranch.hay -= 1;
                true
            } else {
                false
            };
            if !a.fed {
                a.love = (a.love - 40).max(0);
            } else if !a.petted && !lenient {
                a.love = (a.love - 10).max(0);
            }
            a.petted = false;
            if a.fed && a.grown(day) && day >= a.last_good + a.kind.def().every && a.ready.is_none() {
                let l = a.love as f32 / 1000.0;
                let q = if r.chance(0.05 + l * 0.3 + gold_bonus) {
                    2
                } else if r.chance(0.2 + l * 0.4) {
                    1
                } else {
                    0
                };
                a.ready = Some(q);
                a.last_good = day;
            }
        }
        // young ones
        let twice = self.has_talent(Talent::Zuechter);
        for k in Kind::ALL {
            let h = k.def().house;
            let parents = self.ranch.animals.iter().filter(|a| a.kind == k && a.grown(day) && a.love >= 500).count();
            if parents >= 2 && self.ranch.has(h) && self.ranch.count_in(h) < self.ranch.room(h) && r.chance(if twice { 0.16 } else { 0.08 }) {
                let id = self.new_animal(k, day);
                let name = self.ranch.animals.last().map(|a| a.name.clone()).unwrap_or_default();
                ev.push(Ev::Born(id));
                ev.push(Ev::Note(format!("In der Nacht gab es Nachwuchs bei deinen Tieren ({}): {name}!", k.def().name)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Cmd, Weather};

    fn rich() -> Game {
        let mut g = Game::new(4, "T", "H", 0);
        // (Marta's farm is open: a weekday at ten)
        g.day = 1;
        g.clock = 10 * 60;
        g.money = 50_000;
        g.inv.add(Stack::new(Item::Wood, 300));
        g.inv.add(Stack::new(Item::Stone, 200));
        g
    }

    #[test]
    fn marta_sells_only_while_open() {
        let mut g = rich();
        g.clock = 6 * 60;
        assert!(g.apply(Cmd::Build(House::Coop)).is_err(), "not before eight");
        g.clock = 10 * 60;
        g.apply(Cmd::Build(House::Coop)).unwrap();
        g.clock = 17 * 60;
        assert!(g.apply(Cmd::BuyAnimal(Kind::Hen)).is_err(), "not after four");
        assert!(g.apply(Cmd::Enlarge(House::Coop)).is_err());
    }

    #[test]
    fn a_coop_then_hens_then_eggs() {
        let mut g = rich();
        assert!(g.apply(Cmd::BuyAnimal(Kind::Hen)).is_err(), "no coop yet");
        g.apply(Cmd::Build(House::Coop)).unwrap();
        g.apply(Cmd::BuyAnimal(Kind::Hen)).unwrap();
        let id = g.ranch.animals[0].id;
        g.apply(Cmd::Pet(id)).unwrap();
        assert!(g.apply(Cmd::Pet(id)).is_err());
        g.weather_tomorrow = Weather::Sun;
        g.apply(Cmd::Sleep).unwrap();
        assert!(g.ranch.animals[0].ready.is_some(), "a grown hen lays");
        g.apply(Cmd::Collect(id)).unwrap();
        assert!(g.inv.count(Item::Egg) + g.inv.count(Item::BigEgg) == 1);
    }

    #[test]
    fn hungry_animals_in_winter_need_hay() {
        let mut g = rich();
        g.apply(Cmd::Build(House::Barn)).unwrap();
        g.apply(Cmd::BuyAnimal(Kind::Cow)).unwrap();
        g.day = 3 * 28 + 2;
        let love = g.ranch.animals[0].love;
        g.apply(Cmd::Sleep).unwrap();
        assert!(!g.ranch.animals[0].fed);
        assert!(g.ranch.animals[0].love < love);
        g.inv.add(Stack::new(Item::Hay, 5));
        g.apply(Cmd::FillFeeder).unwrap();
        g.apply(Cmd::Sleep).unwrap();
        assert!(g.ranch.animals[0].fed);
        assert_eq!(g.ranch.hay, 4);
    }

    #[test]
    fn happy_pairs_have_young() {
        let mut g = rich();
        g.apply(Cmd::Build(House::Coop)).unwrap();
        g.apply(Cmd::BuyAnimal(Kind::Hen)).unwrap();
        g.apply(Cmd::BuyAnimal(Kind::Hen)).unwrap();
        let mut born = false;
        for _ in 0..80 {
            for a in g.ranch.animals.iter_mut() {
                a.love = 900;
            }
            g.weather_tomorrow = Weather::Sun;
            let ev = g.apply(Cmd::Sleep).unwrap();
            if ev.iter().any(|e| matches!(e, Ev::Born(_))) {
                born = true;
                break;
            }
        }
        assert!(born);
        assert!(g.ranch.animals.len() <= House::Coop.room());
    }
}
