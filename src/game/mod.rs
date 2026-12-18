//! The game itself, without pictures: the calendar, the backpack, the fields, money and energy, and every thing the
//! player can do as a checked command ([`Cmd`]) that either changes the state and says what happened ([`Ev`]), or
//! is refused with a reason. The visible world only reads this state and sends commands; tests drive it directly.

pub mod animals;
pub mod book;
pub mod cave;
pub mod craft;
pub mod crops;
pub mod farm;
pub mod festival;
pub mod friends;
pub mod home;
pub mod items;
pub mod machines;
pub mod quests;
pub mod scenes;
#[cfg(test)]
mod texts;
#[cfg(test)]
mod year;
pub mod shop;
pub mod skills;
pub mod story;
pub mod talents;
pub mod tuning;
pub mod village;
pub mod wild;

use crate::util::Rng;
use bevy::prelude::Resource;
use crops::{CropId, Season};
use farm::{Farm, Obj, Soil, Tile};
use items::{Cat, Item, Stack};
use serde::{Deserialize, Serialize};
use skills::{Skill, Skills};
use std::collections::BTreeMap;
use village::{Bond, Npc};

pub const DAYS_PER_SEASON: u32 = 28;
/// The clock in minutes since midnight: the day begins at six and ends (one faints) at two at night.
pub const DAY_START: u32 = 6 * 60;
pub const DAY_END: u32 = 26 * 60;
pub const BACKPACK: usize = 30;
pub const HOTBAR: usize = 10;
pub const SAVE_VERSION: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Weather {
    #[default]
    Sun,
    Rain,
    Snow,
}

impl Weather {
    pub fn name(self) -> &'static str {
        match self {
            Weather::Sun => "Sonnig",
            Weather::Rain => "Regen",
            Weather::Snow => "Schnee",
        }
    }
    pub fn wets(self) -> bool {
        matches!(self, Weather::Rain)
    }
}

/// The tools' levels: 0 plain, 1 copper, 2 iron, 3 gold, 4 ember.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub struct ToolLevels {
    pub hoe: u8,
    pub can: u8,
    pub axe: u8,
    pub pick: u8,
    pub scythe: u8,
    pub sword: u8,
    pub rod: u8,
}

impl ToolLevels {
    pub fn of(&self, t: Item) -> u8 {
        match t {
            Item::Hoe => self.hoe,
            Item::WateringCan => self.can,
            Item::Axe => self.axe,
            Item::Pickaxe => self.pick,
            Item::Scythe => self.scythe,
            Item::Sword => self.sword,
            Item::FishingRod => self.rod,
            _ => 0,
        }
    }
    pub fn of_mut(&mut self, t: Item) -> Option<&mut u8> {
        Some(match t {
            Item::Hoe => &mut self.hoe,
            Item::WateringCan => &mut self.can,
            Item::Axe => &mut self.axe,
            Item::Pickaxe => &mut self.pick,
            Item::Scythe => &mut self.scythe,
            Item::Sword => &mut self.sword,
            Item::FishingRod => &mut self.rod,
            _ => return None,
        })
    }
}

pub fn tool_level_name(l: u8) -> &'static str {
    ["", "Kupfer-", "Eisen-", "Gold-", "Glut-"][l.min(4) as usize]
}

/// A tool's name with its level, as one word ("Kupferhacke", "Eisenschwert").
pub fn tool_full_name(t: items::Item, l: u8) -> String {
    let pre = tool_level_name(l).trim_end_matches('-');
    if pre.is_empty() {
        t.name().to_string()
    } else {
        format!("{pre}{}", t.name().to_lowercase())
    }
}

/// The backpack: the first ten places are the hotbar.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub slots: Vec<Option<Stack>>,
}

impl Default for Inventory {
    fn default() -> Self {
        Inventory { slots: vec![None; BACKPACK] }
    }
}

impl Inventory {
    pub fn count(&self, item: Item) -> u32 {
        self.slots.iter().flatten().filter(|s| s.item == item).map(|s| s.count).sum()
    }
    pub fn has(&self, item: Item, n: u32) -> bool {
        self.count(item) >= n
    }
    /// How many of these would fit.
    pub fn room_for(&self, st: Stack) -> u32 {
        let max = st.item.stack();
        let mut room = 0;
        for s in &self.slots {
            match s {
                None => room += max,
                Some(s) if s.item == st.item && s.q == st.q => room += max.saturating_sub(s.count),
                _ => {}
            }
        }
        room
    }
    /// Put as many as fit in; return what is left over.
    pub fn add(&mut self, mut st: Stack) -> u32 {
        let max = st.item.stack();
        for s in self.slots.iter_mut().flatten() {
            if st.count == 0 {
                break;
            }
            if s.item == st.item && s.q == st.q && s.count < max {
                let n = (max - s.count).min(st.count);
                s.count += n;
                st.count -= n;
            }
        }
        for s in self.slots.iter_mut() {
            if st.count == 0 {
                break;
            }
            if s.is_none() {
                let n = max.min(st.count);
                *s = Some(Stack { item: st.item, count: n, q: st.q });
                st.count -= n;
            }
        }
        st.count
    }
    /// Take this many (of any quality), lowest quality first; false (and nothing taken) if there are not enough.
    pub fn take(&mut self, item: Item, mut n: u32) -> bool {
        if !self.has(item, n) {
            return false;
        }
        for q in 0..3u8 {
            for s in self.slots.iter_mut() {
                if n == 0 {
                    return true;
                }
                if let Some(st) = s
                    && st.item == item && st.q == q {
                        let k = st.count.min(n);
                        st.count -= k;
                        n -= k;
                        if st.count == 0 {
                            *s = None;
                        }
                    }
            }
        }
        n == 0
    }
    pub fn take_slot(&mut self, slot: usize, n: u32) -> Option<Stack> {
        let s = self.slots.get_mut(slot)?;
        let st = (*s)?;
        let k = st.count.min(n);
        if k == 0 {
            return None;
        }
        if st.count == k {
            *s = None;
        } else if let Some(x) = s {
            x.count -= k;
        }
        Some(Stack { item: st.item, count: k, q: st.q })
    }
    pub fn swap(&mut self, a: usize, b: usize) {
        if a < self.slots.len() && b < self.slots.len() {
            self.slots.swap(a, b);
        }
    }
}

/// What the player has done, for the stats and the morning's letter.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Stats {
    pub earned: u64,
    pub harvested: u32,
    pub shipped: u32,
    pub tilled: u32,
    pub steps: u32,
    #[serde(default)]
    pub spent: u64,
    #[serde(default)]
    pub visited_village: bool,
    #[serde(default)]
    pub crafted: u32,
    #[serde(default)]
    pub foraged: u32,
    #[serde(default)]
    pub stone: u32,
    #[serde(default)]
    pub slain: u32,
    #[serde(default)]
    pub cooked: u32,
    #[serde(default)]
    pub fished: u32,
    /// fish landed (not the ones that got away)
    #[serde(default)]
    pub caught: u32,
    #[serde(default)]
    pub festivals: u32,
}

