//! The mine under the Kupferberge: floor after floor, made anew on every visit from the game's seed, the day and
//! the floor (so it is different each time). Rock and ore to break, creatures to fight, a ladder further down.
//! Every fifth floor has a lift that remembers how deep one has been.

use super::items::{Item, Stack};
use super::skills::Skill;
use super::talents::Talent;
use super::{no, Ev, Game, No};
use crate::util::Rng;
use serde::{Deserialize, Serialize};

/// Cells across one floor.
pub const SIZE: usize = 44;
/// A cell's side (m).
pub const CELL: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Foe {
    /// a slow, soft slug
    Slug,
    Bat,
    Beetle,
    Spider,
    Skeleton,
}

pub struct FoeDef {
    pub name: &'static str,
    pub hp: f32,
    /// damage to the player per bite
    pub dmg: f32,
    /// m/s
    pub speed: f32,
    pub xp: u32,
    pub drop: Item,
}

impl Foe {
    pub fn def(self) -> &'static FoeDef {
        match self {
            Foe::Slug => &FoeDef { name: "Schleimschnecke", hp: 20.0, dmg: 5.0, speed: 1.4, xp: 5, drop: Item::Slime },
            Foe::Bat => &FoeDef { name: "Höhlenfledermaus", hp: 16.0, dmg: 6.0, speed: 3.4, xp: 7, drop: Item::BatWing },
            Foe::Beetle => &FoeDef { name: "Panzerkäfer", hp: 40.0, dmg: 8.0, speed: 1.8, xp: 10, drop: Item::Slime },
            Foe::Spider => &FoeDef { name: "Grottenspinne", hp: 34.0, dmg: 10.0, speed: 2.8, xp: 12, drop: Item::SpiderSilk },
            Foe::Skeleton => &FoeDef { name: "Klappergerippe", hp: 60.0, dmg: 13.0, speed: 2.2, xp: 18, drop: Item::Bone },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rock {
    Stone,
    Copper,
    Iron,
    Gold,
    Ember,
    Gem,
}

impl Rock {
    pub fn hp(self) -> u32 {
        match self {
            Rock::Stone => 2,
            Rock::Copper => 3,
            Rock::Iron => 4,
            Rock::Gold => 6,
            Rock::Ember => 8,
            Rock::Gem => 5,
        }
    }
}

/// One floor, as it lies.
#[derive(Clone, PartialEq, Debug)]
pub struct Floor {
    pub level: u32,
    /// true: rock wall
    pub wall: Vec<bool>,
    /// where one comes down
    pub entry: (usize, usize),
    /// the ladder further down
    pub ladder: (usize, usize),
    pub rocks: Vec<((usize, usize), Rock)>,
    pub foes: Vec<((usize, usize), Foe)>,
    /// a floor with the lift (every fifth): no creatures
    pub rest: bool,
}

fn idx(x: usize, y: usize) -> usize {
    y * SIZE + x
}

impl Floor {
    pub fn is_wall(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= SIZE as i32 || y >= SIZE as i32 {
            return true;
        }
        self.wall[idx(x as usize, y as usize)]
    }

    /// Make the floor: a cave grown from noise, only its largest connected part kept; the way in on one side, the
    /// ladder as far from it as can be.
    pub fn generate(level: u32, seed: u64) -> Floor {
        let mut r = Rng::new(seed ^ (level as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut wall = vec![true; SIZE * SIZE];
        for y in 1..SIZE - 1 {
            for x in 1..SIZE - 1 {
                wall[idx(x, y)] = r.chance(0.44);
            }
        }
        for _ in 0..5 {
            let mut next = wall.clone();
            for y in 1..SIZE - 1 {
                for x in 1..SIZE - 1 {
                    let mut n = 0;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            if (dx, dy) != (0, 0) && wall[idx((x as i32 + dx) as usize, (y as i32 + dy) as usize)] {
                                n += 1;
                            }
                        }
                    }
                    next[idx(x, y)] = n >= 5 || (n == 0 && r.chance(0.02));
                }
            }
            wall = next;
        }
        // the largest open region
        let mut region = vec![usize::MAX; SIZE * SIZE];
        let mut best = (0, 0usize);
        let mut id = 0;
        for start in 0..SIZE * SIZE {
            if wall[start] || region[start] != usize::MAX {
                continue;
            }
            let mut stack = vec![start];
            region[start] = id;
            let mut n = 0;
            while let Some(c) = stack.pop() {
                n += 1;
                let (x, y) = (c % SIZE, c / SIZE);
                for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    let k = idx(nx, ny);
                    if !wall[k] && region[k] == usize::MAX {
                        region[k] = id;
                        stack.push(k);
                    }
                }
            }
            if n > best.1 {
                best = (id, n);
            }
            id += 1;
        }
        for (k, w) in wall.iter_mut().enumerate() {
            if region[k] != best.0 {
                *w = true;
            }
        }
        let open: Vec<usize> = (0..SIZE * SIZE).filter(|k| !wall[*k]).collect();
        // the way in: the open cell nearest the south-west
        let entry = *open.iter().min_by_key(|k| (**k % SIZE) + (SIZE - **k / SIZE)).expect("open");
        // the ladder: the farthest open cell (by walking)
        let mut dist = vec![u32::MAX; SIZE * SIZE];
        let mut q = std::collections::VecDeque::from([entry]);
        dist[entry] = 0;
        while let Some(c) = q.pop_front() {
            let (x, y) = (c % SIZE, c / SIZE);
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let k = idx(nx, ny);
                if !wall[k] && dist[k] == u32::MAX {
                    dist[k] = dist[c] + 1;
                    q.push_back(k);
                }
            }
        }
        let far = *open.iter().max_by_key(|k| dist[**k]).expect("open");
        let rest = level % 5 == 0;
        let at = |k: usize| (k % SIZE, k / SIZE);
        // rocks and creatures on open cells away from the way in and the ladder
        let mut rocks = Vec::new();
        let mut foes = Vec::new();
        let mut used = std::collections::BTreeSet::from([entry, far]);
        let n_rocks = 22 + (level as usize).min(30);
        let n_foes = if rest { 0 } else { 3 + (level as usize / 3).min(9) };
        for _ in 0..n_rocks * 4 {
            if rocks.len() >= n_rocks {
                break;
            }
            let k = *r.pick(&open);
            if used.contains(&k) || dist[k] < 4 {
                continue;
            }
            used.insert(k);
            rocks.push((at(k), rock_for(level, &mut r)));
        }
        for _ in 0..n_foes * 6 {
            if foes.len() >= n_foes {
                break;
            }
            let k = *r.pick(&open);
            if used.contains(&k) || dist[k] < 8 {
                continue;
            }
            used.insert(k);
            foes.push((at(k), foe_for(level, &mut r)));
        }
        Floor { level, wall, entry: at(entry), ladder: at(far), rocks, foes, rest }
    }
}

