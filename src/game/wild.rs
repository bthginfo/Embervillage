//! The wild island: places where something can be found (by season and landscape), fallen logs to cut and rocks to
//! break. The world decides where the places are; the game remembers what was taken and when it comes back.

use super::crops::Season;
use super::items::{Item, Stack};
use super::skills::Skill;
use super::{no, tuning, Ev, Game, No};
use crate::util::Rng;
use serde::{Deserialize, Serialize};

/// The kind of land a wild place lies in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Habitat {
    Meadow,
    Forest,
    Autumn,
    Coast,
    Lake,
    Mountain,
    Moor,
    Blossom,
    Frost,
}

/// What stands at a wild place.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Node {
    /// something to pick up by hand
    Forage,
    /// a fallen log (the axe)
    Log,
    /// a rock (the pickaxe)
    Rock,
    /// a rock with ore in it (the pickaxe)
    Ore,
}

impl Node {
    /// Days until it is back after being taken.
    pub fn regrow(self) -> u32 {
        match self {
            Node::Forage => 3,
            Node::Log => 6,
            Node::Rock => 4,
            Node::Ore => 7,
        }
    }
    pub fn hp(self) -> u32 {
        match self {
            Node::Forage => 1,
            Node::Log => tuning::WILD_LOG_HP,
            Node::Rock => tuning::WILD_ROCK_HP,
            Node::Ore => tuning::WILD_ORE_HP,
        }
    }
    pub fn tool(self) -> Option<Item> {
        match self {
            Node::Forage => None,
            Node::Log => Some(Item::Axe),
            Node::Rock | Node::Ore => Some(Item::Pickaxe),
        }
    }
}

/// What grows at a place in this landscape and season (None: nothing this season).
pub fn forage_item(h: Habitat, s: Season, spot: u32, day: u32) -> Option<Item> {
    use Item::*;
    let pool: &[Item] = match (h, s) {
        (_, Season::Winter) => match h {
            Habitat::Coast => &[Seashell, Coral, Seashell],
            Habitat::Frost | Habitat::Mountain => &[CrystalFruit, WinterRoot],
            Habitat::Lake | Habitat::Moor => &[],
            _ => &[WinterRoot, WinterRoot, CrystalFruit],
        },
        (Habitat::Coast, _) => &[Seashell, Seashell, Coral],
        (Habitat::Meadow | Habitat::Blossom, Season::Spring) => &[Dandelion, WildGarlic, Dandelion, Chamomile],
        (Habitat::Meadow | Habitat::Blossom, Season::Summer) => &[Chamomile, Raspberry, Dandelion],
        (Habitat::Meadow | Habitat::Blossom, Season::Autumn) => &[Blackberry, Hazelnut, Blackberry],
        (Habitat::Forest | Habitat::Moor, Season::Spring) => &[WildGarlic, Morel, WildGarlic, Dandelion],
        (Habitat::Forest | Habitat::Moor, Season::Summer) => &[Raspberry, Porcini, Raspberry],
        (Habitat::Forest | Habitat::Moor, Season::Autumn) => &[Porcini, Hazelnut, Blackberry, Morel],
        (Habitat::Autumn, _) => &[Hazelnut, Porcini, Blackberry],
        (Habitat::Lake, Season::Spring) => &[WildGarlic, Dandelion],
        (Habitat::Lake, _) => &[Raspberry, Chamomile, Blackberry],
        (Habitat::Mountain | Habitat::Frost, _) => &[Chamomile, Porcini, WildGarlic],
    };
    if pool.is_empty() {
        return None;
    }
    // (the same place gives the same thing until it is taken: chosen by the place and the season)
    let mut r = Rng::new((spot as u64).wrapping_mul(0x9E37_79B9) ^ (s as u64 * 31) ^ ((day / 28) as u64 * 7));
    Some(*r.pick(pool))
}

/// What the wild remembers.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Wild {
    /// the day each place was emptied
    pub taken: std::collections::BTreeMap<u32, u32>,
    /// blows a log or rock has taken today
    pub hits: std::collections::BTreeMap<u32, u32>,
}

impl Wild {
    /// Is the place there to be taken today?
    pub fn there(&self, spot: u32, node: Node, day: u32) -> bool {
        self.taken.get(&spot).is_none_or(|d| day >= d + node.regrow())
    }
    pub fn morning(&mut self) {
        self.hits.clear();
    }
}

impl Game {
    pub fn wild_there(&self, spot: u32, h: Habitat, node: Node) -> bool {
        self.wild.there(spot, node, self.day) && (node != Node::Forage || forage_item(h, self.season(), spot, self.day).is_some())
    }