/// The whole game, as it is saved.
#[derive(Resource, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Game {
    pub version: u32,
    pub seed: u64,
    pub name: String,
    pub farm_name: String,
    /// which figure the player is (see `models::PLAYER_LOOKS`)
    pub look: u8,
    /// days since the first morning (0: the first of spring, year 1)
    pub day: u32,
    /// minutes since midnight
    pub clock: u32,
    pub weather: Weather,
    pub weather_tomorrow: Weather,
    pub money: u64,
    pub energy: f32,
    pub max_energy: f32,
    pub health: f32,
    pub max_health: f32,
    pub inv: Inventory,
    pub selected: usize,
    pub tools: ToolLevels,
    /// water left in the can
    pub water: u32,
    pub farm: Farm,
    /// in the shipping bin, sold over night
    pub bin: Vec<Stack>,
    pub skills: Skills,
    pub stats: Stats,
    /// what the bin brought last night (for the morning's report)
    pub last_sale: u64,
    /// the player slept in their bed (or fainted) and the morning report is still to be shown
    #[serde(default)]
    pub report_pending: bool,
    /// how well the player knows each villager
    #[serde(default)]
    pub bonds: BTreeMap<Npc, Bond>,
    #[serde(default)]
    pub quests: quests::Quests,
    #[serde(default)]
    pub wild: wild::Wild,
    #[serde(default)]
    pub mine: cave::Mine,
    #[serde(default)]
    pub talents: Vec<talents::Talent>,
    #[serde(default)]
    pub ranch: animals::Ranch,
    #[serde(default)]
    pub home: home::Home,
    /// the player is in their house
    #[serde(default)]
    pub inside: bool,
    /// cooking recipes friends have taught
    #[serde(default)]
    pub learned: Vec<Item>,
    /// everything the player has ever had in hand (the collection book)
    #[serde(default)]
    pub seen: std::collections::BTreeSet<Item>,
    /// collection book milestones paid
    #[serde(default)]
    pub book_paid: u8,
    /// the day the player last took part in a festival
    #[serde(default)]
    pub festival_joined: Option<u32>,
    /// the heart scenes seen (by id)
    #[serde(default)]
    pub scenes_seen: Vec<String>,
    /// the step of the first day being shown (`story::GUIDE.len()`: all done)
    #[serde(default)]
    pub guide: u8,
    /// the pages before the first morning have been read
    #[serde(default)]
    pub intro_seen: bool,
    /// the Glutlicht burns again
    #[serde(default)]
    pub beacon_lit: bool,
}

/// Something the player wants to do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    /// choose a place of the hotbar
    Select(usize),
    /// use what is in the hand on this tile of the farm: a tool, a seed, a thing to set down, food is eaten
    UseOn(Tile),
    /// a better hoe or can works a row: this tile and as many more as its level, on in this direction
    UseRow(Tile, (i32, i32)),
    /// eat what is in the hand
    Eat,
    /// harvest the ripe crop on this tile, or take what lies on it
    Harvest(Tile),
    /// fill the watering can (standing at water)
    Refill,
    /// put this many of this backpack place in the shipping bin
    Ship { slot: usize, count: u32 },
    /// take the last thing put in the bin back out
    Unship,
    /// move a backpack place to another
    Swap(usize, usize),
    /// time passes (minutes)
    Tick(u32),
    /// go to bed: the day ends
    Sleep,
    /// take this found thing (forage in the wild, a drop)
    Pick(Item, u32),
    /// spend this much energy (wild work done elsewhere: a tree in the forest, a rock in the mine)
    Tire(f32),
    /// buy at a shop
    Buy { shop: shop::ShopId, item: Item, count: u32 },
    /// sell a backpack place at a shop
    Sell { shop: shop::ShopId, slot: usize, count: u32 },
    /// take on a request from the board
    Accept(u32),
    /// hand an accepted request back to the board
    GiveUp(u32),
    /// bring a villager what they wanted (story step or request)
    HandIn(Npc),
    /// the player walked into the village
    Visit,
    /// talk to a villager
    Talk(Npc),
    /// give a villager what is in the hand
    Gift(Npc),
    /// make something
    Craft(Item),
    /// take from a wild place: forage, a log, a rock
    Gather { spot: u32, habitat: wild::Habitat, node: wild::Node },
    /// take the lift down to this floor of the mine
    EnterMine(u32),
    /// the ladder one floor further down
    Descend,
    /// back up to the island
    LeaveMine,
    /// strike rock number n of this floor
    MineRock(u32),
    /// a creature was beaten / bit the player
    Slay(cave::Foe),
    Hurt(f32),
    /// take part in today's festival with what is in the hand (at its host, or the one drawn for a winter gift)
    JoinFestival(village::Npc),
    /// a swing of the sword; the creatures of this floor in reach (bit `i` for creature `i`)
    Swing(u64),
    /// creature number … bites
    Bite(u32),
    ChooseTalent(talents::Talent),
    Build(animals::House),
    BuyAnimal(animals::Kind),
    Pet(u32),
    Collect(u32),
    FillFeeder,
    /// the smith makes this tool better
    Upgrade(Item),
    /// the smith melts five of this ore (and a coal) into a bar
    Smelt(Item),
    EnterHouse,
    LeaveHouse,
    /// set down what is in the hand on this cell inside
    PlaceFurniture(home::Cell),
    TakeFurniture(home::Cell),
    TurnFurniture(home::Cell),
    /// make the house bigger (at the carpenter's)
    UpgradeHome,
    /// build the greenhouse (at the carpenter's)
    BuildGreenhouse,
    /// make the hen house or the barn bigger (at Marta's)
    Enlarge(animals::House),
    /// put what is in the hand into the machine on this tile
    LoadMachine(Tile),
    /// take what the machine on this tile has made
    EmptyMachine(Tile),
    /// move a backpack place into the chest on this tile
    ChestPut { tile: Tile, slot: usize },
    /// take a chest's place into the backpack
    ChestTake { tile: Tile, index: usize },
    /// a fish bit here; `good`: pulled at the right moment
    Catch { water: machines::Water, good: bool },
    /// new wallpaper (wall) or floor, of this style
    Decorate { wall: bool, style: u8 },
    Cook(Item),
    /// the pages before the first morning are read
    IntroSeen,
    /// put the heart into the lighthouse's lamp
    LightBeacon,
}

