//! Two years of play by a restless player who tries everything, saved and loaded every night.
//! Nothing may break: no panic, no lost things, nothing out of bounds, every save loads as it was saved.

use super::animals::{House, Kind};
use super::festival::Festival;
use super::items::{Cat, Item, Stack};
use super::machines::Water;
use super::shop::ShopId;
use super::talents::Talent;
use super::village::{Npc, MAX_POINTS};
use super::wild::{Habitat, Node};
use super::{Cmd, Ev, Game, Tile, DAY_END, DAY_START};
use crate::util::Rng;

const DAYS: u32 = 2 * 4 * super::DAYS_PER_SEASON;

/// Everything that must hold after any step.
fn check(g: &Game, what: &str) {
    assert!(g.energy >= 0.0 && g.energy <= g.max_energy + 1e-3, "{what}: energy {}", g.energy);
    assert!(g.health >= 0.0 && g.health <= g.max_health + 1e-3, "{what}: health {}", g.health);
    assert!(g.clock >= DAY_START && g.clock <= DAY_END, "{what}: clock {}", g.clock);
    assert!(g.selected < g.inv.slots.len(), "{what}: selected {}", g.selected);
    for s in g.inv.slots.iter().flatten() {
        assert!(s.count > 0 && s.count <= s.item.stack().max(1), "{what}: stack {s:?}");
    }
    for b in g.bonds.values() {
        assert!((0..=MAX_POINTS).contains(&b.points), "{what}: bond {b:?}");
    }
    assert!(g.water <= g.can_capacity(), "{what}: water {}", g.water);
    if g.mine.floor == 0 {
        assert!(g.mine.broken.is_empty() && g.mine.hits.is_empty() && g.mine.foe_dmg.is_empty() && g.mine.slain.is_empty(), "{what}: the mine's fights stay behind");
    }
    // (the mine goes on below the bottom's cache: no floor deeper than the deepest reached)
    assert!(g.mine.floor <= g.mine.deepest, "{what}: floor {} below the deepest {}", g.mine.floor, g.mine.deepest);
    for a in &g.ranch.animals {
        assert!((0..=1000).contains(&a.love), "{what}: animal {a:?}");
    }
    assert!(g.festival_joined.is_none_or(|d| d <= g.day), "{what}: joined a festival to come");
    let mut ids = g.scenes_seen.clone();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), g.scenes_seen.len(), "{what}: a scene seen twice");
}

/// Free tiles on the farm to work on.
fn field(g: &Game) -> Vec<Tile> {
    let mut v = Vec::new();
    for y in 10..60 {
        for x in 30..80 {
            if g.farm.tillable((x, y)) && !g.farm.objs.contains_key(&(x, y)) && v.len() < 24 {
                v.push((x, y));
            }
        }
    }
    v
}

