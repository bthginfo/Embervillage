//! Testing the game by playing it: `EMBERVILLAGE_AUTOTEST=<scenario>` starts a new farm from the title, presses the
//! buttons a player would press and writes screenshots (and a short log) to `EMBERVILLAGE_SHOTS`. Desktop only.
//!
//! Scenarios: `farm` (a first day: till, sow, water, the menus, the bin, going to bed, the next morning, dusk and
//! night), `tour` (the island's places, one picture each).
//!
//! `EMBERVILLAGE_TIME_SCALE=0.1` makes the day run ten times as fast.

use crate::game::{Cmd, Game};
use crate::input::{Btn, Controls};
use crate::player::{GameCamera, Player};
use crate::session::PlayerCommand;
use crate::states::{AppState, PlayState};
use crate::ui::OpenPanel;
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use std::io::Write;

/// How much longer (than normal) a game minute takes: below 1 the day runs faster.
pub fn time_scale() -> f32 {
    static SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *SCALE.get_or_init(|| std::env::var("EMBERVILLAGE_TIME_SCALE").ok().and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 0.0).unwrap_or(1.0))
}

#[derive(Resource)]
pub struct AutoTest {
    pub scenario: String,
    pub shots: String,
    /// seconds in the current state
    pub t: f32,
    pub step: usize,
    pub hold: Vec<(Btn, f32)>,
    pub move_axis: Vec2,
    pub log: Vec<String>,
    pub slot: Option<usize>,
    pub last_state: Option<AppState>,
}

fn setup(mut commands: Commands) {
    let Ok(s) = std::env::var("EMBERVILLAGE_AUTOTEST") else { return };
    let shots = std::env::var("EMBERVILLAGE_SHOTS").unwrap_or_else(|_| "/tmp/embervillage-shots".into());
    let _ = std::fs::create_dir_all(&shots);
    info!("AUTOTEST scenario={s} shots={shots}");
    commands.insert_resource(AutoTest { scenario: s, shots, t: 0.0, step: 0, hold: vec![], move_axis: Vec2::ZERO, log: vec![], slot: None, last_state: None });
}

fn inject(mut at: Option<ResMut<AutoTest>>, mut c: ResMut<Controls>, time: Res<Time<Real>>) {
    let Some(at) = at.as_mut() else { return };
    let dt = time.delta_secs();
    if let Some(i) = at.slot.take() {
        c.key_slot = Some(i);
    }
    if at.move_axis != Vec2::ZERO {
        c.move_axis = at.move_axis;
    }
    for (b, t) in at.hold.clone() {
        if t >= 0.1199 {
            c.tap(b);
            use crate::input::Nav;
            let nav = match b {
                Btn::Up => Some(Nav::Up),
                Btn::Down => Some(Nav::Down),
                Btn::Left => Some(Nav::Left),
                Btn::Right => Some(Nav::Right),
                _ => None,
            };
            if nav.is_some() {
                c.nav = nav;
            }
        } else {
            c.force(b);
        }
    }
    at.hold.retain_mut(|(_, t)| {
        *t -= dt;
        *t > 0.0
    });
}

pub fn shot(commands: &mut Commands, at: &mut AutoTest, name: &str) {
    let path = format!("{}/{}.png", at.shots, name);
    at.log.push(format!("shot {name}"));
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
}

fn press(at: &mut AutoTest, b: Btn) {
    at.hold.push((b, 0.12));
}

/// A step of a scenario while playing: at this many seconds after the last step, do this.
enum Do {
    Shot(&'static str),
    Press(Btn),
    /// keep a button down this long
    Hold(Btn, f32),
    Slot(usize),
    Walk(Vec2, f32),
    Cmd(Cmd),
    Panel(OpenPanel, PlayState),
    Clock(u32),
    Teleport(Vec2, f32),
    /// stand before this villager, facing them
    Meet(crate::game::village::Npc),
    /// stand before the nearest wild place of this kind, facing it
    Wild(crate::game::wild::Node),
    /// change the game directly (to set up a test)
    Edit(fn(&mut Game)),
    /// in the mine: stand before the nearest rock (or creature, if true), facing it
    Cave(bool),
    /// stand before the nearest farm animal
    Animal,
    Log,
    /// a check on the game, written to the log as ok or FAIL
    Expect(&'static str, fn(&Game) -> bool),
    /// a check that the mine shows the creatures the game has (alive ones)
    ShownFoes,
    /// a check that a heart scene in the talk was read to its last line
    SceneRead,
    Quit,
}

fn check_line(at: &mut AutoTest, name: &str, ok: bool, detail: String) {
    let line = format!("CHECK {name}: {} {detail}", if ok { "ok" } else { "FAIL" });
    info!("AUTOTEST {line}");
    at.log.push(line);
}

fn setup_rich(g: &mut Game) {
    use crate::game::items::{Item, Stack};
    use crate::game::skills::{Skill, LEVEL_XP};
    g.money = 40_000;
    g.skills.xp[Skill::Mining.idx()] = LEVEL_XP[4];
    for (it, n) in [(Item::Wood, 400), (Item::Stone, 200), (Item::CopperOre, 10), (Item::Coal, 3), (Item::Hay, 20)] {
        let left = g.inv.add(Stack::new(it, n));
        let _ = left;
    }
}

/// The first day's three steps done, as a player would (the hoe, the seeds, the can).
fn first_day_done(g: &mut Game) {
    let tiles: Vec<_> = (40..90).flat_map(|x| (2..30).map(move |y| (x, y))).filter(|t| g.farm.tillable(*t) && !g.farm.soil.contains_key(t)).take(3).collect();
    for sel in [0, 5, 1] {
        g.selected = sel;
        for t in &tiles {
            let _ = g.apply(Cmd::UseOn(*t));
        }
    }
}

/// The tale at its last step, with everything the lighthouse needs in the backpack, at night.
fn beacon_ready(g: &mut Game) {
    use crate::game::items::Stack;
    g.quests.story = crate::game::quests::STORY.len() - 1;
    g.quests.story_ready = false;
    for (it, n) in crate::game::story::BEACON_NEEDS {
        g.inv.add(Stack::new(it, n));
    }
    g.clock = 21 * 60;
}

/// A stone on every free tile of the field before the house.
fn stones_all_around(g: &mut Game) {
    for x in 40..90 {
        for y in 2..30 {
            let t = (x, y);
            if g.farm.tillable(t) && !g.farm.soil.contains_key(&t) && !g.farm.objs.contains_key(&t) {
                g.farm.objs.insert(t, crate::game::farm::Obj::Stone);
            }
        }
    }
}

fn select_sword(g: &mut Game) {
    if let Some(i) = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == crate::game::items::Item::Sword))
        && i < crate::game::HOTBAR {
            g.selected = i;
        }
}