/// What happened.
#[derive(Clone, PartialEq, Debug)]
pub enum Ev {
    Got(Stack),
    /// it did not fit: it lies on the ground (or is lost)
    Dropped(Stack),
    Money(i64),
    Xp(Skill, u32),
    LevelUp(Skill, u8),
    Tilled(Tile),
    Watered(Tile),
    Planted(Tile, CropId),
    Harvested(Tile, Item),
    Hit { tile: Tile, broken: bool },
    Placed(Tile, Item),
    Ate(Item, i32),
    Refilled,
    Shipped(Stack),
    Slept,
    Fainted,
    Swing(Item),
    Note(String),
    /// a story step is done: hand it in to them
    QuestReady(&'static str, Npc),
    /// a quest was handed in (title, money)
    QuestDone(&'static str, u64),
    /// they said this
    Said(Npc, String),
    /// a gift was taken (the reply, the taste)
    Gifted(Npc, Item),
    Met(Npc),
    Bought(Stack),
    Sold(Stack, u64),
    Crafted(Item),
    /// a wild place was struck (broken: it gave its things)
    WildHit { spot: u32, broken: bool },
    /// now on this floor of the mine (0: back up)
    Floor(u32),
    RockHit { i: u32, broken: bool },
    Hurt(f32),
    KnockedOut,
    TalentChosen(talents::Talent),
    Built(animals::House),
    NewAnimal(u32),
    Born(u32),
    Petted(u32),
    Upgraded(Item, u8),
    /// went into the house (true) or out
    Inside(bool),
    /// a cell inside changed: now this stands there (None: nothing)
    Furnished(home::Cell, Option<Item>),
    HomeUpgraded(u8),
    GreenhouseBuilt,
    Enlarged(animals::House),
    /// a machine was given something to work on
    Loaded(Tile, Item),
    /// a chest's content changed
    Stored(Tile),
    Caught(Item),
    /// a new page in the collection book
    Discovered(Item),
    /// several new pages at once
    DiscoveredMany(u32),
    /// creature number … took a blow, or is down
    FoeHit(u32),
    FoeDown(u32),
    /// the old miners' cache at the bottom is open
    CacheOpened,
    /// a festival today
    FestivalDay(festival::Festival),
    /// heart scene number … (in [`scenes::SCENES`]) plays
    Scene(usize),
    /// a friend has a wish
    FavorOffered(Npc),
    Decorated,
    /// a step of the first day is done
    GuideDone(u8),
    /// a chapter of the tale is told to its end (its pages are shown)
    Chapter(usize),
    BeaconLit,
}

/// Why it could not be done (shown to the player).
#[derive(Clone, PartialEq, Debug)]
pub struct No(pub String);

fn no<T>(s: impl Into<String>) -> Result<T, No> {
    Err(No(s.into()))
}

impl Game {
    pub fn new(seed: u64, name: &str, farm_name: &str, look: u8) -> Game {
        let mut inv = Inventory::default();
        for (i, it) in [Item::Hoe, Item::WateringCan, Item::Axe, Item::Pickaxe, Item::Scythe].into_iter().enumerate() {
            inv.slots[i] = Some(Stack::new(it, 1));
        }
        inv.slots[5] = Some(Stack::new(Item::TurnipSeeds, 15));
        let mut g = Game {
            version: SAVE_VERSION,
            seed,
            name: name.into(),
            farm_name: farm_name.into(),
            look,
            day: 0,
            clock: DAY_START,
            weather: Weather::Sun,
            weather_tomorrow: Weather::Sun,
            money: tuning::START_MONEY,
            energy: tuning::START_ENERGY,
            max_energy: tuning::START_ENERGY,
            health: 100.0,
            max_health: 100.0,
            inv,
            selected: 0,
            tools: ToolLevels::default(),
            water: 0,
            farm: Farm::new(seed),
            bin: Vec::new(),
            skills: Skills::default(),
            stats: Stats::default(),
            last_sale: 0,
            report_pending: false,
            bonds: BTreeMap::new(),
            quests: quests::Quests::default(),
            wild: wild::Wild::default(),
            mine: cave::Mine::default(),
            talents: Vec::new(),
            ranch: animals::Ranch::default(),
            home: home::Home::default(),
            inside: false,
            learned: Vec::new(),
            seen: Default::default(),
            book_paid: 0,
            festival_joined: None,
            scenes_seen: Vec::new(),
            guide: 0,
            intro_seen: false,
            beacon_lit: false,
        };
        g.water = g.can_capacity();
        g.quests.morning(0, Season::Spring, seed);
        g
    }

    pub fn season(&self) -> Season {
        Season::of_day(self.day)
    }
    pub fn day_of_season(&self) -> u32 {
        self.day % DAYS_PER_SEASON + 1
    }
    pub fn year(&self) -> u32 {
        self.day / (DAYS_PER_SEASON * 4) + 1
    }
    pub fn weekday(&self) -> &'static str {
        ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"][(self.day % 7) as usize]
    }
    /// 0 = Monday … 6 = Sunday
    pub fn weekday_n(&self) -> u32 {
        self.day % 7
    }
    pub fn date_text(&self) -> String {
        format!("{}, {}. {}", self.weekday(), self.day_of_season(), self.season().name())
    }
    pub fn clock_text(&self) -> String {
        let h = (self.clock / 60) % 24;
        let m = self.clock % 60 / 10 * 10;
        format!("{h:02}:{m:02}")
    }
    pub fn hour(&self) -> f32 {
        self.clock as f32 / 60.0
    }
    pub fn in_hand(&self) -> Option<Stack> {
        self.inv.slots.get(self.selected).copied().flatten()
    }
    pub fn can_capacity(&self) -> u32 {
        tuning::CAN_CAPACITY[self.tools.can.min(4) as usize]
    }
    pub(crate) fn rng(&self, salt: u64) -> Rng {
        Rng::new(self.seed ^ (self.day as u64).wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B) ^ self.clock as u64)
    }

    /// Give the player something; what does not fit is dropped (reported).
    fn give(&mut self, st: Stack, ev: &mut Vec<Ev>) {
        let left = self.inv.add(st);
        let got = st.count - left;
        if got > 0 {
            ev.push(Ev::Got(Stack { count: got, ..st }));
        }
        if left > 0 {
            // (nothing is lost: what does not fit waits in the box by the door)
            let rest = Stack { count: left, ..st };
            let found = self.farm.chests.entry(machines::FOUND).or_default();
            match found.iter_mut().flatten().find(|s| s.item == st.item && s.q == st.q) {
                Some(s) => s.count += left,
                None => found.push(Some(rest)),
            }
            ev.push(Ev::Dropped(rest));
        }
    }

    /// Is something waiting in the lost-and-found box?
    pub fn found_waiting(&self) -> bool {
        self.farm.chests.get(&machines::FOUND).is_some_and(|c| c.iter().any(|s| s.is_some()))
    }

    fn xp(&mut self, s: Skill, n: u32, ev: &mut Vec<Ev>) {
        ev.push(Ev::Xp(s, n));
        if let Some(l) = self.skills.add(s, n) {
            ev.push(Ev::LevelUp(s, l));
            // (each level makes the player a little hardier)
            self.max_energy += 5.0;
            self.max_health += 3.0;
        }
    }

    /// Spend energy on work; refused when none is left.
    fn tire(&mut self, cost: f32) -> Result<(), No> {
        if self.energy <= 0.0 {
            return no("Du bist zu erschöpft. Iss etwas oder geh schlafen.");
        }
        self.energy = (self.energy - cost).max(0.0);
        Ok(())
    }