    pub(super) fn gather(&mut self, spot: u32, h: Habitat, node: Node, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.wild_there(spot, h, node) {
            return no("Hier ist nichts mehr.");
        }
        let hand = self.in_hand().map(|s| s.item);
        if let Some(tool) = node.tool() {
            if hand != Some(tool) {
                return no(format!("Dafür brauchst du {}.", if tool == Item::Axe { "die Axt" } else { "die Spitzhacke" }));
            }
            let skill = if tool == Item::Axe { Skill::Foraging } else { Skill::Mining };
            self.tire(self.tool_cost(tool, skill))?;
            ev.push(Ev::Swing(tool));
            let power = 1 + self.tools.of(tool) as u32;
            let hits = self.wild.hits.entry(spot).or_insert(0);
            *hits += power;
            if *hits < node.hp() {
                ev.push(Ev::WildHit { spot, broken: false });
                return Ok(());
            }
            self.wild.hits.remove(&spot);
        }
        let mut r = self.rng(spot as u64 * 7_919 + 3);
        let drops: Vec<Stack> = match node {
            Node::Forage => {
                let it = forage_item(h, self.season(), spot, self.day).expect("forage");
                // (a forager finds better ones)
                let lvl = self.skills.level(Skill::Foraging) as f32;
                let ranger = if self.has_talent(super::talents::Talent::Waldlaeufer) { 0.15 } else { 0.0 };
                let q = if r.chance(0.02 + lvl * 0.02 + ranger) {
                    2
                } else if r.chance(0.1 + lvl * 0.04) {
                    1
                } else {
                    0
                };
                let two = self.has_talent(super::talents::Talent::Sammler) && r.chance(0.25);
                vec![Stack { item: it, count: if two { 2 } else { 1 }, q }]
            }
            Node::Log => {
                let more = if self.has_talent(super::talents::Talent::Holzfaeller) { 3 } else { 0 };
                let mut v = vec![Stack::new(Item::Wood, r.int(5, 8) as u32 + more), Stack::new(Item::Sap, r.int(0, 2) as u32)];
                if r.chance(if self.tools.of(Item::Axe) >= 1 { 0.6 } else { 0.25 }) {
                    v.push(Stack::new(Item::Hardwood, 1));
                }
                v
            }
            Node::Rock => {
                let mut v = vec![Stack::new(Item::Stone, r.int(3, 6) as u32)];
                if r.chance(0.12) {
                    v.push(Stack::new(Item::Coal, 1));
                }
                if matches!(h, Habitat::Mountain | Habitat::Frost) && r.chance(0.3) {
                    v.push(Stack::new(Item::CopperOre, r.int(1, 2) as u32));
                }
                if h == Habitat::Coast && r.chance(0.15) {
                    v.push(Stack::new(Item::Clay, 1));
                }
                v
            }
            Node::Ore => {
                let ore = if h == Habitat::Frost && r.chance(0.5) { Item::IronOre } else { Item::CopperOre };
                let mut v = vec![Stack::new(ore, r.int(2, 4) as u32), Stack::new(Item::Stone, r.int(1, 2) as u32)];
                if r.chance(0.2) {
                    v.push(Stack::new(Item::Quartz, 1));
                }
                if r.chance(0.04) {
                    v.push(Stack::new(Item::Amethyst, 1));
                }
                v
            }
        };
        let first = drops[0];
        if self.inv.room_for(first) == 0 {
            return no("Dein Rucksack ist voll.");
        }
        self.wild.taken.insert(spot, self.day);
        ev.push(Ev::WildHit { spot, broken: true });
        for d in drops.into_iter().filter(|d| d.count > 0) {
            self.give(d, ev);
        }
        let (skill, xp) = match node {
            Node::Forage => (Skill::Foraging, 7),
            Node::Log => (Skill::Foraging, 8),
            Node::Rock => (Skill::Mining, 5),
            Node::Ore => (Skill::Mining, 10),
        };
        self.xp(skill, xp, ev);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn foraging_takes_the_place_until_it_grows_back() {
        let mut g = Game::new(1, "T", "H", 0);
        let ev = g.apply(Cmd::Gather { spot: 42, habitat: Habitat::Meadow, node: Node::Forage }).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Ev::Got(_))));
        assert_eq!(g.stats.foraged, 1);
        assert!(g.apply(Cmd::Gather { spot: 42, habitat: Habitat::Meadow, node: Node::Forage }).is_err());
        for _ in 0..3 {
            g.weather_tomorrow = crate::game::Weather::Sun;
            g.apply(Cmd::Sleep).unwrap();
        }
        assert!(g.wild_there(42, Habitat::Meadow, Node::Forage));
    }

    #[test]
    fn a_log_takes_blows_with_the_axe() {
        let mut g = Game::new(1, "T", "H", 0);
        g.selected = 0; // the hoe
        assert!(g.apply(Cmd::Gather { spot: 7, habitat: Habitat::Forest, node: Node::Log }).is_err());
        g.selected = 2; // the axe
        let mut broke = false;
        for _ in 0..10 {
            let ev = g.apply(Cmd::Gather { spot: 7, habitat: Habitat::Forest, node: Node::Log }).unwrap();
            if ev.iter().any(|e| matches!(e, Ev::WildHit { broken: true, .. })) {
                broke = true;
                break;
            }
        }
        assert!(broke);
        assert!(g.inv.count(Item::Wood) >= 5);
    }

    #[test]
    fn rocks_give_stone_and_count_for_the_story() {
        let mut g = Game::new(1, "T", "H", 0);
        g.selected = 3; // the pickaxe
        for _ in 0..tuning::WILD_ROCK_HP {
            g.apply(Cmd::Gather { spot: 9, habitat: Habitat::Mountain, node: Node::Rock }).unwrap();
        }
        assert!(g.inv.count(Item::Stone) >= 3);
        assert_eq!(g.stats.stone, g.inv.count(Item::Stone));
    }

    #[test]
    fn every_habitat_has_something_most_of_the_year() {
        for h in [Habitat::Meadow, Habitat::Forest, Habitat::Autumn, Habitat::Coast, Habitat::Lake, Habitat::Mountain, Habitat::Moor, Habitat::Blossom, Habitat::Frost] {
            let n = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter].iter().filter(|s| forage_item(h, **s, 1, 0).is_some()).count();
            assert!(n >= 3, "{h:?}");
        }
    }
}