fn rock_for(level: u32, r: &mut Rng) -> Rock {
    let x = r.f();
    if x < 0.03 + level as f32 * 0.002 {
        return Rock::Gem;
    }
    let ore = 0.25 + (level as f32 * 0.005).min(0.15);
    if x > ore + 0.03 {
        return Rock::Stone;
    }
    match level {
        0..=9 => Rock::Copper,
        10..=19 => {
            if r.chance(0.6) {
                Rock::Iron
            } else {
                Rock::Copper
            }
        }
        20..=34 => {
            if r.chance(0.5) {
                Rock::Gold
            } else {
                Rock::Iron
            }
        }
        _ => {
            if r.chance(0.4) {
                Rock::Ember
            } else {
                Rock::Gold
            }
        }
    }
}

fn foe_for(level: u32, r: &mut Rng) -> Foe {
    let pool: &[Foe] = match level {
        0..=4 => &[Foe::Slug, Foe::Slug, Foe::Bat],
        5..=12 => &[Foe::Slug, Foe::Bat, Foe::Beetle],
        13..=24 => &[Foe::Bat, Foe::Beetle, Foe::Spider],
        _ => &[Foe::Beetle, Foe::Spider, Foe::Skeleton],
    };
    *r.pick(pool)
}

/// What the player has of the mine (saved).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Mine {
    /// the deepest floor reached
    pub deepest: u32,
    /// the floor the player is on (0: up on the island)
    pub floor: u32,
    /// visits so far (each one makes the floors anew)
    pub visits: u32,
    /// rocks broken on this floor (their index), and the blows on each
    pub broken: Vec<u32>,
    pub hits: std::collections::BTreeMap<u32, u32>,
    /// the old miners' cache at the bottom has been found
    #[serde(default)]
    pub treasure: bool,
}

/// The deepest the old miners dug: their cache waits there.
pub const BOTTOM: u32 = 50;