    fn tool_cost(&self, tool: Item, skill: Skill) -> f32 {
        let lvl = self.skills.level(skill) as f32;
        let c = (tuning::TOOL_ENERGY - lvl * 0.1 - self.tools.of(tool) as f32 * 0.15).max(0.5);
        let half = match tool {
            Item::Hoe | Item::WateringCan => self.has_talent(talents::Talent::Bodenkenner),
            Item::Pickaxe => self.has_talent(talents::Talent::Sprengmeister),
            _ => false,
        };
        if half { c * 0.5 } else { c }
    }

    /// What one of these brings when sold (its quality and the player's talents counted).
    pub fn sell_price(&self, st: &Stack) -> u32 {
        use talents::Talent::*;
        let base = st.price() as f32;
        let cat = st.item.cat();
        let mut k = 1.0;
        if cat == Cat::Crop && self.has_talent(Ackerbauer) {
            k += 0.1;
        }
        if cat == Cat::Animal && self.has_talent(Viehwirt) {
            k += 0.2;
        }
        if cat == Cat::Gem && self.has_talent(Juwelier) {
            k += 0.3;
        }
        if cat == Cat::Fish && self.has_talent(Fischhaendler) {
            k += 0.25;
        }
        // (with the Glutlicht burning the ships are back: everything sells a little better)
        if self.beacon_lit {
            k += 0.05;
        }
        (base * k).round() as u32
    }

    /// Do it, or say why not.
    pub fn apply(&mut self, cmd: Cmd) -> Result<Vec<Ev>, No> {
        let mut ev = Vec::new();
        let favors_before = self.favors_open();
        match cmd {
            Cmd::Select(i) => {
                if i >= HOTBAR {
                    return no("Diesen Platz gibt es nicht.");
                }
                self.selected = i;
            }
            Cmd::Swap(a, b) => {
                if a >= BACKPACK || b >= BACKPACK {
                    return no("Diesen Platz gibt es nicht.");
                }
                self.inv.swap(a, b);
            }
            Cmd::Tick(m) => {
                self.clock += m;
                if self.clock >= DAY_END {
                    self.clock = DAY_END;
                    ev.push(Ev::Fainted);
                    let lost = (self.money / 10).min(1000);
                    self.money -= lost;
                    if lost > 0 {
                        ev.push(Ev::Money(-(lost as i64)));
                    }
                    ev.push(Ev::Note("Du bist vor Müdigkeit umgefallen. Jemand hat dich nach Hause gebracht.".into()));
                    self.end_day(&mut ev, true);
                }
            }
            Cmd::Sleep => {
                ev.push(Ev::Slept);
                self.end_day(&mut ev, false);
            }
            Cmd::Eat => {
                let Some(st) = self.in_hand() else { return no("Du hast nichts in der Hand.") };
                let e = st.item.def().energy;
                if e <= 0 {
                    return no(format!("{} kann man nicht essen.", st.item.name()));
                }
                if self.energy >= self.max_energy && self.health >= self.max_health {
                    return no("Du bist satt.");
                }
                self.inv.take_slot(self.selected, 1);
                let e = if st.item.cat() == Cat::Forage && self.has_talent(talents::Talent::Kraeuterkunde) { e * 3 / 2 } else { e };
                self.energy = (self.energy + e as f32).min(self.max_energy);
                self.health = (self.health + e as f32 * 0.45).min(self.max_health);
                ev.push(Ev::Ate(st.item, e));
            }
            Cmd::Refill => {
                if self.in_hand().map(|s| s.item) != Some(Item::WateringCan) && !self.inv.has(Item::WateringCan, 1) {
                    return no("Du hast keine Gießkanne.");
                }
                if self.water >= self.can_capacity() {
                    return no("Die Gießkanne ist schon voll.");
                }
                self.water = self.can_capacity();
                ev.push(Ev::Refilled);
            }
            Cmd::Ship { slot, count } => {
                let Some(st) = self.inv.slots.get(slot).copied().flatten() else { return no("Da ist nichts.") };
                if !st.item.sellable() {
                    return no(format!("{} lässt sich nicht verkaufen.", st.item.name()));
                }
                let st = self.inv.take_slot(slot, count.max(1)).expect("slot");
                match self.bin.last_mut() {
                    Some(last) if last.item == st.item && last.q == st.q => last.count += st.count,
                    _ => self.bin.push(st),
                }
                ev.push(Ev::Shipped(st));
            }
            Cmd::Unship => {
                let Some(st) = self.bin.pop() else { return no("Die Kiste ist leer.") };
                let left = self.inv.add(st);
                if left > 0 {
                    self.bin.push(Stack { count: left, ..st });
                    if left == st.count {
                        return no("Kein Platz im Rucksack.");
                    }
                }
                ev.push(Ev::Got(Stack { count: st.count - left, ..st }));
            }
            Cmd::Pick(item, n) => {
                if self.inv.room_for(Stack::new(item, n)) == 0 {
                    return no("Dein Rucksack ist voll.");
                }
                self.give(Stack::new(item, n), &mut ev);
                if item.cat() == Cat::Forage {
                    self.stats.foraged += 1;
                    self.xp(Skill::Foraging, 7, &mut ev);
                }
            }
            Cmd::Tire(e) => {
                self.tire(e)?;
            }
            Cmd::Harvest(t) => self.harvest(t, &mut ev)?,
            Cmd::UseOn(t) => self.use_on(t, &mut ev)?,
            Cmd::UseRow(t, d) => {
                self.use_on(t, &mut ev)?;
                let item = self.in_hand().map(|s| s.item);
                if matches!(item, Some(Item::Hoe | Item::WateringCan)) {
                    let reach = self.tools.of(item.expect("tool")) as i32;
                    for i in 1..=reach {
                        let next = (t.0 + d.0 * i, t.1 + d.1 * i);
                        let mut more = Vec::new();
                        if self.use_on(next, &mut more).is_err() {
                            break;
                        }
                        ev.extend(more.into_iter().filter(|e| !matches!(e, Ev::Swing(_))));
                    }
                }
            }
            Cmd::Buy { shop, item, count } => self.buy(shop, item, count, &mut ev)?,
            Cmd::Sell { shop, slot, count } => self.sell(shop, slot, count, &mut ev)?,
            Cmd::Accept(id) => self.accept(id)?,
            Cmd::GiveUp(id) => match self.quests.board.iter_mut().find(|r| r.id == id && r.accepted) {
                Some(r) => r.accepted = false,
                None => return no("Diese Bitte hast du nicht angenommen."),
            },
            Cmd::HandIn(n) => self.hand_in(n, &mut ev)?,
            Cmd::Visit => {
                if self.stats.visited_village {
                    return Ok(ev);
                }
                self.stats.visited_village = true;
            }
            Cmd::Talk(n) => self.talk(n, &mut ev),
            Cmd::Gift(n) => self.gift(n, &mut ev)?,
            Cmd::Craft(it) => self.craft(it, &mut ev)?,
            Cmd::EnterMine(f) => self.enter_mine(f, &mut ev)?,
            Cmd::Descend => self.descend(&mut ev)?,
            Cmd::LeaveMine => self.leave_mine(&mut ev),
            Cmd::MineRock(i) => self.mine_rock(i, &mut ev)?,
            Cmd::Slay(f) => self.slay(f, &mut ev),
            Cmd::Hurt(d) => self.hurt(d, &mut ev),
            Cmd::JoinFestival(n) => self.join_festival(n, &mut ev)?,
            Cmd::Swing(hit) => self.swing(hit, &mut ev)?,
            Cmd::Bite(i) => self.bitten(i, &mut ev),
            Cmd::ChooseTalent(t) => self.choose_talent(t, &mut ev)?,
            Cmd::Build(h) => self.build_house(h, &mut ev)?,
            Cmd::BuyAnimal(k) => self.buy_animal(k, &mut ev)?,
            Cmd::Pet(id) => self.pet(id, &mut ev)?,
            Cmd::Collect(id) => self.collect(id, &mut ev)?,
            Cmd::FillFeeder => self.fill_feeder(&mut ev)?,
            Cmd::Upgrade(t) => self.upgrade(t, &mut ev)?,
            Cmd::Smelt(ore) => self.smelt(ore, &mut ev)?,
            Cmd::EnterHouse => self.enter_house(&mut ev)?,
            Cmd::LeaveHouse => self.leave_house(&mut ev),
            Cmd::PlaceFurniture(c) => self.place_furniture(c, &mut ev)?,
            Cmd::TakeFurniture(c) => self.take_furniture(c, &mut ev)?,
            Cmd::TurnFurniture(c) => self.turn_furniture(c, &mut ev)?,
            Cmd::UpgradeHome => self.upgrade_home(&mut ev)?,
            Cmd::BuildGreenhouse => self.build_greenhouse(&mut ev)?,
            Cmd::Enlarge(h) => self.enlarge(h, &mut ev)?,
            Cmd::LoadMachine(t) => self.load_machine(t, &mut ev)?,
            Cmd::EmptyMachine(t) => self.empty_machine(t, &mut ev)?,
            Cmd::ChestPut { tile, slot } => self.chest_put(tile, slot, &mut ev)?,
            Cmd::ChestTake { tile, index } => self.chest_take(tile, index, &mut ev)?,
            Cmd::Catch { water, good } => self.catch(water, good, &mut ev)?,
            Cmd::Decorate { wall, style } => self.decorate(wall, style, &mut ev)?,
            Cmd::Cook(it) => self.cook(it, &mut ev)?,
            Cmd::IntroSeen => self.intro_seen = true,
            Cmd::LightBeacon => self.light_beacon(&mut ev)?,
            Cmd::Gather { spot, habitat, node } => {
                let before = self.inv.count(Item::Stone);
                self.gather(spot, habitat, node, &mut ev)?;
                if node == wild::Node::Forage && ev.iter().any(|e| matches!(e, Ev::WildHit { broken: true, .. })) {
                    self.stats.foraged += 1;
                }
                self.stats.stone += self.inv.count(Item::Stone).saturating_sub(before);
            }
        }
        self.note_seen(&mut ev);
        self.check_guide(&mut ev);
        self.check_story(&mut ev);
        // (a friend has a new wish)
        for i in self.favors_open() {
            if !favors_before.contains(&i) {
                ev.push(Ev::FavorOffered(friends::FAVORS[i].giver));
            }
        }
        Ok(ev)
    }