fn setup_home(g: &mut Game) {
    use crate::game::items::{Item, Stack};
    g.money = 60_000;
    for (it, n) in [(Item::Wood, 700), (Item::Stone, 300), (Item::CopperBar, 10), (Item::Chair, 1), (Item::Egg, 2), (Item::Milk, 2), (Item::Potato, 1)] {
        let _ = g.inv.add(Stack::new(it, n));
    }
    if let Some(i) = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::Chair)) {
        g.inv.slots.swap(i, 6);
        g.selected = 6;
    }
}

fn furnish(g: &mut Game) {
    use crate::game::items::Item;
    for (c, it, r) in [((1, 2), Item::Table, 0), ((2, 2), Item::Stool, 0), ((2, 0), Item::Shelf, 0), ((3, 0), Item::Candles, 0), ((4, 0), Item::BannerBlue, 0), ((5, 0), Item::PottedPlant, 0), ((5, 3), Item::Barrel, 0), ((0, 3), Item::Trunk, 1)] {
        g.home.furniture.entry(c).or_insert((it, r));
    }
}

/// Tiles a little east of the house door, where the "work" scenario sets down a chest and a jar.
fn work_tiles() -> ((i32, i32), (i32, i32)) {
    let t = crate::world::layout::tile_at(crate::world::layout::HOUSE_DOOR + Vec2::new(6.0, 4.0)).expect("farm tile");
    ((t.x, t.y), (t.x + 2, t.y))
}

fn setup_work(g: &mut Game) {
    use crate::game::farm::Obj;
    use crate::game::items::{Item, Stack};
    let (chest, jar) = work_tiles();
    for t in [chest, jar] {
        g.farm.soil.remove(&t);
    }
    g.farm.objs.insert(chest, Obj::Placed(Item::Chest));
    g.farm.objs.insert(jar, Obj::Placed(Item::PreservesJar));
    g.farm.chests.insert(chest, vec![Some(Stack::new(Item::Stone, 30)), Some(Stack::new(Item::Wood, 12)), Some(Stack::new(Item::Turnip, 5))]);
    for (it, n) in [(Item::Strawberry, 3), (Item::FishingRod, 1)] {
        let _ = g.inv.add(Stack::new(it, n));
    }
    if let Some(i) = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::Strawberry)) {
        g.selected = i;
    }
}

fn befriend_kuno(g: &mut Game) {
    use crate::game::items::{Item, Stack};
    let b = g.bonds.entry(crate::game::village::Npc::Kuno).or_default();
    b.met = true;
    b.points = 3 * crate::game::village::HEART;
    let _ = g.inv.add(Stack::new(Item::Trout, 2));
}

/// A few pages of the collection book filled (the third one known, so both kinds of page show).
fn fill_book(g: &mut Game) {
    let pages = crate::game::book::pages();
    g.seen.insert(pages[3]);
    g.seen.insert(pages[0]);
}

/// Kuno a talk short of three hearts: talking to him brings his first wish.
fn almost_kuno(g: &mut Game) {
    befriend_kuno(g);
    g.bonds.entry(crate::game::village::Npc::Kuno).or_default().points -= 5;
}

fn finish_work(g: &mut Game) {
    for w in g.farm.work.values_mut() {
        w.ready = 0;
    }
}

fn select_rod(g: &mut Game) {
    use crate::game::items::Item;
    if let Some(i) = g.inv.slots.iter().position(|s| s.is_some_and(|s| s.item == Item::FishingRod)) {
        g.selected = i;
    }
}