/// One thing the restless player tries.
fn some_cmd(g: &Game, r: &mut Rng, field: &[Tile]) -> Cmd {
    let npc = *r.pick(&Npc::ALL);
    let tile = *r.pick(field);
    let slot = r.int(0, g.inv.slots.len() as i32 - 1) as usize;
    let shops = [ShopId::Store, ShopId::Smithy, ShopId::Carpenter, ShopId::Tavern, ShopId::Ranch, ShopId::Market];
    match r.int(0, 44) {
        0..=3 => Cmd::Select(r.int(0, 9) as usize),
        4..=8 => Cmd::UseOn(tile),
        9 => Cmd::UseRow(tile, *r.pick(&[(1, 0), (-1, 0), (0, 1), (0, -1)])),
        10 => Cmd::Harvest(tile),
        11 => Cmd::Refill,
        12 => Cmd::Ship { slot, count: r.int(1, 5) as u32 },
        13 => Cmd::Unship,
        14 => Cmd::Swap(slot, r.int(0, g.inv.slots.len() as i32 - 1) as usize),
        15 => Cmd::Tick(r.int(5, 60) as u32),
        16 => Cmd::Eat,
        17 => {
            let shop = *r.pick(&shops);
            let stock = g.shop_stock(shop);
            if stock.is_empty() {
                return Cmd::Visit;
            }
            Cmd::Buy { shop, item: r.pick(&stock).0, count: r.int(1, 6) as u32 }
        }
        18 => Cmd::Sell { shop: *r.pick(&shops), slot, count: r.int(1, 3) as u32 },
        19 => match g.quests.board.get(r.int(0, 3) as usize) {
            Some(q) if r.chance(0.8) => Cmd::Accept(q.id),
            Some(q) => Cmd::GiveUp(q.id),
            None => Cmd::Visit,
        },
        20 => Cmd::HandIn(npc),
        21..=22 => Cmd::Talk(npc),
        23 => Cmd::Gift(npc),
        24 => Cmd::Craft(r.pick(super::craft::RECIPES).out),
        25 => Cmd::Gather {
            spot: r.int(0, 400) as u32,
            habitat: *r.pick(&[Habitat::Meadow, Habitat::Forest, Habitat::Autumn, Habitat::Coast, Habitat::Lake, Habitat::Mountain, Habitat::Moor, Habitat::Blossom]),
            node: *r.pick(&[Node::Forage, Node::Log, Node::Rock, Node::Ore]),
        },
        26 => {
            let lifts = g.mine.lift_floors();
            Cmd::EnterMine(*r.pick(&lifts))
        }
        27 => Cmd::Descend,
        28 => Cmd::LeaveMine,
        29 => Cmd::MineRock(r.int(0, 60) as u32),
        30 => Cmd::Swing(r.next_u32() as u64 | (r.next_u32() as u64) << 32),
        31 => Cmd::Bite(r.int(0, 12) as u32),
        32 => Cmd::JoinFestival(npc),
        33 => Cmd::ChooseTalent(*r.pick(&Talent::ALL)),
        34 => *r.pick(&[Cmd::Build(House::Coop), Cmd::Build(House::Barn), Cmd::Enlarge(House::Coop), Cmd::Enlarge(House::Barn)]),
        35 => Cmd::BuyAnimal(*r.pick(&Kind::ALL)),
        36 => {
            let i = r.int(0, 8) as u32;
            *r.pick(&[Cmd::Pet(i), Cmd::Collect(i), Cmd::FillFeeder])
        }
        37 => {
            let tool = *r.pick(&super::shop::UPGRADABLE);
            let ore = *r.pick(&[Item::CopperOre, Item::IronOre, Item::GoldOre]);
            *r.pick(&[Cmd::Upgrade(tool), Cmd::Smelt(ore)])
        }
        38 => *r.pick(&[Cmd::EnterHouse, Cmd::LeaveHouse, Cmd::UpgradeHome, Cmd::BuildGreenhouse]),
        39 => {
            let c = (r.int(-2, 12), r.int(-2, 12));
            *r.pick(&[Cmd::PlaceFurniture(c), Cmd::TakeFurniture(c), Cmd::TurnFurniture(c)])
        }
        40 => *r.pick(&[Cmd::LoadMachine(tile), Cmd::EmptyMachine(tile)]),
        41 => {
            let index = r.int(0, 30) as usize;
            *r.pick(&[Cmd::ChestPut { tile, slot }, Cmd::ChestTake { tile, index }])
        }
        42 => Cmd::Catch { water: *r.pick(&[Water::Pond, Water::Lake, Water::Sea]), good: r.chance(0.6) },
        43 => Cmd::Decorate { wall: r.chance(0.5), style: r.int(0, 6) as u8 },
        _ => Cmd::Cook(*r.pick(Item::ALL)),
    }
}

/// Take part in today's festival the way a player would: something good in the hand, at the right person.
fn join_today(g: &mut Game, f: Festival) {
    let host = if f == Festival::Lights { g.wichtel() } else { f.host() };
    let Some(i) = g.inv.slots.iter().position(|s| s.is_some_and(|s| matches!(s.item.cat(), Cat::Crop | Cat::Fish | Cat::Forage))) else {
        g.inv.slots[9] = Some(Stack::new(Item::Turnip, 1));
        return join_today(g, f);
    };
    g.selected = i;
    let before = g.stats.festivals;
    g.clock = g.clock.max(10 * 60);
    if f == Festival::Market {
        return;
    }
    g.apply(Cmd::JoinFestival(host)).unwrap_or_else(|e| panic!("day {}: {f:?} at {host:?}: {}", g.day, e.0));
    assert_eq!(g.stats.festivals, before + 1);
}

/// Put this thing into the hand (from anywhere in the backpack); false if there is none.
fn hold(g: &mut Game, it: Item) -> bool {
    let Some(i) = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == it)) else { return false };
    if i >= super::HOTBAR {
        g.apply(Cmd::Swap(i, 9)).expect("swap into the hotbar");
        g.apply(Cmd::Select(9)).expect("select");
    } else {
        g.apply(Cmd::Select(i)).expect("select");
    }
    true
}