    fn harvest(&mut self, t: Tile, ev: &mut Vec<Ev>) -> Result<(), No> {
        let ripe = self.farm.soil.get(&t).and_then(|s| s.crop).filter(|c| c.ripe());
        let Some(c) = ripe else {
            if let Some(Obj::Forage(item)) = self.farm.objs.get(&t).copied() {
                if self.inv.room_for(Stack::new(item, 1)) == 0 {
                    return no("Dein Rucksack ist voll.");
                }
                self.farm.objs.remove(&t);
                self.give(Stack::new(item, 1), ev);
                self.stats.foraged += 1;
                self.xp(Skill::Foraging, 7, ev);
                return Ok(());
            }
            return no("Hier ist nichts zu ernten.");
        };
        let d = c.id.def();
        if c.id == CropId::Wheat && self.in_hand().map(|s| s.item) != Some(Item::Scythe) {
            // (wheat is cut with the sickle, but by hand it is fine too)
        }
        let q = {
            let mut r = self.rng(t.0 as u64 * 977 + t.1 as u64);
            let lvl = self.skills.level(Skill::Farming) as f32;
            let fert = self.farm.soil.get(&t).is_some_and(|s| s.fert);
            let gold = 0.02 + lvl * 0.012 + if fert { 0.08 } else { 0.0 } + if self.has_talent(talents::Talent::Gaertnermeister) { 0.1 } else { 0.0 };
            let silver = 0.1 + lvl * 0.03 + if fert { 0.15 } else { 0.0 };
            let x = r.f();
            if x < gold {
                2
            } else if x < gold + silver {
                1
            } else {
                0
            }
        };
        let st = Stack { item: d.harvest, count: d.yield_n, q };
        if self.inv.room_for(st) < st.count {
            return no("Dein Rucksack ist voll.");
        }
        self.give(st, ev);
        ev.push(Ev::Harvested(t, d.harvest));
        self.stats.harvested += st.count;
        let soil = self.farm.soil.get_mut(&t).expect("soil");
        if d.regrow > 0 {
            if let Some(cr) = soil.crop.as_mut() {
                cr.regrow_wait = d.regrow;
                cr.harvests += 1;
            }
        } else {
            soil.crop = None;
            // (the fertilizer is spent with the harvest)
            soil.fert = false;
        }
        let xp = (d.harvest.def().sell as f32).sqrt() as u32 + 2;
        self.xp(Skill::Farming, xp, ev);
        Ok(())
    }