impl Mine {
    /// The floors the lift can take one to (1 and every fifth reached).
    pub fn lift_floors(&self) -> Vec<u32> {
        let mut v = vec![1];
        v.extend((1..=self.deepest / 5).map(|k| k * 5));
        v
    }
}

impl Game {
    /// The seed of the floor the player is on: the same while they are on it, new on the next visit.
    pub fn floor_seed(&self) -> u64 {
        self.seed ^ (self.mine.visits as u64).wrapping_mul(0xC0FF_EE11) ^ (self.day as u64) << 20
    }

    pub fn floor(&self) -> Option<Floor> {
        (self.mine.floor > 0).then(|| Floor::generate(self.mine.floor, self.floor_seed()))
    }

    fn go_floor(&mut self, f: u32, ev: &mut Vec<Ev>) {
        self.mine.floor = f;
        self.mine.broken.clear();
        self.mine.hits.clear();
        if f > self.mine.deepest {
            self.mine.deepest = f;
        }
        ev.push(Ev::Floor(f));
        // (at the bottom: the old miners' cache, once)
        if f >= BOTTOM && !self.mine.treasure {
            self.mine.treasure = true;
            for st in [Stack::new(Item::EmberBar, 3), Stack::new(Item::Diamond, 2), Stack::new(Item::Coins, 1)] {
                self.give(st, ev);
            }
            self.money += 10_000;
            self.stats.earned += 10_000;
            ev.push(Ev::Money(10_000));
            ev.push(Ev::Note("Auf Ebene 50: die Kiste der alten Bergleute! Glutbarren, Diamanten und 10.000 Taler.".into()));
        }
    }

    pub(super) fn enter_mine(&mut self, f: u32, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.mine.lift_floors().contains(&f) {
            return no("So tief fährt der Aufzug noch nicht.");
        }
        self.mine.visits += 1;
        if !self.inv.has(Item::Sword, 1) {
            // (the first time down: an old sword leans by the lift)
            self.give(Stack::new(Item::Sword, 1), ev);
            ev.push(Ev::Note("Am Aufzug lehnt ein altes Schwert. Es gehört jetzt dir.".into()));
        }
        self.go_floor(f, ev);
        Ok(())
    }

    pub(super) fn descend(&mut self, ev: &mut Vec<Ev>) -> Result<(), No> {
        if self.mine.floor == 0 {
            return no("Du bist nicht in der Mine.");
        }
        if !self.has_talent(Talent::Tiefgaenger) {
            self.tire(1.0)?;
        }
        let f = self.mine.floor + 1;
        self.go_floor(f, ev);
        Ok(())
    }

    pub(super) fn leave_mine(&mut self, ev: &mut Vec<Ev>) {
        self.mine.floor = 0;
        self.mine.broken.clear();
        self.mine.hits.clear();
        ev.push(Ev::Floor(0));
    }