/// The summer festival day: everyone met, Hanne at four hearts, a melon in hand, the mine open to the bottom.
fn summer_fest(g: &mut Game) {
    use crate::game::festival::Festival;
    use crate::game::items::{Item, Stack};
    use crate::game::village::Npc;
    g.day = Festival::Summer.season() as u32 * crate::game::DAYS_PER_SEASON + Festival::Summer.day() - 1;
    g.weather = crate::game::Weather::Sun;
    for n in Npc::ALL {
        g.bonds.entry(n).or_default().met = true;
    }
    g.bonds.entry(Npc::Hanne).or_default().points = 4 * crate::game::village::HEART;
    g.inv.slots[8] = Some(Stack::new(Item::Melon, 1));
    g.inv.slots[9] = Some(Stack::new(Item::Sword, 1));
    g.selected = 8;
    g.tools.sword = 4;
    g.mine.deepest = 50;
    g.energy = g.max_energy;
}

fn hold_sword(g: &mut Game) {
    g.selected = 9;
}

fn weaken_guardian(g: &mut Game) {
    g.mine.foe_dmg.insert(0, 699.0);
}

fn deep(g: &mut Game) {
    g.mine.deepest = 12;
}

fn plan(name: &str) -> Vec<(f32, Do)> {
    use Do::*;
    match name {
        "look" => vec![
            (1.0, Press(Btn::Start)),
            (0.6, Press(Btn::LB)),
            (1.0, Shot("k01_game_tab")),
            (0.4, Press(Btn::Down)),
            (0.4, Press(Btn::A)),
            (1.0, Shot("k02_look_changed")),
            (0.3, Press(Btn::B)),
            (0.3, Log),
            (0.5, Quit),
        ],
        // held buttons and the tool that comes to hand by itself
        "flow" => vec![
            (1.0, Slot(0)),
            (0.5, Hold(Btn::X, 7.0)),
            (0.1, Walk(Vec2::new(0.0, -0.45), 7.0)),
            (8.0, Shot("f01_row_hoed")),
            (0.3, Expect("a held hoe works on, tile after tile", |g| g.farm.soil.len() >= 3)),
            (0.3, Edit(stones_all_around)),
            (0.5, Slot(0)),
            (0.5, Hold(Btn::X, 6.0)),
            (0.1, Walk(Vec2::new(0.6, 0.0), 6.0)),
            (7.0, Shot("f02_stones_broken")),
            (0.3, Expect("the pickaxe came to hand for the stones", |g| g.in_hand().is_some_and(|s| s.item == crate::game::items::Item::Pickaxe))),
            (0.3, Expect("stones were broken", |g| g.inv.count(crate::game::items::Item::Stone) >= 2)),
            (0.3, Log),
            (0.5, Quit),
        ],
        "story" => {
            use crate::world::layout::LIGHTHOUSE;
            vec![
                (1.0, Shot("s01_intro")),
                (7.0, Shot("s02_first_goal")),
                (0.5, Slot(0)),
                (0.5, Press(Btn::X)),
                (1.5, Shot("s03_one_of_three")),
                (0.3, Edit(first_day_done)),
                (1.5, Shot("s04_to_the_village")),
                (0.3, Expect("the first day's steps are done", |g| g.guide as usize == crate::game::story::GUIDE.len())),
                (0.3, Teleport(LIGHTHOUSE + Vec2::new(0.0, -16.0), std::f32::consts::PI)),
                (4.0, Shot("s05_tower_dark")),
                (0.3, Edit(|g| g.quests.story = 10)),
                (2.5, Shot("s06_tower_mended")),
                (0.3, Edit(beacon_ready)),
                (0.3, Teleport(LIGHTHOUSE + Vec2::new(0.0, -4.6), std::f32::consts::PI)),
                (2.5, Shot("s07_at_the_door")),
                (0.3, Press(Btn::A)),
                (1.2, Shot("s08_finale")),
                (8.0, Expect("the Glutlicht burns", |g| g.beacon_lit && g.beacon_stage() == 3)),
                (0.3, Teleport(LIGHTHOUSE + Vec2::new(0.0, -22.0), std::f32::consts::PI)),
                (4.0, Shot("s09_light_at_night")),
                (0.3, Log),
                (0.5, Quit),
            ]
        }
        "tour" => {
            let mut v = vec![(2.0, Shot("t00_farm"))];
            let places: [(&str, Vec2, f32); 12] = [
                ("t01_house", Vec2::new(-214.0, 72.0), 3.1),
                ("t02_fields", Vec2::new(-240.0, 100.0), 0.6),
                ("t03_village", Vec2::new(40.0, 70.0), 3.1),
                ("t04_square", Vec2::new(30.0, 25.0), 0.8),
                ("t05_windmill", Vec2::new(150.0, 150.0), 3.1),
                ("t06_lake", Vec2::new(300.0, -150.0), 0.0),
                ("t07_forest", Vec2::new(-420.0, -100.0), 1.2),
                ("t08_mountain", Vec2::new(60.0, -330.0), 0.0),
                ("t09_coast", Vec2::new(-60.0, 760.0), 3.1),
                ("t10_blossom", Vec2::new(420.0, 380.0), 2.0),
                ("t11_frost", Vec2::new(-150.0, -700.0), 0.0),
                ("t12_moor", Vec2::new(-650.0, 300.0), 1.0),
            ];
            for (n, p, yaw) in places {
                v.push((1.0, Teleport(p, yaw)));
                v.push((3.5, Shot(n)));
            }
            v.push((1.0, Quit));
            v
        }
        "village" => {
            use crate::game::village::Npc;
            use crate::game::wild::Node;
            vec![
                (2.0, Clock(10 * 60)),
                (0.5, Meet(Npc::Hanne)),
                (3.0, Shot("v01_hanne")),
                (0.3, Press(Btn::A)),
                (1.5, Shot("v02_talk")),
                (0.3, Press(Btn::A)),
                (1.5, Shot("v03_shop")),
                (0.3, Press(Btn::A)),
                (1.0, Press(Btn::RB)),
                (1.0, Shot("v04_sell")),
                (0.3, Press(Btn::B)),
                (0.8, Press(Btn::B)),
                (0.8, Meet(Npc::Albrecht)),
                (2.5, Shot("v05_albrecht")),
                (0.3, Press(Btn::A)),
                (1.0, Press(Btn::A)),
                (1.5, Shot("v06_handin")),
                (0.3, Press(Btn::B)),
                (0.5, Teleport(crate::npcview::BOARD_POS + Vec2::new(0.0, 1.6), 0.0)),
                (0.1, Cmd(crate::game::Cmd::Select(0))),
                (2.0, Shot("v07_square")),
                (0.3, Panel(OpenPanel::Board, PlayState::Dialogue)),
                (1.0, Press(Btn::A)),
                (1.5, Shot("v08_board")),
                (0.3, Press(Btn::B)),
                (0.5, Cmd(crate::game::Cmd::Pick(crate::game::items::Item::Wood, 60))),
                (0.3, Press(Btn::Start)),
                (0.8, Press(Btn::RB)),
                (1.0, Press(Btn::A)),
                (1.2, Shot("v09_craft")),
                (0.3, Press(Btn::RB)),
                (1.2, Shot("v10_journal")),
                (0.3, Press(Btn::B)),
                (0.5, Teleport(Vec2::new(-420.0, -100.0), 1.2)),
                (3.0, Wild(Node::Log)),
                (0.5, Slot(2)),
                (1.5, Shot("v11_log")),
                (0.3, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (1.0, Shot("v12_log_done")),
                (0.3, Wild(Node::Forage)),
                (1.5, Shot("v13_forage")),
                (0.3, Press(Btn::A)),
                (1.0, Shot("v14_picked")),
                (0.3, Teleport(Vec2::new(60.0, -330.0), 0.0)),
                (3.0, Wild(Node::Rock)),
                (0.3, Slot(3)),
                (1.5, Shot("v15_rock")),
                (0.3, Log),
                (0.5, Quit),
            ]
        }
        "home" => {
            use crate::game::shop::ShopId;
            use crate::game::Cmd as C;
            let door = crate::world::layout::HOUSE_DOOR;
            vec![
                (2.0, Clock(10 * 60)),
                (0.3, Edit(setup_home)),
                (0.3, Teleport(door + Vec2::new(0.0, 3.0), 0.0)),
                (3.0, Shot("h01_door")),
                (0.3, Cmd(C::EnterHouse)),
                (4.0, Shot("h02_inside")),
                (0.3, Press(Btn::X)),
                (1.0, Press(Btn::Y)),
                (1.0, Shot("h03_chair")),
                (0.3, Edit(furnish)),
                (3.0, Shot("h04_furnished")),
                (0.3, Panel(OpenPanel::Shop(ShopId::Carpenter), PlayState::Shop)),
                (1.0, Press(Btn::LB)),
                (1.2, Shot("h05_carpenter")),
                (0.3, Press(Btn::A)),
                (1.0, Panel(OpenPanel::None, PlayState::World)),
                (3.0, Shot("h06_bigger")),
                (0.3, Panel(OpenPanel::Cook, PlayState::Dialogue)),
                (1.2, Shot("h07_cook")),
                (0.3, Press(Btn::A)),
                (1.0, Shot("h08_cooked")),
                (0.3, Panel(OpenPanel::None, PlayState::World)),
                (0.5, Cmd(C::LeaveHouse)),
                (3.0, Shot("h09_out")),
                (0.3, Cmd(C::BuildGreenhouse)),
                (0.5, Teleport(crate::world::layout::GREENHOUSE_POS + Vec2::new(3.0, 16.0), 0.2)),
                (4.0, Shot("h10_greenhouse")),
                (0.3, Teleport(crate::world::layout::GREENHOUSE_POS + Vec2::new(0.0, 1.0), 0.0)),
                (3.0, Shot("h11_in_greenhouse")),
                (0.5, Log),
                (0.5, Quit),
            ]
        }
        "friends" => {
            use crate::game::village::Npc;
            vec![
                (2.0, Clock(10 * 60)),
                (0.3, Edit(almost_kuno)),
                (0.5, Meet(Npc::Kuno)),
                (2.5, Shot("f01_kuno")),
                (0.3, Press(Btn::A)),
                (0.8, Shot("f02_banner")),
                (1.5, Shot("f03_talk")),
                (0.3, Press(Btn::Up)),
                (0.3, Press(Btn::Up)),
                (0.3, Press(Btn::A)),
                (1.5, Shot("f04_favor")),
                (0.3, Press(Btn::B)),
                (0.5, Edit(fill_book)),
                (0.5, Press(Btn::Select)),
                (0.4, Press(Btn::RB)),
                (0.3, Press(Btn::Right)),
                (0.3, Press(Btn::Right)),
                (1.5, Shot("f05_book")),
                (0.3, Press(Btn::Right)),
                (1.5, Shot("f06_book_known")),
                (0.4, Press(Btn::LB)),
                (0.4, Press(Btn::LB)),
                (1.5, Shot("f07_journal")),
                (0.5, Log),
                (0.5, Quit),
            ]
        }
        "fest" => {
            use crate::game::village::Npc;
            use crate::game::Cmd as C;
            use crate::world::layout::SQUARE;
            vec![
                (2.0, Clock(10 * 60)),
                (0.3, Edit(summer_fest)),
                (0.5, Teleport(SQUARE + Vec2::new(0.0, 19.0), 0.0)),
                (4.0, Shot("g01_square")),
                (0.1, Expect("the summer festival is on", |g| g.festival_now() == Some(crate::game::festival::Festival::Summer))),
                (0.3, Meet(Npc::Ole)),
                (0.5, Press(Btn::A)),
                (1.5, Shot("g02_talk")),
                (0.3, Press(Btn::A)),
                (1.5, Shot("g03_pot")),
                (0.1, Expect("took part in the festival", |g| g.joined_festival() && !g.inv.has(crate::game::items::Item::Melon, 1))),
                (0.3, Press(Btn::B)),
                (0.5, Meet(Npc::Hanne)),
                (0.5, Press(Btn::A)),
                (1.5, Shot("g04_scene")),
                // (B goes on with a scene: it is never lost)
                (0.3, Press(Btn::B)),
                (1.0, Shot("g05_scene2")),
                (0.3, Press(Btn::B)),
                (0.3, Press(Btn::B)),
                (0.5, Shot("g05b_scene_end")),
                (0.1, SceneRead),
                (0.3, Press(Btn::B)),
                (0.1, Expect("Hanne's scene was played", |g| g.scenes_seen.iter().any(|s| s == "hanne4"))),
                (0.3, Log),
                (0.5, Clock(20 * 60 + 30)),
                (0.5, Teleport(SQUARE + Vec2::new(0.0, 19.0), 0.0)),
                (4.0, Shot("g06_evening")),
                (0.3, Clock(11 * 60)),
                (0.3, Cmd(C::EnterMine(50))),
                (4.0, Edit(hold_sword)),
                (0.5, Shot("g07_arrival")),
                (0.3, Log),
                (0.3, Edit(weaken_guardian)),
                (0.3, Cave(true)),
                (1.0, Shot("g08_guardian")),
                (0.1, ShownFoes),
                (0.1, Expect("the guardian and its chest are there", |g| g.floor().is_some_and(|f| f.cache.is_some() && f.foes.len() == 1))),
                (0.3, Press(Btn::X)),
                (1.5, Shot("g09_cache")),
                (0.1, Expect("the cache is open", |g| g.mine.treasure && g.inv.has(crate::game::items::Item::EmberBar, 3))),
                (0.1, ShownFoes),
                (0.5, Log),
                (0.5, Quit),
            ]
        }
        "guard" => {
            use crate::game::Cmd as C;
            vec![
                (2.0, Clock(11 * 60)),
                (0.3, Edit(summer_fest)),
                (0.3, Cmd(C::EnterMine(50))),
                (4.0, Edit(hold_sword)),
                (0.3, Edit(weaken_guardian)),
                (0.3, Cave(true)),
                (1.0, Shot("k01_guardian_and_chest")),
                (0.1, ShownFoes),
                (0.3, Log),
                (0.3, Press(Btn::X)),
                (1.5, Shot("k02_won")),
                (0.1, Expect("the cache is open", |g| g.mine.treasure)),
                (0.1, ShownFoes),
                (0.5, Log),
                (0.5, Quit),
            ]
        }
        "work" => {
            use crate::world::layout::{tile_center, FARM_POND};
            let (chest, jar) = work_tiles();
            let c = tile_center(IVec2::new(chest.0, chest.1));
            let j = tile_center(IVec2::new(jar.0, jar.1));
            vec![
                (2.0, Clock(9 * 60)),
                (0.3, Edit(setup_work)),
                (0.3, Teleport(j + Vec2::new(0.0, 1.3), 0.0)),
                (3.0, Shot("w01_jar")),
                (0.3, Press(Btn::A)),
                (1.5, Shot("w02_loaded")),
                (0.3, Edit(finish_work)),
                (2.0, Shot("w03_ready")),
                (0.3, Teleport(c + Vec2::new(0.0, 1.3), 0.0)),
                (2.0, Shot("w04_chest")),
                (0.3, Press(Btn::A)),
                (1.5, Shot("w05_chest_panel")),
                (0.3, Press(Btn::A)),
                (1.0, Shot("w06_took")),
                (0.3, Panel(OpenPanel::None, PlayState::World)),
                (0.3, Edit(select_rod)),
                (0.3, Teleport(FARM_POND.0 + Vec2::new(0.0, FARM_POND.1 + 2.0), 0.0)),
                (3.0, Shot("w07_pond")),
                (0.3, Press(Btn::X)),
                (1.0, Shot("w08_cast")),
                (7.0, Shot("w09_bite")),
                (0.1, Press(Btn::A)),
                (1.5, Shot("w10_catch")),
                (0.3, Edit(befriend_kuno)),
                (0.3, Press(Btn::Select)),
                (1.5, Shot("w11_map")),
                (0.4, Press(Btn::RB)),
                (1.5, Shot("w12_book")),
                (0.4, Press(Btn::LB)),
                (0.4, Press(Btn::LB)),
                (1.5, Shot("w13_journal")),
                (0.5, Log),
                (0.5, Quit),
            ]
        }
        "mine" => {
            use crate::game::animals::{House, Kind};
            use crate::game::shop::ShopId;
            use crate::game::Cmd as C;
            vec![
                (2.0, Clock(10 * 60)),
                (0.3, Edit(setup_rich)),
                (0.5, Panel(OpenPanel::Lift, PlayState::Dialogue)),
                (1.5, Shot("m01_lift")),
                (0.3, Press(Btn::A)),
                (4.0, Shot("m02_floor1")),
                (0.3, Cave(false)),
                (0.3, Slot(3)),
                (1.5, Shot("m03_rock")),
                (0.3, Press(Btn::X)),
                (0.8, Press(Btn::X)),
                (0.8, Press(Btn::X)),
                (0.8, Press(Btn::X)),
                (1.0, Shot("m04_rock_done")),
                (0.3, Edit(select_sword)),
                (0.3, Cave(true)),
                (1.5, Shot("m05_foe")),
                (0.1, ShownFoes),
                (0.3, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (0.7, Press(Btn::X)),
                (0.8, Shot("m06_fight")),
                (0.3, Edit(deep)),
                (0.3, Cmd(C::LeaveMine)),
                (1.0, Cmd(C::EnterMine(10))),
                (4.0, Shot("m07_floor10")),
                (0.3, Cmd(C::LeaveMine)),
                (3.0, Shot("m08_out")),
                (0.3, Cmd(C::Build(House::Coop))),
                (0.3, Cmd(C::Build(House::Barn))),
                (0.3, Cmd(C::BuyAnimal(Kind::Hen))),
                (0.3, Cmd(C::BuyAnimal(Kind::Hen))),
                (0.3, Cmd(C::BuyAnimal(Kind::Cow))),
                (0.3, Cmd(C::BuyAnimal(Kind::Sheep))),
                (0.5, Teleport(Vec2::new(-184.0, 100.0), 3.0)),
                (5.0, Shot("m09_ranch")),
                (0.5, Animal),
                (1.5, Shot("m10_animal")),
                (0.3, Press(Btn::A)),
                (1.0, Shot("m11_petted")),
                (0.3, Panel(OpenPanel::Shop(ShopId::Ranch), PlayState::Shop)),
                (1.0, Press(Btn::LB)),
                (1.2, Shot("m12_ranch_tab")),
                (0.3, Panel(OpenPanel::Shop(ShopId::Smithy), PlayState::Shop)),
                (1.0, Press(Btn::LB)),
                (1.2, Shot("m13_smithy")),
                (0.3, Press(Btn::Down)),
                (0.3, Press(Btn::A)),
                (1.2, Shot("m14_smelted")),
                (0.3, Panel(OpenPanel::None, PlayState::World)),
                (0.5, Panel(OpenPanel::Menu, PlayState::Menu)),
                (0.8, Press(Btn::RB)),
                (0.4, Press(Btn::RB)),
                (0.4, Press(Btn::RB)),
                (1.2, Shot("m14b_map")),
                (0.4, Press(Btn::RB)),
                (1.2, Shot("m14c_book")),
                (0.4, Press(Btn::RB)),
                (1.2, Shot("m15_talent")),
                (0.3, Press(Btn::A)),
                (1.2, Shot("m16_talent_chosen")),
                (0.3, Press(Btn::B)),
                (0.5, Log),
                (0.5, Quit),
            ]
        }
        _ => vec![
            (2.5, Shot("03_morning")),
            (0.5, Slot(0)),
            (0.5, Press(Btn::X)),
            (1.0, Slot(5)),
            (0.5, Press(Btn::X)),
            (1.0, Slot(1)),
            (0.5, Press(Btn::X)),
            (1.0, Shot("04_planted")),
            (0.5, Log),
            (0.5, Press(Btn::Start)),
            (1.0, Shot("05_backpack")),
            (0.5, Press(Btn::RB)),
            (1.0, Shot("06_skills")),
            (0.5, Press(Btn::B)),
            (0.5, Cmd(crate::game::Cmd::Pick(crate::game::items::Item::Blackberry, 6))),
            (0.3, Panel(OpenPanel::Bin, PlayState::Shop)),
            (1.0, Shot("07_bin")),
            (0.3, Press(Btn::A)),
            (1.0, Shot("07b_bin_after")),
            (0.5, Press(Btn::B)),
            (0.5, Slot(2)),
            (0.3, Walk(Vec2::new(0.0, 1.0), 1.6)),
            (2.0, Shot("08_walk")),
            (0.5, Press(Btn::X)),
            (0.8, Press(Btn::X)),
            (1.0, Shot("09_chop")),
            (0.5, Clock(19 * 60)),
            (2.0, Shot("10_dusk")),
            (0.5, Clock(22 * 60 + 30)),
            (2.0, Shot("11_night")),
            (0.5, Panel(OpenPanel::Sleep, PlayState::Confirm)),
            (1.0, Shot("12_sleep")),
            (0.3, Press(Btn::A)),
            (1.5, Shot("13_report")),
            (3.0, Shot("14_day2")),
            (0.5, Log),
            (0.5, Quit),
        ],
    }
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    at: Option<ResMut<AutoTest>>,
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    mut game: Option<ResMut<Game>>,
    mut cmds: MessageWriter<PlayerCommand>,
    mut open: ResMut<OpenPanel>,
    mut next_play: ResMut<NextState<PlayState>>,
    mut exit: MessageWriter<AppExit>,
    mut player: Query<(&mut Transform, &mut crate::player::Mover), (With<Player>, Without<GameCamera>)>,
    mut cam: Query<&mut GameCamera>,
    terrain: Option<Res<Terrain>>,
    villagers: Query<(&Transform, &crate::npcview::Villager), Without<Player>>,
    wild: Res<crate::wildview::WildShown>,
    (cave, ranch, talk): (Res<crate::below::Shown>, Res<crate::ranchview::RanchShown>, Option<Res<crate::ui::talk::TalkState>>),
    foes: Query<(&Transform, &crate::below::FoeBody), (Without<Player>, Without<GameCamera>)>,
) {
    let Some(mut at) = at else { return };
    let s = *state.get();
    if at.last_state != Some(s) {
        at.last_state = Some(s);
        at.t = 0.0;
        at.step = 0;
        at.log.push(format!("state {s:?}"));
    }
    at.t += time.delta_secs();
    match s {
        AppState::Title => {
            if at.step == 0 && at.t > 2.0 {
                shot(&mut commands, &mut at, "01_title");
                at.step = 1;
            } else if at.step == 1 && at.t > 3.0 {
                press(&mut at, Btn::A);
                at.step = 2;
            }
        }
        AppState::CharCreate => {
            if at.step == 0 && at.t > 1.5 {
                shot(&mut commands, &mut at, "02_create");
                at.step = 1;
            } else if at.step == 1 && at.t > 2.5 {
                press(&mut at, Btn::A);
                at.step = 2;
            }
        }
        AppState::Playing => {
            let p = plan(&at.scenario);
            let Some((wait, what)) = p.get(at.step) else { return };
            if at.t < *wait {
                return;
            }
            at.t = 0.0;
            at.step += 1;
            match what {
                Do::Shot(n) => shot(&mut commands, &mut at, n),
                Do::Press(b) => press(&mut at, *b),
                Do::Hold(b, secs) => at.hold.push((*b, *secs)),
                Do::Slot(i) => at.slot = Some(*i),
                Do::Walk(dir, secs) => {
                    at.move_axis = *dir;
                    let s = *secs;
                    at.hold.push((Btn::L3, s));
                }
                Do::Cmd(cmd) => {
                    cmds.write(PlayerCommand(*cmd));
                }
                Do::Panel(panel, play) => {
                    *open = *panel;
                    next_play.set(*play);
                }
                Do::Clock(m) => {
                    if let Some(g) = game.as_mut() {
                        g.clock = *m;
                    }
                }
                Do::Meet(n) => {
                    if let Some((vt, _)) = villagers.iter().find(|(_, v)| v.npc == *n) {
                        let vp = crate::util::flat(vt.translation);
                        // (from the side of the square, so the camera sees them)
                        let away = (crate::world::layout::SQUARE - vp).normalize_or(Vec2::Y);
                        stand(&mut player, &mut cam, terrain.as_deref(), vp + away * 1.7, vp);
                    }
                }
                Do::Wild(node) => {
                    let pp = player.single().map(|(t, _)| crate::util::flat(t.translation)).unwrap_or_default();
                    let best = wild.spots.values().filter(|(s, _, _)| s.node == *node).min_by(|a, b| a.0.pos.distance(pp).total_cmp(&b.0.pos.distance(pp)));
                    match best {
                        Some((s, _, _)) => {
                            let away = (pp - s.pos).normalize_or(Vec2::Y);
                            stand(&mut player, &mut cam, terrain.as_deref(), s.pos + away * 1.2, s.pos);
                            at.log.push(format!("wild {:?} {:?} at {:?}", s.node, s.habitat, s.pos));
                        }
                        None => at.log.push(format!("no wild {node:?} near {pp:?}")),
                    }
                }
                Do::Edit(f) => {
                    if let Some(g) = game.as_mut() {
                        f(g);
                    }
                }
                Do::Cave(foe) => {
                    let pp = player.single().map(|(t, _)| crate::util::flat(t.translation)).unwrap_or_default();
                    let target = if *foe {
                        foes.iter().filter(|(_, f)| !f.down).map(|(t, _)| crate::util::flat(t.translation)).min_by(|a, b| a.distance(pp).total_cmp(&b.distance(pp)))
                    } else {
                        let broken = game.as_ref().map(|g| g.mine.broken.clone()).unwrap_or_default();
                        cave.floor.as_ref().and_then(|f| {
                            f.rocks.iter().enumerate().filter(|(i, _)| !broken.contains(&(*i as u32))).map(|(_, (c, _))| crate::below::cell_center(*c)).min_by(|a, b| a.distance(pp).total_cmp(&b.distance(pp)))
                        })
                    };
                    if let Some(t) = target {
                        // (a free spot beside it)
                        let spot = (0..16).map(|k| t + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.0) * 1.3).find(|p| crate::below::walkable(*p));
                        if let Some(sp) = spot {
                            stand(&mut player, &mut cam, terrain.as_deref(), sp, t);
                        }
                    }
                }
                Do::Animal => {
                    let pp = player.single().map(|(t, _)| crate::util::flat(t.translation)).unwrap_or_default();
                    if let Some((_, p, _)) = ranch.pos.iter().filter(|(_, _, seen)| *seen).min_by(|a, b| a.1.distance(pp).total_cmp(&b.1.distance(pp))) {
                        let away = (pp - *p).normalize_or(Vec2::Y);
                        stand(&mut player, &mut cam, terrain.as_deref(), *p + away * 1.3, *p);
                    }
                }
                Do::Teleport(pos, yaw) => {
                    if let (Ok((mut tf, mut mv)), Some(t)) = (player.single_mut(), terrain.as_ref()) {
                        tf.translation = Vec3::new(pos.x, ground_height(t, pos.x, pos.y), pos.y);
                        // (the hero faces where the camera looks: yaw 0 is north)
                        let face = Vec2::new(-yaw.sin(), -yaw.cos());
                        tf.rotation = Quat::from_rotation_y(face.x.atan2(face.y));
                        mv.facing = face;
                    }
                    if let Ok(mut cm) = cam.single_mut() {
                        cm.yaw = *yaw;
                        cm.dist = 18.0;
                        cm.pitch = 0.55;
                    }
                }
                Do::Log => {
                    if let Some(g) = game.as_ref() {
                        let crops: Vec<String> = g.farm.soil.iter().filter_map(|(t, s)| s.crop.map(|c| format!("{t:?}:{:?} age {} watered {}", c.id, c.age, s.watered))).collect();
                        let inv: Vec<String> = g.inv.slots.iter().flatten().map(|s| format!("{}x{:?}", s.count, s.item)).collect();
                        let line = format!(
                            "day {} clock {} money {} energy {:.0} hand {:?} crops {:?} bin {:?} inv {:?} story {} ready {} board {:?} bonds {:?} stats {:?} scenes {:?} festival {:?} mine floor {} treasure {} slain {:?} foes {:?}",
                            g.day,
                            g.clock_text(),
                            g.money,
                            g.energy,
                            g.in_hand().map(|s| s.item),
                            crops,
                            g.bin,
                            inv,
                            g.quests.story,
                            g.quests.story_ready,
                            g.quests.board,
                            g.bonds,
                            g.stats,
                            g.scenes_seen,
                            g.festival_joined,
                            g.mine.floor,
                            g.mine.treasure,
                            g.mine.slain,
                            g.floor().map(|f| (f.foes, f.cache))
                        );
                        info!("AUTOTEST {line}");
                        at.log.push(line);
                    }
                }
                Do::Expect(name, f) => {
                    let ok = game.as_ref().is_some_and(|g| f(g));
                    check_line(&mut at, name, ok, String::new());
                }
                Do::SceneRead => {
                    let left = talk.as_ref().map_or(usize::MAX, |t| t.scene.len());
                    check_line(&mut at, "the heart scene was read to its end", left == 0, format!("({left} lines left)"));
                }
                Do::ShownFoes => {
                    let shown = foes.iter().filter(|(_, f)| !f.down).count();
                    let alive = game.as_ref().and_then(|g| g.floor().map(|f| (0..f.foes.len() as u32).filter(|i| g.foe_hp(*i) > 0.0).count())).unwrap_or(0);
                    check_line(&mut at, "creatures shown = creatures in the game", shown == alive, format!("({shown} shown, {alive} in the game)"));
                }
                Do::Quit => {
                    let fails = at.log.iter().filter(|l| l.starts_with("CHECK") && l.contains(": FAIL")).count();
                    let checks = at.log.iter().filter(|l| l.starts_with("CHECK")).count();
                    at.log.push(format!("CHECKS {checks}, FAILED {fails}"));
                    let path = format!("{}/log.txt", at.shots);
                    if let Ok(mut f) = std::fs::File::create(path) {
                        for l in &at.log {
                            let _ = writeln!(f, "{l}");
                        }
                    }
                    exit.write(AppExit::Success);
                }
            }
        }
        _ => {}
    }
    // (walking stops when its time is up)
    if !at.hold.iter().any(|(b, _)| *b == Btn::L3) {
        at.move_axis = Vec2::ZERO;
    }
}

/// Put the player here, looking at that, with the camera behind them.
fn stand(player: &mut Query<(&mut Transform, &mut crate::player::Mover), (With<Player>, Without<GameCamera>)>, cam: &mut Query<&mut GameCamera>, terrain: Option<&Terrain>, at: Vec2, look: Vec2) {
    let f = (look - at).normalize_or(Vec2::Y);
    if let (Ok((mut tf, mut mv)), Some(t)) = (player.single_mut(), terrain) {
        tf.translation = Vec3::new(at.x, ground_height(t, at.x, at.y), at.y);
        tf.rotation = Quat::from_rotation_y(f.x.atan2(f.y));
        mv.facing = f;
        mv.vel = Vec2::ZERO;
    }
    if let Ok(mut cm) = cam.single_mut() {
        // (the camera sits behind the player: opposite their facing)
        cm.yaw = (-f.x).atan2(-f.y);
        cm.dist = 9.0;
        cm.pitch = 0.5;
    }
}

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(PreUpdate, inject.after(crate::input::gather_input).after(crate::touch::touch_input)).add_systems(Update, drive);
    }
}