    fn use_on(&mut self, t: Tile, ev: &mut Vec<Ev>) -> Result<(), No> {
        let Some(hand) = self.in_hand() else { return no("Du hast nichts in der Hand.") };
        if !farm::on_farm(t) {
            return no("Das geht nur auf deinem Hof.");
        }
        let item = hand.item;
        match item {
            Item::Hoe => {
                if self.farm.objs.contains_key(&t) {
                    return no("Da liegt etwas im Weg.");
                }
                if let Some(s) = self.farm.soil.get(&t) {
                    // (the hoe turns a withered plant under)
                    if s.crop.is_some_and(|c| c.dead) {
                        self.tire(self.tool_cost(Item::Hoe, Skill::Farming))?;
                        if let Some(s) = self.farm.soil.get_mut(&t) {
                            s.crop = None;
                        }
                        ev.push(Ev::Swing(Item::Hoe));
                        ev.push(Ev::Tilled(t));
                        return Ok(());
                    }
                    return no("Das ist schon Ackerboden.");
                }
                if !self.farm.tillable(t) {
                    return no("Hier lässt sich nicht hacken.");
                }
                self.tire(self.tool_cost(item, Skill::Farming))?;
                ev.push(Ev::Swing(item));
                self.farm.soil.insert(t, Soil { watered: self.weather.wets(), crop: None, fert: false });
                self.stats.tilled += 1;
                ev.push(Ev::Tilled(t));
                // (a better hoe tills the row ahead as well)
                Ok(())
            }
            Item::WateringCan => {
                if self.water == 0 {
                    return no("Die Gießkanne ist leer. Fülle sie am Teich auf.");
                }
                let Some(soil) = self.farm.soil.get_mut(&t) else { return no("Hier gibt es nichts zu gießen.") };
                if soil.watered {
                    return no("Schon gegossen.");
                }
                soil.watered = true;
                self.water -= 1;
                self.tire(self.tool_cost(item, Skill::Farming) * 0.75)?;
                ev.push(Ev::Swing(item));
                ev.push(Ev::Watered(t));
                Ok(())
            }
            Item::Axe | Item::Pickaxe | Item::Scythe | Item::Sword => self.hit(t, item, ev),
            _ if item.crop().is_some() => {
                let c = item.crop().expect("crop");
                let season = self.season();
                let Some(soil) = self.farm.soil.get_mut(&t) else { return no("Säen geht nur auf gehacktem Boden.") };
                if soil.crop.is_some() {
                    return no("Hier wächst schon etwas.");
                }
                if !c.grows_in(season) && !farm::in_greenhouse(t) {
                    return no(format!("{} wächst nicht im {}.", c.def().name, season.name()));
                }
                soil.crop = Some(farm::Crop::new(c));
                self.inv.take_slot(self.selected, 1);
                ev.push(Ev::Planted(t, c));
                self.xp(Skill::Farming, 1, ev);
                Ok(())
            }
            Item::Fertilizer => {
                let Some(soil) = self.farm.soil.get_mut(&t) else { return no("Dünger gehört auf gehackten Boden.") };
                if soil.fert {
                    return no("Hier ist schon gedüngt.");
                }
                soil.fert = true;
                self.inv.take_slot(self.selected, 1);
                ev.push(Ev::Placed(t, item));
                Ok(())
            }
            _ if item.cat() == Cat::Machine => {
                if self.farm.objs.contains_key(&t) || self.farm.soil.get(&t).is_some_and(|s| s.crop.is_some()) {
                    return no("Hier ist kein Platz.");
                }
                if !self.farm.tillable(t) && !matches!(item, Item::WoodPath | Item::StonePath) {
                    return no("Hier kann man nichts aufstellen.");
                }
                self.farm.soil.remove(&t);
                self.farm.objs.insert(t, Obj::Placed(item));
                self.inv.take_slot(self.selected, 1);
                ev.push(Ev::Placed(t, item));
                Ok(())
            }
            _ if item.edible() => {
                let r = self.apply(Cmd::Eat)?;
                ev.extend(r);
                Ok(())
            }
            _ => no(format!("Mit {} kann man hier nichts machen.", item.name())),
        }
    }

    /// Strike what lies on a tile with a tool.
    fn hit(&mut self, t: Tile, tool: Item, ev: &mut Vec<Ev>) -> Result<(), No> {
        let lvl = self.tools.of(tool);
        let Some(obj) = self.farm.objs.get(&t).copied() else {
            // (the sickle cuts nothing and costs nothing; the axe and the pick in the empty air cost a little)
            if matches!(tool, Item::Axe | Item::Pickaxe) {
                self.tire(self.tool_cost(tool, Skill::Foraging) * 0.5)?;
            }
            ev.push(Ev::Swing(tool));
            // (sickle, pick and hoe clear away a withered plant)
            if matches!(tool, Item::Scythe | Item::Pickaxe) && self.farm.soil.get(&t).and_then(|s| s.crop).is_some_and(|c| c.dead) {
                if let Some(s) = self.farm.soil.get_mut(&t) {
                    s.crop = None;
                }
                ev.push(Ev::Hit { tile: t, broken: true });
                return Ok(());
            }
            // (a pick on bare soil breaks it back to grass)
            if tool == Item::Pickaxe && self.farm.soil.get(&t).is_some_and(|s| s.crop.is_none()) {
                self.farm.soil.remove(&t);
                ev.push(Ev::Hit { tile: t, broken: true });
            }
            return Ok(());
        };
        if let Obj::Placed(i) = obj {
            if self.farm.work.contains_key(&t) && tool == Item::Pickaxe {
                return no(format!("{} arbeitet noch. Erst leeren.", i.name()));
            }
            if self.farm.chests.get(&t).is_some_and(|c| c.iter().any(|s| s.is_some())) && tool == Item::Pickaxe {
                return no("Erst die Truhe ausräumen.");
            }
        }
        let needs = obj.needs();
        if needs != Some(tool) && !(tool == Item::Sword && obj == Obj::Weed) {
            return match needs {
                Some(n) => no(format!("Dafür brauchst du {}.", match n {
                    Item::Axe => "die Axt",
                    Item::Pickaxe => "die Spitzhacke",
                    _ => "die Sichel",
                })),
                None => no("Das lässt sich nicht zerschlagen."),
            };
        }
        let skill = if tool == Item::Pickaxe { Skill::Mining } else { Skill::Foraging };
        if tool != Item::Scythe && tool != Item::Sword {
            self.tire(self.tool_cost(tool, skill))?;
        }
        ev.push(Ev::Swing(tool));
        let power = 1 + lvl as u32;
        let (broken, left) = match obj {
            Obj::Stump(hp) | Obj::Boulder(hp) | Obj::Tree(hp, _) => {
                if obj.min_level() > lvl {
                    ev.push(Ev::Hit { tile: t, broken: false });
                    return no(format!("Zu hart. Dafür brauchst du eine bessere {}.", if tool == Item::Axe { "Axt" } else { "Spitzhacke" }));
                }
                let hp = hp.saturating_sub(power);
                (hp == 0, hp)
            }
            _ => (true, 0),
        };
        if !broken {
            match self.farm.objs.get_mut(&t) {
                Some(Obj::Stump(h)) | Some(Obj::Boulder(h)) | Some(Obj::Tree(h, _)) => *h = left,
                _ => {}
            }
            ev.push(Ev::Hit { tile: t, broken: false });
            return Ok(());
        }
        self.farm.objs.remove(&t);
        ev.push(Ev::Hit { tile: t, broken: true });
        let mut r = self.rng(t.0 as u64 * 131 + t.1 as u64 * 7);
        let drops: Vec<Stack> = match obj {
            Obj::Weed => {
                let mut v = vec![Stack::new(Item::Fiber, 1)];
                if r.chance(0.05) {
                    v.push(Stack::new(Item::WheatSeeds, 1));
                }
                v
            }
            Obj::Twig => vec![Stack::new(Item::Wood, 1 + r.int(0, 1) as u32)],
            Obj::Stone => {
                let mut v = vec![Stack::new(Item::Stone, 1 + r.int(0, 1) as u32)];
                if r.chance(0.08) {
                    v.push(Stack::new(Item::CopperOre, 1));
                }
                v
            }
            Obj::Stump(_) => vec![Stack::new(Item::Hardwood, 2), Stack::new(Item::Wood, 2)],
            Obj::Boulder(_) => vec![Stack::new(Item::Stone, 10), Stack::new(Item::Coal, r.int(0, 1) as u32)],
            Obj::Tree(_, _) => {
                let more = if self.has_talent(talents::Talent::Holzfaeller) { 4 } else { 0 };
                let mut v = vec![Stack::new(Item::Wood, 10 + more + r.int(0, 4) as u32), Stack::new(Item::Sap, 1 + r.int(0, 2) as u32)];
                if r.chance(0.5) {
                    v.push(Stack::new(Item::Hardwood, 1));
                }
                // (a stump stays behind)
                self.farm.objs.insert(t, Obj::Stump(tuning::STUMP_HP));
                v
            }
            Obj::Forage(i) => vec![Stack::new(i, 1)],
            Obj::Placed(i) => vec![Stack::new(i, 1)],
        };
        for d in drops.into_iter().filter(|d| d.count > 0) {
            if d.item == Item::Stone {
                self.stats.stone += d.count;
            }
            if d.item.cat() == Cat::Forage {
                self.stats.foraged += 1;
            }
            self.give(d, ev);
        }
        let xp = match obj {
            Obj::Tree(..) => 12,
            Obj::Stump(_) | Obj::Boulder(_) => 8,
            Obj::Weed => 1,
            _ => 2,
        };
        self.xp(skill, xp, ev);
        Ok(())
    }