    /// Strike rock number `i` of this floor with the pickaxe.
    pub(super) fn mine_rock(&mut self, i: u32, ev: &mut Vec<Ev>) -> Result<(), No> {
        let Some(floor) = self.floor() else { return no("Du bist nicht in der Mine.") };
        let Some((_, rock)) = floor.rocks.get(i as usize).copied() else { return no("Hier ist kein Stein.") };
        if self.mine.broken.contains(&i) {
            return no("Hier ist kein Stein mehr.");
        }
        if self.in_hand().map(|s| s.item) != Some(Item::Pickaxe) {
            return no("Dafür brauchst du die Spitzhacke.");
        }
        let need = match rock {
            Rock::Gold => 1,
            Rock::Ember => 2,
            _ => 0,
        };
        if self.tools.pick < need {
            return no("Zu hart. Dafür brauchst du eine bessere Spitzhacke.");
        }
        self.tire(self.tool_cost(Item::Pickaxe, Skill::Mining))?;
        ev.push(Ev::Swing(Item::Pickaxe));
        let h = self.mine.hits.entry(i).or_insert(0);
        *h += 1 + self.tools.pick as u32;
        if *h < rock.hp() {
            ev.push(Ev::RockHit { i, broken: false });
            return Ok(());
        }
        self.mine.hits.remove(&i);
        self.mine.broken.push(i);
        ev.push(Ev::RockHit { i, broken: true });
        let mut r = self.rng(i as u64 * 31 + self.mine.floor as u64);
        let extra = u32::from(self.has_talent(Talent::Bergmann));
        let mut drops = vec![Stack::new(Item::Stone, r.int(1, 2) as u32)];
        match rock {
            Rock::Stone => {
                if r.chance(0.1) {
                    drops.push(Stack::new(Item::Coal, 1));
                }
            }
            Rock::Copper => drops.push(Stack::new(Item::CopperOre, r.int(1, 3) as u32 + extra)),
            Rock::Iron => drops.push(Stack::new(Item::IronOre, r.int(1, 3) as u32 + extra)),
            Rock::Gold => drops.push(Stack::new(Item::GoldOre, r.int(1, 2) as u32 + extra)),
            Rock::Ember => drops.push(Stack::new(Item::EmberOre, r.int(1, 2) as u32 + extra)),
            Rock::Gem => {
                let lvl = self.mine.floor;
                let pool: &[Item] = if lvl < 10 {
                    &[Item::Quartz, Item::Quartz, Item::Amethyst]
                } else if lvl < 25 {
                    &[Item::Quartz, Item::Amethyst, Item::Emerald]
                } else {
                    &[Item::Amethyst, Item::Emerald, Item::Ruby, Item::Diamond]
                };
                drops.push(Stack::new(*r.pick(pool), 1));
            }
        }
        for d in drops {
            if d.item == Item::Stone {
                self.stats.stone += d.count;
            }
            self.give(d, ev);
        }
        let xp = match rock {
            Rock::Stone => 3,
            Rock::Copper => 6,
            Rock::Iron => 10,
            Rock::Gold => 15,
            Rock::Ember => 22,
            Rock::Gem => 14,
        };
        self.xp(Skill::Mining, xp, ev);
        Ok(())
    }

    /// How hard the player's sword hits.
    pub fn sword_damage(&self) -> f32 {
        let base = 10.0 + self.tools.sword as f32 * 8.0 + self.skills.level(Skill::Combat) as f32 * 1.5;
        if self.has_talent(Talent::Draufgaenger) { base * 1.25 } else { base }
    }

    /// A creature was beaten.
    pub(super) fn slay(&mut self, foe: Foe, ev: &mut Vec<Ev>) {
        let d = foe.def();
        let mut r = self.rng(foe as u64 * 7 + self.stats.slain as u64);
        if r.chance(0.6) {
            self.give(Stack::new(d.drop, 1), ev);
        }
        if r.chance(0.08) {
            self.give(Stack::new(Item::Coal, 1), ev);
        }
        // (deep down the creatures carry a glowing core)
        if self.mine.floor >= 30 && r.chance(0.15) {
            self.give(Stack::new(Item::EmberCore, 1), ev);
        }
        self.stats.slain += 1;
        self.xp(Skill::Combat, d.xp, ev);
    }