/// The morning on the field: harvest, till, sow what the season has, water.
fn farm_work(g: &mut Game, field: &[Tile]) {
    for &t in field {
        let _ = g.apply(Cmd::Harvest(t));
    }
    if hold(g, Item::Hoe) {
        for &t in field {
            let _ = g.apply(Cmd::UseOn(t));
        }
    }
    let seeds: Vec<Item> = g.inv.slots.iter().flatten().map(|s| s.item).filter(|i| i.cat() == Cat::Seed).collect();
    for it in seeds {
        if hold(g, it) {
            for &t in field {
                let _ = g.apply(Cmd::UseOn(t));
            }
        }
    }
    if hold(g, Item::WateringCan) {
        for &t in field {
            if g.water == 0 {
                g.apply(Cmd::Refill).expect("refill");
            }
            let _ = g.apply(Cmd::UseOn(t));
        }
    }
}

/// An afternoon in the mine: down as deep as the lift goes, fight, mine, further down.
fn mine_trip(g: &mut Game) {
    let deepest = *g.mine.lift_floors().iter().max().expect("a lift floor");
    g.inv.add(Stack::new(Item::BakedPotato, 6));
    if g.apply(Cmd::EnterMine(deepest)).is_err() {
        return;
    }
    for _ in 0..8 {
        let level = g.mine.floor;
        // (tired: eat what there is)
        while g.energy < 40.0 && hold(g, Item::BakedPotato) {
            g.apply(Cmd::Eat).expect("eat");
        }
        hold(g, Item::Sword);
        for k in 0..40 {
            let Some(f) = g.floor() else { return };
            if (0..f.foes.len() as u32).all(|i| g.foe_hp(i) <= 0.0) {
                break;
            }
            let _ = g.apply(Cmd::Swing(u64::MAX));
            if k % 4 == 0 && !f.foes.is_empty() {
                let _ = g.apply(Cmd::Bite(0));
            }
            if g.mine.floor == 0 {
                return; // (knocked out)
            }
        }
        if hold(g, Item::Pickaxe) {
            let rocks = g.floor().map_or(0, |f| f.rocks.len()).min(8);
            for i in 0..rocks as u32 {
                if let Err(e) = g.apply(Cmd::MineRock(i))
                    && std::env::var("YEAR_DEBUG").is_ok()
                {
                    eprintln!("rock {i} on {}: {}", g.mine.floor, e.0);
                }
            }
        }
        if let Err(e) = g.apply(Cmd::Descend) {
            if std::env::var("YEAR_DEBUG").is_ok() {
                eprintln!("descend from {}: {}", g.mine.floor, e.0);
            }
            break;
        }
        if g.mine.floor == level {
            break;
        }
    }
    let _ = g.apply(Cmd::LeaveMine);
}

/// How many of each thing there are: in the backpack, the chests and the shipping bin.
fn things(g: &Game) -> std::collections::BTreeMap<Item, u64> {
    let mut m = std::collections::BTreeMap::new();
    let all = g.inv.slots.iter().flatten().chain(g.farm.chests.values().flatten().flatten()).chain(g.bin.iter());
    for st in all {
        *m.entry(st.item).or_insert(0) += st.count as u64;
    }
    m
}

/// One step of the restless player, with everything that must hold after it.
fn step(g: &mut Game, c: Cmd, earned: &mut u64, slots: usize) {
    let day = g.day;
    // (moving things about, into chests or the bin and back, never makes or loses any)
    let moves = matches!(c, Cmd::Swap(..) | Cmd::Select(_) | Cmd::ChestPut { .. } | Cmd::ChestTake { .. } | Cmd::Ship { .. } | Cmd::Unship);
    let before = moves.then(|| things(g));
    match g.apply(c) {
        Ok(ev) => {
            for e in &ev {
                if let Ev::Note(s) | Ev::Said(_, s) = e {
                    assert!(!s.trim().is_empty(), "day {day}: {c:?} says nothing");
                }
            }
        }
        Err(no) => assert!(!no.0.trim().is_empty(), "day {day}: {c:?} refused without a reason"),
    }
    if let Some(before) = before {
        assert_eq!(things(g), before, "day {day}: {c:?} made or lost things");
    }
    check(g, &format!("day {day}: {c:?}"));
    assert_eq!(g.inv.slots.len(), slots);
    assert!(g.stats.earned >= *earned, "earnings went down after {c:?}");
    *earned = g.stats.earned;
}

/// The night: save, load, and the game must be the same.
fn save_and_load(g: &Game) -> Game {
    let json = serde_json::to_string(g).expect("save");
    let back: Game = serde_json::from_str(&json).expect("load");
    assert_eq!(&back, g, "day {}: a save does not load as it was", g.day);
    let back = crate::save::migrate(back);
    assert_eq!(&back, g, "day {}: loading a morning save changes it", g.day);
    back
}