    /// The night: the bin is sold, the fields grow, the weather turns, a new morning.
    fn end_day(&mut self, ev: &mut Vec<Ev>, fainted: bool) {
        // (one wakes in bed)
        self.inside = true;
        // sell what is in the bin
        let sale: u64 = self.bin.iter().map(|s| self.sell_price(s) as u64 * s.count as u64).sum();
        self.stats.shipped += self.bin.iter().map(|s| s.count).sum::<u32>();
        self.bin.clear();
        self.money += sale;
        self.stats.earned += sale;
        self.last_sale = sale;
        if sale > 0 {
            ev.push(Ev::Money(sale as i64));
        }
        // the next day
        let late = self.clock > 24 * 60;
        self.day += 1;
        self.weather = self.weather_tomorrow;
        let season = self.season();
        let mut r = self.rng(0xDA7);
        self.weather_tomorrow = match season {
            Season::Winter => {
                if r.chance(0.3) {
                    Weather::Snow
                } else {
                    Weather::Sun
                }
            }
            Season::Summer => {
                if r.chance(0.12) {
                    Weather::Rain
                } else {
                    Weather::Sun
                }
            }
            _ => {
                if r.chance(0.22) {
                    Weather::Rain
                } else {
                    Weather::Sun
                }
            }
        };
        // (the first day of a season is always fair)
        if self.day_of_season() == DAYS_PER_SEASON {
            self.weather_tomorrow = Weather::Sun;
        }
        self.farm.night(self.day, season, self.weather, self.seed);
        self.bees_night();
        self.clock = DAY_START;
        let rest = if fainted {
            0.5
        } else if late {
            0.75
        } else {
            1.0
        };
        // (a night in bed fills the energy up; a short one or fainting only partly)
        self.energy = self.max_energy * rest;
        self.health = self.max_health;
        self.report_pending = true;
        // the village's new day
        if self.day.is_multiple_of(7) {
            for b in self.bonds.values_mut() {
                b.week_gifts = 0;
            }
        }
        self.wild.morning();
        self.quests.morning(self.day, season, self.seed);
        // (a new day always starts up on the island: the mine floor and its fights are gone)
        self.mine.floor = 0;
        self.mine.broken.clear();
        self.mine.hits.clear();
        self.mine.foe_dmg.clear();
        self.mine.slain.clear();
        self.animals_night(ev);
        self.friends_morning(ev);
        self.festival_morning(ev);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Game {
        Game::new(7, "Test", "Testhof", 0)
    }

    fn clear_tile(g: &mut Game) -> Tile {
        // a tile near the house that is free
        for y in 10..60 {
            for x in 30..80 {
                let t = (x, y);
                if g.farm.tillable(t) && !g.farm.objs.contains_key(&t) {
                    return t;
                }
            }
        }
        panic!("no free tile");
    }

    #[test]
    fn till_sow_water_and_harvest_a_turnip() {
        let mut g = fresh();
        let t = clear_tile(&mut g);
        g.apply(Cmd::Select(0)).unwrap();
        let ev = g.apply(Cmd::UseOn(t)).unwrap();
        assert!(ev.contains(&Ev::Tilled(t)));
        g.apply(Cmd::Select(5)).unwrap();
        assert!(g.apply(Cmd::UseOn(t)).unwrap().contains(&Ev::Planted(t, CropId::Turnip)));
        assert_eq!(g.inv.count(Item::TurnipSeeds), 14);
        for _ in 0..4 {
            g.apply(Cmd::Select(1)).unwrap();
            g.apply(Cmd::UseOn(t)).unwrap();
            assert!(g.apply(Cmd::Harvest(t)).is_err(), "not ripe yet");
            g.weather_tomorrow = Weather::Sun;
            g.apply(Cmd::Sleep).unwrap();
        }
        let ev = g.apply(Cmd::Harvest(t)).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Ev::Harvested(_, Item::Turnip))));
        assert_eq!(g.inv.count(Item::Turnip), 1);
        assert!(g.farm.soil[&t].crop.is_none());
    }

    #[test]
    fn unwatered_crops_do_not_grow() {
        let mut g = fresh();
        let t = clear_tile(&mut g);
        g.apply(Cmd::UseOn(t)).unwrap();
        g.apply(Cmd::Select(5)).unwrap();
        g.apply(Cmd::UseOn(t)).unwrap();
        g.weather_tomorrow = Weather::Sun;
        g.apply(Cmd::Sleep).unwrap();
        assert_eq!(g.farm.soil[&t].crop.unwrap().age, 0);
    }

    #[test]
    fn shipping_pays_over_night() {
        let mut g = fresh();
        g.inv.slots[9] = Some(Stack::new(Item::Turnip, 3));
        let before = g.money;
        g.apply(Cmd::Ship { slot: 9, count: 3 }).unwrap();
        assert!(g.inv.slots[9].is_none());
        assert_eq!(g.money, before);
        g.apply(Cmd::Sleep).unwrap();
        assert_eq!(g.money, before + 3 * Item::Turnip.def().sell as u64);
        assert!(g.apply(Cmd::Ship { slot: 0, count: 1 }).is_err(), "a hoe cannot be sold");
    }

    #[test]
    fn energy_runs_out_and_sleep_restores_it() {
        let mut g = fresh();
        g.energy = 1.0;
        let t = clear_tile(&mut g);
        g.apply(Cmd::UseOn(t)).unwrap();
        assert_eq!(g.energy, 0.0);
        let t2 = (t.0 + 1, t.1);
        assert!(g.apply(Cmd::UseOn(t2)).is_err());
        g.apply(Cmd::Sleep).unwrap();
        assert_eq!(g.energy, g.max_energy);
    }

    #[test]
    fn staying_up_until_two_faints() {
        let mut g = fresh();
        let day = g.day;
        let ev = g.apply(Cmd::Tick(DAY_END - DAY_START)).unwrap();
        assert!(ev.contains(&Ev::Fainted));
        assert_eq!(g.day, day + 1);
        assert_eq!(g.clock, DAY_START);
        assert!(g.energy < g.max_energy);
    }

    #[test]
    fn crops_wither_when_the_season_ends() {
        let mut g = fresh();
        let t = clear_tile(&mut g);
        g.apply(Cmd::UseOn(t)).unwrap();
        g.apply(Cmd::Select(5)).unwrap();
        g.day = DAYS_PER_SEASON - 1;
        g.apply(Cmd::UseOn(t)).unwrap();
        g.apply(Cmd::Sleep).unwrap();
        assert!(g.farm.soil[&t].crop.unwrap().dead, "a spring crop dies in summer");
        assert!(g.apply(Cmd::Select(5)).is_ok());
    }

    #[test]
    fn clearing_the_farm_gives_wood_and_stone() {
        let mut g = fresh();
        let twig = *g.farm.objs.iter().find(|(_, o)| **o == Obj::Twig).unwrap().0;
        let stone = *g.farm.objs.iter().find(|(_, o)| **o == Obj::Stone).unwrap().0;
        g.apply(Cmd::Select(2)).unwrap();
        g.apply(Cmd::UseOn(twig)).unwrap();
        assert!(g.inv.count(Item::Wood) >= 1);
        assert!(g.apply(Cmd::UseOn(stone)).is_err(), "the axe does not break stones");
        g.apply(Cmd::Select(3)).unwrap();
        g.apply(Cmd::UseOn(stone)).unwrap();
        assert!(g.inv.count(Item::Stone) >= 1);
    }

    #[test]
    fn a_tree_takes_many_blows_and_leaves_a_stump() {
        let mut g = fresh();
        let t = *g.farm.objs.iter().find(|(_, o)| matches!(o, Obj::Tree(..))).unwrap().0;
        g.apply(Cmd::Select(2)).unwrap();
        let mut n = 0;
        while matches!(g.farm.objs.get(&t), Some(Obj::Tree(..))) {
            g.apply(Cmd::UseOn(t)).unwrap();
            n += 1;
            assert!(n < 50);
        }
        assert!(n >= 5);
        assert!(matches!(g.farm.objs.get(&t), Some(Obj::Stump(_))));
        assert!(g.inv.count(Item::Wood) >= 10);
    }

    #[test]
    fn the_game_saves_and_loads_unchanged() {
        let mut g = fresh();
        let t = clear_tile(&mut g);
        g.apply(Cmd::UseOn(t)).unwrap();
        let s = serde_json::to_string(&g).unwrap();
        let back: Game = serde_json::from_str(&s).unwrap();
        assert_eq!(g, back);
    }

    #[test]
    fn the_same_seed_makes_the_same_farm() {
        assert_eq!(Game::new(42, "a", "b", 0).farm, Game::new(42, "a", "b", 0).farm);
        assert_ne!(Game::new(42, "a", "b", 0).farm, Game::new(43, "a", "b", 0).farm);
    }

    #[test]
    fn the_backpack_stacks_and_overflows() {
        let mut inv = Inventory::default();
        assert_eq!(inv.add(Stack::new(Item::Stone, 150)), 0);
        assert_eq!(inv.count(Item::Stone), 150);
        assert_eq!(inv.slots.iter().flatten().count(), 2);
        let full = inv.add(Stack::new(Item::Wood, 99 * 40));
        assert_eq!(full, 99 * 40 - 99 * 28);
        assert!(inv.take(Item::Stone, 120));
        assert!(!inv.take(Item::Stone, 31));
        assert_eq!(inv.count(Item::Stone), 30);
    }
}