    /// The player was hurt; at nothing left they are carried home.
    pub(super) fn hurt(&mut self, dmg: f32, ev: &mut Vec<Ev>) {
        let armour = if self.has_talent(Talent::Zaeh) { 0.75 } else { 1.0 };
        self.health = (self.health - dmg * armour).max(0.0);
        ev.push(Ev::Hurt(dmg));
        if self.health <= 0.0 {
            let lost = (self.money / 20).min(500);
            self.money -= lost;
            if lost > 0 {
                ev.push(Ev::Money(-(lost as i64)));
            }
            self.leave_mine(ev);
            self.health = self.max_health * 0.5;
            self.energy = (self.energy * 0.5).max(10.0);
            ev.push(Ev::KnockedOut);
            ev.push(Ev::Note("Alles wurde schwarz … Kuno hat dich gefunden und nach Hause gebracht.".into()));
            // (it takes some hours)
            // (but never past one at night: there is time left to get to bed)
            if self.clock + 180 >= super::DAY_END - 60 {
                // (that late, Kuno brings you straight to bed: the next day starts, without a second penalty for staying up)
                ev.push(Ev::Slept);
                self.end_day(ev, true);
            } else {
                self.clock += 180;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn floors_are_open_and_the_ladder_can_be_reached() {
        for level in [1, 2, 5, 13, 40] {
            for seed in 0..6u64 {
                let f = Floor::generate(level, seed);
                assert!(!f.is_wall(f.entry.0 as i32, f.entry.1 as i32));
                assert!(!f.is_wall(f.ladder.0 as i32, f.ladder.1 as i32));
                let open = f.wall.iter().filter(|w| !**w).count();
                assert!(open > SIZE * SIZE / 5, "level {level} seed {seed}: {open} open");
                let span = (f.entry.0 as i32 - f.ladder.0 as i32).abs() + (f.entry.1 as i32 - f.ladder.1 as i32).abs();
                assert!(span > 12, "the ladder is not right at the entry");
                assert_eq!(f.rest, level % 5 == 0);
                if f.rest {
                    assert!(f.foes.is_empty());
                }
                for p in f.rocks.iter().map(|(p, _)| p).chain(f.foes.iter().map(|(p, _)| p)) {
                    assert!(!f.is_wall(p.0 as i32, p.1 as i32));
                }
            }
        }
    }

    #[test]
    fn every_visit_is_different() {
        let mut g = Game::new(9, "T", "H", 0);
        g.apply(Cmd::EnterMine(1)).unwrap();
        let a = g.floor().unwrap();
        g.apply(Cmd::LeaveMine).unwrap();
        g.apply(Cmd::EnterMine(1)).unwrap();
        let b = g.floor().unwrap();
        assert_ne!(a.wall, b.wall);
        assert_eq!(g.floor().unwrap(), b, "the same while one stays");
    }

    #[test]
    fn the_lift_remembers_every_fifth_floor() {
        let mut g = Game::new(9, "T", "H", 0);
        assert!(g.apply(Cmd::EnterMine(5)).is_err());
        g.apply(Cmd::EnterMine(1)).unwrap();
        for _ in 0..5 {
            g.apply(Cmd::Descend).unwrap();
        }
        assert_eq!(g.mine.deepest, 6);
        g.apply(Cmd::LeaveMine).unwrap();
        g.apply(Cmd::EnterMine(5)).unwrap();
        assert_eq!(g.mine.floor, 5);
    }

    #[test]
    fn rocks_break_into_ore() {
        let mut g = Game::new(9, "T", "H", 0);
        g.apply(Cmd::EnterMine(1)).unwrap();
        g.selected = 3;
        let f = g.floor().unwrap();
        let i = f.rocks.iter().position(|(_, r)| *r == Rock::Copper).expect("copper on floor 1") as u32;
        let mut n = 0;
        while !g.mine.broken.contains(&i) {
            g.apply(Cmd::MineRock(i)).unwrap();
            n += 1;
            assert!(n < 10);
        }
        assert!(g.inv.count(Item::CopperOre) >= 1);
        assert!(g.apply(Cmd::MineRock(i)).is_err());
    }

    #[test]
    fn falling_in_the_mine_brings_one_home() {
        let mut g = Game::new(9, "T", "H", 0);
        g.apply(Cmd::EnterMine(1)).unwrap();
        let ev = g.apply(Cmd::Hurt(500.0)).unwrap();
        assert!(ev.contains(&Ev::KnockedOut));
        assert_eq!(g.mine.floor, 0);
        assert!(g.health > 0.0);
        let ev = g.apply(Cmd::Slay(Foe::Slug)).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Ev::Xp(Skill::Combat, _))));
    }

    #[test]
    fn falling_late_at_night_ends_the_day_once() {
        let mut g = Game::new(9, "T", "H", 0);
        g.money = 1000;
        g.apply(Cmd::EnterMine(1)).unwrap();
        g.clock = crate::game::DAY_END - 90;
        let day = g.day;
        let ev = g.apply(Cmd::Hurt(500.0)).unwrap();
        assert!(ev.contains(&Ev::KnockedOut) && ev.contains(&Ev::Slept));
        assert_eq!(g.day, day + 1, "straight to bed");
        assert!(!ev.contains(&Ev::Fainted), "no second penalty");
        assert_eq!(g.money, 950);
    }
}

#[cfg(test)]
mod bottom_tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn the_bottom_holds_a_cache_once() {
        let mut g = Game::new(2, "T", "H", 0);
        g.clock = 10 * 60;
        g.mine.deepest = BOTTOM - 1;
        g.apply(Cmd::EnterMine(1)).unwrap();
        g.mine.floor = BOTTOM - 1;
        let money = g.money;
        g.apply(Cmd::Descend).unwrap();
        assert_eq!(g.mine.floor, BOTTOM);
        assert!(g.mine.treasure);
        assert!(g.money >= money + 10_000);
        assert!(g.inv.has(Item::EmberBar, 3));
        // only once
        g.mine.floor = BOTTOM - 1;
        let money = g.money;
        g.apply(Cmd::Descend).unwrap();
        assert_eq!(g.money, money);
    }
}