fn live(seed: u64) -> Game {
    let mut g = Game::new(seed, "Test", "Testhof", (seed % 4) as u8);
    let mut r = Rng::new(seed ^ 0x5EA5_0115);
    let field = field(&g);
    let slots = g.inv.slots.len();
    let mut festivals = 0;
    let mut earned = 0;
    for _ in 0..DAYS {
        // (a little help each week, so the player gets to the later things too)
        if g.day.is_multiple_of(7) {
            g.money += 4000;
            for (it, c) in [(Item::Wood, 60), (Item::Stone, 40), (Item::CopperOre, 10), (Item::IronOre, 6), (Item::Coal, 6), (Item::Hay, 10), (Item::BakedPotato, 12)] {
                g.inv.add(Stack::new(it, c));
            }
        }
        farm_work(&mut g, &field);
        check(&g, "after the field");
        if g.day.is_multiple_of(7) {
            g.inv.add(Stack::new(*r.pick(&[Item::TurnipSeeds, Item::PotatoSeeds, Item::MelonSeeds, Item::PumpkinSeeds]), 12));
        }
        if let Some(f) = g.festival_today() {
            join_today(&mut g, f);
            if f != Festival::Market {
                festivals += 1;
            }
        }
        for n in Npc::ALL {
            let _ = g.apply(Cmd::Talk(n));
        }
        check(&g, "morning");
        if g.day.is_multiple_of(3) {
            let day = g.day;
            mine_trip(&mut g);
            check(&g, &format!("day {day}: after the mine"));
            if g.day != day {
                g = save_and_load(&g);
                continue;
            }
        }
        // (the day goes on: the morning, then the shops are open, then the evening; now and then up until two)
        let late = g.day % 11 == 5;
        for (until, steps) in [(10 * 60, 20), (14 * 60, 35), (19 * 60, 25), (DAY_END, if late { 200 } else { 0 })] {
            let day = g.day;
            for k in 0..steps {
                if g.day != day {
                    break;
                }
                // (now and then, time passes in a bigger step toward the next part of the day)
                let c = if k % 6 == 5 && g.clock < until { Cmd::Tick(((until - g.clock) / 3).max(10)) } else { some_cmd(&g, &mut r, &field) };
                step(&mut g, c, &mut earned, slots);
            }
            if g.day != day {
                break;
            }
            if until < DAY_END && g.clock < until {
                let rest = until - g.clock;
                step(&mut g, Cmd::Tick(rest), &mut earned, slots);
            }
            // (saved and loaded at midday too: up on the island, out of the house)
            if until == 14 * 60 && g.day == day {
                let _ = g.apply(Cmd::LeaveMine);
                g = save_and_load(&g);
            }
        }
        let day = g.day;
        let _ = g.apply(Cmd::LeaveMine);
        let _ = g.apply(Cmd::LeaveHouse);
        if g.day == day {
            g.apply(Cmd::Sleep).unwrap_or_else(|e| panic!("day {day}: cannot sleep: {}", e.0));
        }
        check(&g, "after the night");
        g = save_and_load(&g);
    }
    assert_eq!(g.stats.festivals as usize, festivals);
    g
}

#[test]
fn two_years_of_everything_saved_every_night() {
    for seed in [1u64, 2, 3] {
        let g = live(seed);
        eprintln!(
            "seed {seed}: day {} money {} earned {} festivals {} scenes {} talents {} animals {} deepest {} treasure {} hearts {:?} skills {:?} stats {:?}",
            g.day,
            g.money,
            g.stats.earned,
            g.stats.festivals,
            g.scenes_seen.len(),
            g.talents.len(),
            g.ranch.animals.len(),
            g.mine.deepest,
            g.mine.treasure,
            Npc::ALL.map(|n| g.bond(n).hearts()),
            g.skills,
            g.stats
        );
        assert_eq!(g.year(), 3, "two whole years");
        assert!(g.stats.festivals >= 6, "seed {seed}: festivals {}", g.stats.festivals);
        assert!(g.scenes_seen.len() >= 9, "seed {seed}: scenes {:?}", g.scenes_seen);
        assert!(g.mine.deepest >= 30 && g.stats.harvested > 0 && g.stats.slain > 0, "seed {seed}: the player got around");
        assert!(!g.ranch.animals.is_empty() && g.stats.shipped > 0, "seed {seed}: animals bought, things shipped");
    }
}