#[cfg(test)]
mod v1_fixes {
    use super::*;
    use crate::game::items::Stack;

    fn on_farm_tile(g: &Game) -> Tile {
        // a free, tillable tile with free tiles east of it
        (0..60).flat_map(|x| (0..60).map(move |y| (x, y))).find(|&(x, y)| (0..4).all(|i| {
            let t = (x + i, y);
            g.farm.tillable(t) && !g.farm.objs.contains_key(&t) && !g.farm.soil.contains_key(&t)
        })).expect("free row")
    }

    #[test]
    fn a_better_hoe_tills_a_row() {
        let mut g = Game::new(3, "A", "B", 0);
        let t = on_farm_tile(&g);
        g.selected = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::Hoe)).unwrap();
        *g.tools.of_mut(Item::Hoe).unwrap() = 2;
        g.apply(Cmd::UseRow(t, (1, 0))).unwrap();
        for i in 0..3 {
            assert!(g.farm.soil.contains_key(&(t.0 + i, t.1)), "tile {i} tilled");
        }
        assert!(!g.farm.soil.contains_key(&(t.0 + 3, t.1)), "only as far as the level");
    }

    #[test]
    fn withered_plants_can_be_cleared() {
        let mut g = Game::new(3, "A", "B", 0);
        let t = on_farm_tile(&g);
        let mut c = crate::game::farm::Crop::new(crate::game::crops::CropId::Turnip);
        c.dead = true;
        g.farm.soil.insert(t, crate::game::farm::Soil { watered: false, crop: Some(c), fert: true });
        g.selected = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::Scythe)).unwrap();
        g.apply(Cmd::UseOn(t)).unwrap();
        assert!(g.farm.soil[&t].crop.is_none());
    }

    #[test]
    fn nothing_is_lost_when_the_backpack_is_full() {
        let mut g = Game::new(3, "A", "B", 0);
        for s in g.inv.slots.iter_mut().filter(|s| s.is_none()) {
            *s = Some(Stack::new(Item::Stone, Item::Stone.stack()));
        }
        let mut ev = Vec::new();
        g.give(Stack::new(Item::Wood, 7), &mut ev);
        assert!(g.found_waiting());
        g.apply(Cmd::Select(0)).unwrap();
        // make room and take it out of the lost-and-found box
        g.inv.slots[29] = None;
        g.apply(Cmd::ChestTake { tile: machines::FOUND, index: 0 }).unwrap();
        assert!(g.inv.has(Item::Wood, 7));
        assert!(!g.found_waiting());
        assert!(g.apply(Cmd::ChestPut { tile: machines::FOUND, slot: 0 }).is_err());
    }
}
