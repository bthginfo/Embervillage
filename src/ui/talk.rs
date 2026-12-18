//! Panels in the village: talking with someone (what they say, giving a gift, handing in, their shop), the shop's
//! counter (buy and sell), and the notice board with the villagers' requests and the island's story.

use super::icons::Icons;
use super::menu::{backpack, grid_nav, item_info};
use super::theme::*;
use super::OpenPanel;
use crate::assets::GameAssets;
use crate::game::quests::STORY;
use crate::game::shop::{price, ShopId};
use crate::game::village::{Npc, HEART};
use crate::game::{Cmd, Ev, Game, BACKPACK};
use crate::input::{Btn, Controls, Nav};
use crate::session::{GameEvent, PlayerCommand};
use crate::states::{AppState, PlayState};
use crate::touch::{Tap, TapScope, Tappable};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Opt {
    HandIn,
    Gift,
    Shop(ShopId),
    Story,
    Favor(usize),
    /// take part in today's festival
    Festival,
    /// the next line of a heart scene
    Next,
    Bye,
}

/// The chest's places come first in the chest panel's cursor, then the backpack's.
const CHEST: usize = crate::game::machines::CHEST_SLOTS;

#[derive(Resource, Default)]
pub(crate) struct TalkState {
    line: String,
    choice: usize,
    /// the shop's tab (0 buy, 1 sell) and cursors
    tab: usize,
    buy: usize,
    sell: usize,
    board: usize,
    /// an accepted request the player wants to give back: one more press does it
    give_up: Option<u32>,
    /// the last tap in the shop (tab, place, when): a second tap on the same place acts
    tapped: Option<(usize, usize, f32)>,
    /// the rest of a heart scene, line by line
    pub(crate) scene: std::collections::VecDeque<String>,
    service: usize,
    lift: usize,
    dirty: bool,
}

#[derive(Component)]
struct TalkRoot;

/// A service at a counter (the smith's work, the ranch's houses and animals): what it is, what it costs, whether
/// the player has it all, and the command.
struct Service {
    label: String,
    cost: String,
    ok: bool,
    cmd: Cmd,
}

fn services(game: &Game, shop: ShopId) -> Vec<Service> {
    use crate::game::animals::{House, Kind};
    use crate::game::items::Item;
    use crate::game::shop::{bar_of, upgrade_cost, UPGRADABLE};
    use crate::game::talents::Talent;
    let mut v = Vec::new();
    match shop {
        ShopId::Smithy => {
            for tool in UPGRADABLE {
                if !game.inv.has(tool, 1) {
                    continue;
                }
                let next = game.tools.of(tool) + 1;
                let Some((money, bar)) = upgrade_cost(next) else { continue };
                let money = if game.has_talent(Talent::Feinschliff) { money / 2 } else { money };
                v.push(Service {
                    label: format!("{} → {}", crate::game::tool_full_name(tool, next - 1), crate::game::tool_full_name(tool, next)),
                    cost: format!("{} + 5× {}", super::money(money), bar.name()),
                    ok: game.money >= money && game.inv.has(bar, 5),
                    cmd: Cmd::Upgrade(tool),
                });
            }
            for ore in [Item::CopperOre, Item::IronOre, Item::GoldOre, Item::EmberOre] {
                let bar = bar_of(ore).unwrap_or(ore);
                v.push(Service {
                    label: format!("{} schmelzen", bar.name()),
                    cost: format!("5× {} + 1 Kohle", ore.name()),
                    ok: game.inv.has(ore, 5) && game.inv.has(Item::Coal, 1),
                    cmd: Cmd::Smelt(ore),
                });
            }
        }
        ShopId::Carpenter => {
            use crate::game::home::{FLOORS, WALLS};
            if let Some((m, w, s, h)) = game.home_upgrade_cost() {
                let label = if game.home.level == 0 { "Haus ausbauen: größer, mit Küche" } else { "Haus ausbauen: noch größer" };
                let hw = if h > 0 { format!(" + {h} Hartholz") } else { String::new() };
                v.push(Service {
                    label: label.to_string(),
                    cost: format!("{} + {w} Holz + {s} Stein{hw}", super::money(m)),
                    ok: game.money >= m && game.inv.has(Item::Wood, w) && game.inv.has(Item::Stone, s) && game.inv.has(Item::Hardwood, h),
                    cmd: Cmd::UpgradeHome,
                });
            }
            if !game.farm.greenhouse {
                let (m, w, s, c) = game.greenhouse_cost();
                v.push(Service {
                    label: "Gewächshaus bauen: alles wächst das ganze Jahr".to_string(),
                    cost: format!("{} + {w} Holz + {s} Stein + {c} Kupferbarren", super::money(m)),
                    ok: game.money >= m && game.inv.has(Item::Wood, w) && game.inv.has(Item::Stone, s) && game.inv.has(Item::CopperBar, c),
                    cmd: Cmd::BuildGreenhouse,
                });
            }
            for (i, (name, cost)) in WALLS.iter().enumerate() {
                if game.home.wall as usize != i {
                    v.push(Service { label: format!("Wände: {name}"), cost: super::money(*cost), ok: game.money >= *cost, cmd: Cmd::Decorate { wall: true, style: i as u8 } });
                }
            }
            for (i, (name, cost)) in FLOORS.iter().enumerate() {
                if game.home.floor as usize != i {
                    v.push(Service { label: format!("Boden: {name}"), cost: super::money(*cost), ok: game.money >= *cost, cmd: Cmd::Decorate { wall: false, style: i as u8 } });
                }
            }
        }
        ShopId::Ranch => {
            for h in [House::Coop, House::Barn] {
                if game.ranch.has(h) {
                    continue;
                }
                let (m, w, s) = game.build_cost(h);
                v.push(Service {
                    label: format!("{} bauen", h.name()),
                    cost: format!("{} + {w} Holz + {s} Stein", super::money(m)),
                    ok: game.money >= m && game.inv.has(Item::Wood, w) && game.inv.has(Item::Stone, s),
                    cmd: Cmd::Build(h),
                });
            }
            for k in Kind::ALL {
                let d = k.def();
                if !game.ranch.has(d.house) {
                    continue;
                }
                let n = game.ranch.count_in(d.house);
                v.push(Service {
                    label: format!("{} kaufen ({n}/{} im {})", d.name, game.ranch.room(d.house), d.house.name()),
                    cost: super::money(d.price),
                    ok: game.money >= d.price && n < game.ranch.room(d.house),
                    cmd: Cmd::BuyAnimal(k),
                });
            }
            for h in [House::Coop, House::Barn] {
                if game.ranch.has(h) && !game.ranch.big.contains(&h) {
                    let (m, w, s) = game.enlarge_cost(h);
                    v.push(Service {
                        label: format!("{} vergrößern (Platz für {})", h.name(), h.room() * 2),
                        cost: format!("{} + {w} Holz + {s} Stein", super::money(m)),
                        ok: game.money >= m && game.inv.has(Item::Wood, w) && game.inv.has(Item::Stone, s),
                        cmd: Cmd::Enlarge(h),
                    });
                }
            }
            if !game.ranch.animals.is_empty() {
                let hay = game.inv.count(Item::Hay);
                v.push(Service {
                    label: format!("Heu in die Raufe (Vorrat {})", game.ranch.hay),
                    cost: format!("{hay} Heu im Rucksack"),
                    ok: hay > 0,
                    cmd: Cmd::FillFeeder,
                });
            }
        }
        _ => {}
    }
    v
}

/// What can be cooked: every recipe, whether it is known and everything is there.
fn cook_list(game: &Game) -> Vec<Service> {
    crate::game::home::COOKING
        .iter()
        .map(|r| {
            let known = r.known(game);
            let needs: Vec<String> = r.needs.iter().map(|(i, n)| format!("{n}× {}", i.name())).collect();
            Service {
                label: match (known, r.learn) {
                    (false, Some((s, l))) => format!("{} (ab {} Stufe {l})", r.out.name(), s.name()),
                    _ => r.out.name().to_string(),
                },
                cost: needs.join(", "),
                ok: known && r.needs.iter().all(|(i, n)| game.inv.has(*i, *n)),
                cmd: Cmd::Cook(r.out),
            }
        })
        .collect()
}

fn tab_names(shop: ShopId) -> &'static [&'static str] {
    match shop {
        ShopId::Smithy => &["Kaufen", "Verkaufen", "Schmiede"],
        ShopId::Ranch => &["Kaufen", "Verkaufen", "Tiere & Ställe"],
        ShopId::Carpenter => &["Kaufen", "Verkaufen", "Haus & Hof"],
        ShopId::Market => &["Kaufen"],
        _ => &["Kaufen", "Verkaufen"],
    }
}

fn options(game: &Game, n: Npc, scene: bool) -> Vec<(Opt, String)> {
    if scene {
        return vec![(Opt::Next, "Weiter".to_string())];
    }
    let mut v = Vec::new();
    // (a festival: the market stand, or taking part)
    if let Some(f) = game.festival_now() {
        use crate::game::festival::Festival;
        if f == Festival::Market && n == f.host() {
            v.push((Opt::Shop(ShopId::Market), f.action().to_string()));
        } else if f != Festival::Market && !game.joined_festival() && n == (if f == Festival::Lights { game.wichtel() } else { f.host() }) {
            v.push((Opt::Festival, f.action().to_string()));
        }
    }
    if game.can_hand_in(n) {
        v.push((Opt::HandIn, "Abgeben".to_string()));
    }
    // (next to taking part in a festival, no gift: the thing in the hand is meant for the festival)
    let festival = !v.is_empty();
    if let Some(st) = game.in_hand().filter(|_| !festival)
        && !st.item.is_tool() && (st.item.sellable() || st.item == crate::game::items::Item::Hay) {
            v.push((Opt::Gift, format!("Schenken: {}", st.item.name())));
        }
    if let Some(s) = ShopId::of(n)
        && game.shop_open(s) {
            v.push((Opt::Shop(s), format!("{} ansehen", s.name())));
        }
    if STORY.get(game.quests.story).is_some_and(|s| s.giver == n) && !game.quests.story_ready {
        v.push((Opt::Story, "Gibt es etwas zu tun?".to_string()));
    }
    // (a friend's own wish, not yet brought)
    if let Some(i) = game.favors_open().into_iter().find(|i| crate::game::friends::FAVORS[*i].giver == n && !game.favor_ready(*i)) {
        v.push((Opt::Favor(i), "Kann ich helfen?".to_string()));
    }
    v.push((Opt::Bye, "Tschüss".to_string()));
    v
}

fn enter(mut ts: ResMut<TalkState>, open: Res<OpenPanel>, game: Res<Game>, mut cmds: MessageWriter<PlayerCommand>) {
    ts.dirty = true;
    ts.choice = 0;
    ts.scene.clear();
    match *open {
        OpenPanel::Talk(n) => {
            ts.line = game.line(n);
            cmds.write(PlayerCommand(Cmd::Talk(n)));
        }
        OpenPanel::Shop(_) => {
            ts.tab = 0;
            ts.buy = 0;
            ts.service = 0;
            ts.sell = game.inv.slots.iter().position(|s| s.is_some_and(|s| s.item.sellable())).unwrap_or(0);
        }
        OpenPanel::Lift | OpenPanel::Cook => {
            ts.lift = 0;
        }
        OpenPanel::Chest(_) => {
            // (start on the backpack's first thing that is no tool)
            ts.sell = CHEST + game.inv.slots.iter().position(|s| s.is_some_and(|s| !s.item.is_tool())).unwrap_or(0);
        }
        _ => {}
    }
}

fn close(open: &mut OpenPanel, next: &mut NextState<PlayState>) {
    *open = OpenPanel::None;
    next.set(PlayState::World);
}

#[allow(clippy::too_many_arguments)]
fn talk_input(
    mut controls: ResMut<Controls>,
    mut ts: ResMut<TalkState>,
    mut taps: MessageReader<Tap>,
    mut events: MessageReader<GameEvent>,
    mut cmds: MessageWriter<PlayerCommand>,
    mut next: ResMut<NextState<PlayState>>,
    mut open: ResMut<OpenPanel>,
    game: Res<Game>,
    time: Res<Time<Real>>,
) {
    let now = time.elapsed_secs();
    if game.is_changed() {
        ts.dirty = true;
    }
    for GameEvent(e) in events.read() {
        match e {
            Ev::Said(_, l) => {
                ts.line = l.clone();
                ts.dirty = true;
            }
            // (a heart scene: its lines one after the other)
            Ev::Scene(i) => {
                let sc = &crate::game::scenes::SCENES[*i];
                let mut lines: std::collections::VecDeque<String> = sc.lines.iter().map(|l| l.to_string()).collect();
                if let Some((it, c)) = sc.gift {
                    lines.push_back(format!("({} schenkt dir {c}× {}.)", sc.npc.name(), it.name()));
                }
                ts.line = lines.pop_front().unwrap_or_default();
                ts.scene = lines;
                ts.choice = 0;
                ts.dirty = true;
            }
            _ => {}
        }
    }
    match *open {
        OpenPanel::Talk(n) => {
            let opts = options(&game, n, !ts.scene.is_empty());
            ts.choice = ts.choice.min(opts.len() - 1);
            for t in taps.read() {
                if t.scope == TapScope::Dialogue {
                    ts.choice = t.index.min(opts.len() - 1);
                    controls.force(Btn::A);
                }
            }
            if controls.back() {
                // (in a heart scene, back goes on with the scene: it is never lost)
                if let Some(l) = ts.scene.pop_front() {
                    ts.line = l;
                    ts.choice = 0;
                    ts.dirty = true;
                    return;
                }
                close(&mut open, &mut next);
                return;
            }
            match controls.take_nav() {
                Some(Nav::Up | Nav::Left) => {
                    ts.choice = (ts.choice + opts.len() - 1) % opts.len();
                    ts.dirty = true;
                }
                Some(Nav::Down | Nav::Right) => {
                    ts.choice = (ts.choice + 1) % opts.len();
                    ts.dirty = true;
                }
                None => {}
            }
            if controls.confirm() {
                match opts[ts.choice].0 {
                    Opt::HandIn => {
                        cmds.write(PlayerCommand(Cmd::HandIn(n)));
                    }
                    Opt::Gift => {
                        cmds.write(PlayerCommand(Cmd::Gift(n)));
                    }
                    Opt::Shop(s) => {
                        *open = OpenPanel::Shop(s);
                        next.set(PlayState::Shop);
                    }
                    Opt::Story => {
                        if let Some(s) = STORY.get(game.quests.story) {
                            ts.line = format!("{}: „{}“", n.name(), s.text);
                        }
                    }
                    Opt::Favor(i) => {
                        let f = &crate::game::friends::FAVORS[i];
                        let needs: Vec<String> = f.needs.iter().map(|(it, c)| format!("{c}× {}", it.name())).collect();
                        ts.line = format!("{}: „{}“ (Bring: {} · Lohn: {})", f.title, f.text, needs.join(", "), game.favor_reward_text(i));
                        ts.dirty = true;
                    }
                    Opt::Festival => {
                        cmds.write(PlayerCommand(Cmd::JoinFestival(n)));
                    }
                    Opt::Next => {
                        if let Some(l) = ts.scene.pop_front() {
                            ts.line = l;
                        }
                    }
                    Opt::Bye => {
                        close(&mut open, &mut next);
                        return;
                    }
                }
                ts.choice = 0;
                ts.dirty = true;
            }
        }
        OpenPanel::Board => {
            let n = game.quests.board.len();
            for t in taps.read() {
                if t.scope == TapScope::Dialogue {
                    if ts.board == t.index {
                        controls.force(Btn::A);
                    } else {
                        ts.give_up = None;
                    }
                    ts.board = t.index;
                    ts.dirty = true;
                }
            }
            if controls.back() {
                close(&mut open, &mut next);
                return;
            }
            if n > 0 {
                let nav = controls.take_nav();
                if nav.is_some() {
                    ts.dirty = true;
                }
                match nav {
                    Some(Nav::Up | Nav::Left) => {
                        ts.board = (ts.board + n - 1) % n;
                        ts.give_up = None;
                    }
                    Some(Nav::Down | Nav::Right) => {
                        ts.board = (ts.board + 1) % n;
                        ts.give_up = None;
                    }
                    None => {}
                }
                ts.board = ts.board.min(n - 1);
                if controls.confirm() {
                    let r = game.quests.board[ts.board];
                    ts.dirty = true;
                    if !r.accepted {
                        cmds.write(PlayerCommand(Cmd::Accept(r.id)));
                    } else if ts.give_up == Some(r.id) {
                        cmds.write(PlayerCommand(Cmd::GiveUp(r.id)));
                        ts.give_up = None;
                    } else {
                        ts.give_up = Some(r.id);
                    }
                }
            } else if controls.confirm() {
                close(&mut open, &mut next);
            }
        }
        OpenPanel::Shop(shop) => {
            let stock = game.shop_stock(shop);
            let tabs = tab_names(shop).len();
            for t in taps.read() {
                match t.scope {
                    TapScope::MenuTab => {
                        ts.tab = t.index.min(tabs - 1);
                        ts.dirty = true;
                    }
                    TapScope::Shop => {
                        // (a tap marks; a second tap on the same place soon after buys or sells: never one tap on what
                        // happens to be marked)
                        let tab = ts.tab;
                        let again = ts.tapped.is_some_and(|(a, i, at)| a == tab && i == t.index && now - at < 4.0);
                        if again || t.confirm {
                            controls.force(Btn::A);
                        }
                        let cur = match ts.tab {
                            0 => &mut ts.buy,
                            1 => &mut ts.sell,
                            _ => &mut ts.service,
                        };
                        *cur = t.index;
                        ts.tapped = Some((tab, t.index, now));
                        ts.dirty = true;
                    }
                    _ => {}
                }
            }
            if controls.back() {
                // (back to the talk)
                *open = OpenPanel::Talk(shop.keeper());
                next.set(PlayState::Dialogue);
                return;
            }
            if controls.take(Btn::RB) || controls.take(Btn::RT) {
                ts.tab = (ts.tab + 1) % tabs;
                ts.dirty = true;
            }
            if controls.take(Btn::LB) || controls.take(Btn::LT) {
                ts.tab = (ts.tab + tabs - 1) % tabs;
                ts.dirty = true;
            }
            let nav = controls.take_nav();
            if ts.tab == 0 {
                if !stock.is_empty() {
                    match nav {
                        Some(Nav::Up) => ts.buy = (ts.buy + stock.len() - 1) % stock.len(),
                        Some(Nav::Down) => ts.buy = (ts.buy + 1) % stock.len(),
                        Some(Nav::Left) => ts.tab = tabs - 1,
                        Some(Nav::Right) => ts.tab = 1,
                        None => {}
                    }
                    ts.buy = ts.buy.min(stock.len() - 1);
                    let (item, _) = stock[ts.buy];
                    if controls.confirm() {
                        cmds.write(PlayerCommand(Cmd::Buy { shop, item, count: 1 }));
                    }
                    if controls.take(Btn::X) {
                        cmds.write(PlayerCommand(Cmd::Buy { shop, item, count: 5 }));
                    }
                }
            } else if ts.tab == 2 {
                let list = services(&game, shop);
                if !list.is_empty() {
                    match nav {
                        Some(Nav::Up) => ts.service = (ts.service + list.len() - 1) % list.len(),
                        Some(Nav::Down) => ts.service = (ts.service + 1) % list.len(),
                        Some(Nav::Left) => ts.tab = 1,
                        Some(Nav::Right) => ts.tab = 0,
                        None => {}
                    }
                    ts.service = ts.service.min(list.len() - 1);
                    if controls.confirm() {
                        cmds.write(PlayerCommand(list[ts.service].cmd));
                    }
                }
            } else {
                if let Some(n) = nav {
                    ts.sell = grid_nav(ts.sell, n);
                }
                ts.sell = ts.sell.min(BACKPACK - 1);
                if let Some(st) = game.inv.slots[ts.sell] {
                    if controls.confirm() {
                        cmds.write(PlayerCommand(Cmd::Sell { shop, slot: ts.sell, count: st.count }));
                    }
                    if controls.take(Btn::X) {
                        cmds.write(PlayerCommand(Cmd::Sell { shop, slot: ts.sell, count: 1 }));
                    }
                }
            }
            if nav.is_some() {
                ts.dirty = true;
            }
        }
        OpenPanel::Chest(tile) => {
            for t in taps.read() {
                if t.scope == TapScope::Shop {
                    if ts.sell == t.index || t.confirm {
                        controls.force(Btn::A);
                    }
                    ts.sell = t.index;
                    ts.dirty = true;
                }
            }
            if controls.back() {
                close(&mut open, &mut next);
                return;
            }
            if let Some(n) = controls.take_nav() {
                // (six rows of ten: the chest's three, then the backpack's three)
                let (r, c) = (ts.sell / 10, ts.sell % 10);
                let (r, c) = match n {
                    Nav::Up => ((r + 5) % 6, c),
                    Nav::Down => ((r + 1) % 6, c),
                    Nav::Left => (r, (c + 9) % 10),
                    Nav::Right => (r, (c + 1) % 10),
                };
                ts.sell = r * 10 + c;
                ts.dirty = true;
            }
            ts.sell = ts.sell.min(CHEST + BACKPACK - 1);
            if controls.confirm() {
                if ts.sell < CHEST {
                    cmds.write(PlayerCommand(Cmd::ChestTake { tile, index: ts.sell }));
                } else {
                    cmds.write(PlayerCommand(Cmd::ChestPut { tile, slot: ts.sell - CHEST }));
                }
                ts.dirty = true;
            }
        }
        OpenPanel::Cook => {
            let list = cook_list(&game);
            let n = list.len();
            if n == 0 {
                close(&mut open, &mut next);
                return;
            }
            for t in taps.read() {
                if t.scope == TapScope::Dialogue {
                    if ts.lift == t.index {
                        controls.force(Btn::A);
                    }
                    ts.lift = t.index.min(n - 1);
                    ts.dirty = true;
                }
            }
            if controls.back() {
                close(&mut open, &mut next);
                return;
            }
            let nav = controls.take_nav();
            // (drawn anew only when something changed: no rebuilding every frame)
            if nav.is_some() || controls.pressed(Btn::A) {
                ts.dirty = true;
            }
            match nav {
                Some(Nav::Up | Nav::Left) => ts.lift = (ts.lift + n - 1) % n,
                Some(Nav::Down | Nav::Right) => ts.lift = (ts.lift + 1) % n,
                None => {}
            }
            ts.lift = ts.lift.min(n - 1);
            if controls.confirm() {
                cmds.write(PlayerCommand(list[ts.lift].cmd));
            }
        }
        OpenPanel::Lift => {
            let floors = game.mine.lift_floors();
            let n = floors.len() + 1;
            for t in taps.read() {
                if t.scope == TapScope::Dialogue {
                    ts.lift = t.index.min(n - 1);
                    controls.force(Btn::A);
                }
            }
            if controls.back() {
                close(&mut open, &mut next);
                return;
            }
            let nav = controls.take_nav();
            // (drawn anew only when something changed: no rebuilding every frame)
            if nav.is_some() || controls.pressed(Btn::A) {
                ts.dirty = true;
            }
            match nav {
                Some(Nav::Up | Nav::Left) => ts.lift = (ts.lift + n - 1) % n,
                Some(Nav::Down | Nav::Right) => ts.lift = (ts.lift + 1) % n,
                None => {}
            }
            ts.lift = ts.lift.min(n - 1);
            if controls.confirm() {
                if let Some(&f) = floors.get(ts.lift) {
                    cmds.write(PlayerCommand(Cmd::EnterMine(f)));
                }
                close(&mut open, &mut next);
            }
        }
        _ => {
            taps.clear();
        }
    }
}

fn hearts(p: &mut ChildSpawnerCommands, heart: &Handle<Image>, game: &Game, n: Npc) {
    let b = game.bond(n);
    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(3), align_items: AlignItems::Center, ..default() }).with_children(|h| {
        for i in 0..10 {
            let full = (b.points / HEART) > i;
            let part = !full && b.points / HEART == i && b.points % HEART > 0;
            let tint = if full { BERRY } else if part { BERRY.with_alpha(0.45) } else { Color::srgba(1.0, 1.0, 1.0, 0.15) };
            h.spawn((ImageNode { image: heart.clone(), color: tint, ..default() }, Node { width: px(15), height: px(15), ..default() }));
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_talk(
    mut commands: Commands,
    mut ts: ResMut<TalkState>,
    ga: Res<GameAssets>,
    game: Res<Game>,
    controls: Res<Controls>,
    open: Res<OpenPanel>,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    old: Query<Entity, With<TalkRoot>>,
    mut shown: Local<OpenPanel>,
) {
    let want = matches!(*open, OpenPanel::Talk(_) | OpenPanel::Shop(_) | OpenPanel::Board | OpenPanel::Lift | OpenPanel::Cook | OpenPanel::Chest(_));
    if !want {
        if *shown != OpenPanel::None {
            for e in &old {
                commands.entity(e).despawn();
            }
            *shown = OpenPanel::None;
        }
        return;
    }
    if !ts.dirty && !game.is_changed() && *shown == *open {
        return;
    }
    ts.dirty = false;
    *shown = *open;
    for e in &old {
        commands.entity(e).despawn();
    }
    let device = controls.device;
    let bottom = matches!(*open, OpenPanel::Talk(_));
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: if bottom { AlignItems::FlexEnd } else { AlignItems::Center },
                padding: UiRect::bottom(px(if bottom { 26 } else { 0 })),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.02, if bottom { 0.12 } else { 0.4 })),
            GlobalZIndex(40),
            TalkRoot,
            DespawnOnExit(AppState::Playing),
        ))
        .id();
    match *open {
        OpenPanel::Talk(n) => {
            let opts = options(&game, n, !ts.scene.is_empty());
            let heart = icons.heart(&mut images);
            commands.entity(root).with_children(|bg| {
                bg.spawn(panel(px(780), Val::Auto)).with_children(|p| {
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn(text(&ga, n.name(), FontKind::Title, 28.0, HONEY_HI));
                        r.spawn(text(&ga, n.def().role, FontKind::Ui, 15.0, CREAM_DIM));
                        r.spawn(Node { flex_grow: 1.0, ..default() });
                        hearts(r, &heart, &game, n);
                    });
                    p.spawn((Node { padding: UiRect::axes(px(4), px(10)), min_height: px(64), ..default() },)).with_children(|l| {
                        l.spawn(text(&ga, ts.line.clone(), FontKind::Body, 19.0, CREAM));
                    });
                    p.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: px(10), row_gap: px(8), ..default() }).with_children(|r| {
                        for (i, (_, label)) in opts.iter().enumerate() {
                            let sel = ts.choice == i;
                            r.spawn((
                                Node { padding: UiRect::axes(px(16), px(9)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(12)), ..default() },
                                BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                                BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                                Tappable::Choose(TapScope::Dialogue, i),
                            ))
                            .with_children(|b| {
                                b.spawn(text(&ga, label.clone(), FontKind::Bold, 17.0, CREAM));
                            });
                        }
                    });
                    p.spawn(Node { margin: UiRect::top(px(8)), ..default() }).with_children(|h| hint_row(h, &ga, device, &[(Btn::A, "Wählen"), (Btn::B, if ts.scene.is_empty() { "Tschüss" } else { "Weiter" })]));
                });
            });
        }
        OpenPanel::Board => {
            commands.entity(root).with_children(|bg| {
                bg.spawn((panel(px(760), Val::Auto), GrowPanel)).with_children(|p| {
                    p.spawn(text(&ga, "Aushang von Glimmbach", FontKind::Title, 28.0, HONEY_HI));
                    if let Some(s) = STORY.get(game.quests.story) {
                        let (a, b) = game.story_progress().unwrap_or((0, 1));
                        let state = if game.quests.story_ready { format!(" · fertig – zu {} bringen", s.giver.name()) } else { format!(" · {}/{}", a.min(b), b) };
                        p.spawn(text(&ga, format!("Geschichte: {}{state}", s.title), FontKind::Bold, 17.0, LEAF));
                        p.spawn(text(&ga, s.text, FontKind::Body, 15.0, CREAM_DIM));
                    }
                    p.spawn(Node { height: px(8), ..default() });
                    if game.quests.board.is_empty() {
                        p.spawn(text(&ga, "Heute hängt keine Bitte hier. Schau morgen wieder vorbei.", FontKind::Body, 17.0, CREAM_DIM));
                    }
                    for (i, r) in game.quests.board.iter().enumerate() {
                        let sel = ts.board == i;
                        let left = r.until.saturating_sub(game.day);
                        let have = game.inv.count(r.item);
                        p.spawn((
                            Node { flex_direction: FlexDirection::Row, column_gap: px(12), align_items: AlignItems::Center, padding: UiRect::axes(px(12), px(8)), margin: UiRect::bottom(px(6)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(10)), ..default() },
                            BackgroundColor(PAPER),
                            BorderColor::all(if sel { HONEY } else { Color::NONE }),
                            Tappable::Select(TapScope::Dialogue, i),
                        ))
                        .with_children(|row| {
                            row.spawn((ImageNode::new(icons.get(&mut images, r.item)), Node { width: px(40), height: px(40), ..default() }, Pickable::IGNORE));
                            row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|c| {
                                c.spawn(text(&ga, r.text(), FontKind::Bold, 17.0, INK));
                                let when = if left == 0 { "nur noch heute".to_string() } else { format!("noch {} Tage", left + 1) };
                                c.spawn(text(&ga, format!("Lohn: {} · {when} · du hast {have}", super::money(r.reward)), FontKind::Ui, 14.0, Color::srgb(0.4, 0.3, 0.18)));
                            });
                            row.spawn(text(&ga, if r.accepted { "angenommen" } else { "offen" }, FontKind::Bold, 15.0, if r.accepted { Color::srgb(0.25, 0.5, 0.15) } else { MUTED }));
                        });
                    }
                    let mut hints = Vec::new();
                    match game.quests.board.get(ts.board) {
                        Some(r) if r.accepted && ts.give_up == Some(r.id) => hints.push((Btn::A, "Wirklich zurückgeben?")),
                        Some(r) if r.accepted => hints.push((Btn::A, "Zurückgeben")),
                        Some(_) => hints.push((Btn::A, "Annehmen")),
                        None => {}
                    }
                    hints.push((Btn::B, "Fertig"));
                    p.spawn(text(&ga, "Angenommene Bitten bringst du der Person selbst vorbei (höchstens drei auf einmal).", FontKind::Ui, 14.0, CREAM_DIM));
                    hint_row(p, &ga, device, &hints);
                });
            });
        }
        OpenPanel::Shop(shop) => {
            let stock = game.shop_stock(shop);
            commands.entity(root).with_children(|bg| {
                bg.spawn((panel(Val::Auto, Val::Auto), GrowPanel)).with_children(|p| {
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn(text(&ga, shop.name(), FontKind::Title, 26.0, HONEY_HI));
                        r.spawn(Node { width: px(16), ..default() });
                        for (i, t) in tab_names(shop).iter().enumerate() {
                            let sel = ts.tab == i;
                            r.spawn((
                                Node { padding: UiRect::axes(px(14), px(5)), border_radius: BorderRadius::all(px(10)), ..default() },
                                BackgroundColor(if sel { HONEY } else { WOOD_DEEP }),
                                Tappable::Choose(TapScope::MenuTab, i),
                            ))
                            .with_children(|b| {
                                b.spawn(text(&ga, *t, FontKind::Bold, 17.0, if sel { INK } else { CREAM_DIM }));
                            });
                        }
                        r.spawn(Node { flex_grow: 1.0, min_width: px(20), ..default() });
                        r.spawn(text(&ga, super::money(game.money), FontKind::Bold, 18.0, HONEY_HI));
                    });
                    if ts.tab == 0 {
                        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), ..default() }).with_children(|r| {
                            r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), width: px(430), ..default() }).with_children(|list| {
                                for (i, (item, each)) in stock.iter().enumerate() {
                                    let sel = ts.buy == i;
                                    let afford = game.money >= *each as u64;
                                    list.spawn((
                                        Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, padding: UiRect::axes(px(8), px(3)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(9)), ..default() },
                                        BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                                        BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                                        Tappable::Select(TapScope::Shop, i),
                                    ))
                                    .with_children(|row| {
                                        row.spawn((ImageNode::new(icons.get(&mut images, *item)), Node { width: px(34), height: px(34), ..default() }, Pickable::IGNORE));
                                        row.spawn(Node { flex_grow: 1.0, ..default() }).with_children(|n| {
                                            n.spawn(text(&ga, item.name(), FontKind::Bold, 16.0, CREAM));
                                        });
                                        row.spawn(text(&ga, super::money(*each as u64), FontKind::Bold, 16.0, if afford { HONEY_HI } else { BERRY }));
                                    });
                                }
                            });
                            let st = stock.get(ts.buy).map(|(i, _)| crate::game::items::Stack::new(*i, 1));
                            item_info(r, &ga, &mut icons, &mut images, &game, st);
                        });
                        let friend = if game.friend_discount(shop) { format!("   ·   Freundschaftsrabatt bei {}: −10 %", shop.keeper().name()) } else { String::new() };
                        p.spawn(text(&ga, format!("Geöffnet: {}{friend}", shop.hours()), FontKind::Ui, 14.0, CREAM_DIM));
                        hint_row(p, &ga, device, &[(Btn::A, "1 kaufen"), (Btn::X, "5 kaufen"), (Btn::RB, "Verkaufen"), (Btn::B, "Zurück")]);
                    } else if ts.tab == 2 {
                        let list = services(&game, shop);
                        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), width: px(640), ..default() }).with_children(|list_n| {
                            if list.is_empty() {
                                let empty = if shop == ShopId::Smithy { "Bring Werkzeug, Erz und Kohle mit." } else { "Hier gibt es gerade nichts zu tun." };
                                list_n.spawn(text(&ga, empty, FontKind::Ui, 16.0, CREAM_DIM));
                            }
                            for (i, sv) in list.iter().enumerate() {
                                let sel = ts.service == i;
                                list_n
                                    .spawn((
                                        Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(6)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(9)), ..default() },
                                        BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                                        BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                                        Tappable::Select(TapScope::Shop, i),
                                    ))
                                    .with_children(|row| {
                                        row.spawn(Node { flex_grow: 1.0, ..default() }).with_children(|n| {
                                            n.spawn(text(&ga, sv.label.clone(), FontKind::Bold, 16.0, CREAM));
                                        });
                                        row.spawn(text(&ga, sv.cost.clone(), FontKind::Bold, 15.0, if sv.ok { HONEY_HI } else { BERRY }));
                                    });
                            }
                        });
                        hint_row(p, &ga, device, &[(Btn::A, "Ausführen"), (Btn::LB, "Verkaufen"), (Btn::RB, "Kaufen"), (Btn::B, "Zurück")]);
                    } else {
                        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), ..default() }).with_children(|r| {
                            backpack(r, &ga, &mut icons, &mut images, &game, ts.sell, None, TapScope::Shop);
                            item_info(r, &ga, &mut icons, &mut images, &game, game.inv.slots[ts.sell]);
                        });
                        let st = game.inv.slots[ts.sell];
                        let line = match st {
                            Some(s) if shop.buys(s.item) => format!("{} zahlt {} pro Stück.", shop.keeper().name(), super::money(game.sell_price(&s) as u64)),
                            Some(s) => format!("{} kauft hier niemand. (Die Versandkiste nimmt fast alles.)", s.item.name()),
                            None => "Wähle, was du verkaufen willst.".to_string(),
                        };
                        p.spawn(text(&ga, line, FontKind::Ui, 15.0, CREAM_DIM));
                        let _ = price;
                        hint_row(p, &ga, device, &[(Btn::A, "Alle verkaufen"), (Btn::X, "Eins verkaufen"), (Btn::LB, "Kaufen"), (Btn::B, "Zurück")]);
                    }
                });
            });
        }
        OpenPanel::Chest(tile) => {
            let empty = vec![None; CHEST];
            let chest = game.farm.chests.get(&tile).unwrap_or(&empty);
            commands.entity(root).with_children(|bg| {
                bg.spawn((panel(Val::Auto, Val::Auto), GrowPanel)).with_children(|p| {
                    p.spawn(text(&ga, if tile == crate::game::machines::FOUND { "Fundkiste" } else { "Truhe" }, FontKind::Title, 26.0, HONEY_HI));
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(14), ..default() }).with_children(|r| {
                        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|g| {
                            for row in 0..CHEST / 10 {
                                g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(4), ..default() }).with_children(|rw| {
                                    for c in 0..10 {
                                        let i = row * 10 + c;
                                        super::menu::slot_box(rw, &ga, &mut icons, &mut images, chest.get(i).copied().flatten(), ts.sell == i, false, Tappable::Select(TapScope::Shop, i), false);
                                    }
                                });
                            }
                            g.spawn(Node { height: px(10), ..default() });
                            g.spawn(text(&ga, "Rucksack", FontKind::Bold, 16.0, CREAM_DIM));
                            for row in 0..BACKPACK / 10 {
                                g.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(4), ..default() }).with_children(|rw| {
                                    for c in 0..10 {
                                        let i = row * 10 + c;
                                        super::menu::slot_box(rw, &ga, &mut icons, &mut images, game.inv.slots[i], ts.sell == CHEST + i, false, Tappable::Select(TapScope::Shop, CHEST + i), i < crate::game::HOTBAR);
                                    }
                                });
                            }
                        });
                        let st = if ts.sell < CHEST { chest.get(ts.sell).copied().flatten() } else { game.inv.slots[ts.sell - CHEST] };
                        item_info(r, &ga, &mut icons, &mut images, &game, st);
                    });
                    let hint = if ts.sell < CHEST { "Herausnehmen" } else { "Hineinlegen" };
                    hint_row(p, &ga, device, &[(Btn::A, hint), (Btn::B, "Schließen")]);
                });
            });
        }
        OpenPanel::Cook => {
            let list = cook_list(&game);
            commands.entity(root).with_children(|bg| {
                bg.spawn((panel(Val::Auto, Val::Auto), GrowPanel)).with_children(|p| {
                    p.spawn(text(&ga, "Küche", FontKind::Title, 26.0, HONEY_HI));
                    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), width: px(700), ..default() }).with_children(|l| {
                        for (i, sv) in list.iter().enumerate() {
                            let sel = ts.lift == i;
                            l.spawn((
                                Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, padding: UiRect::axes(px(8), px(3)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(9)), ..default() },
                                BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                                BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                                Tappable::Choose(TapScope::Dialogue, i),
                            ))
                            .with_children(|row| {
                                if let Cmd::Cook(it) = sv.cmd {
                                    row.spawn((ImageNode::new(icons.get(&mut images, it)), Node { width: px(30), height: px(30), ..default() }, Pickable::IGNORE));
                                }
                                row.spawn(Node { flex_grow: 1.0, ..default() }).with_children(|n| {
                                    n.spawn(text(&ga, sv.label.clone(), FontKind::Bold, 16.0, if sv.ok { CREAM } else { CREAM_DIM }));
                                });
                                row.spawn(text(&ga, sv.cost.clone(), FontKind::Ui, 14.0, if sv.ok { HONEY_HI } else { BERRY }));
                            });
                        }
                    });
                    hint_row(p, &ga, device, &[(Btn::A, "Kochen"), (Btn::B, "Zurück")]);
                });
            });
        }
        OpenPanel::Lift => {
            let floors = game.mine.lift_floors();
            commands.entity(root).with_children(|bg| {
                bg.spawn((panel(px(420), Val::Auto), GrowPanel)).with_children(|p| {
                    p.spawn(text(&ga, "Förderkorb", FontKind::Title, 26.0, HONEY_HI));
                    p.spawn(text(&ga, "Wohin soll es gehen?", FontKind::Ui, 15.0, CREAM_DIM));
                    let mut labels: Vec<String> = floors.iter().map(|f| if *f <= 1 { "Ebene 1 (Eingang)".to_string() } else { format!("Ebene {f}") }).collect();
                    labels.push("Abbrechen".to_string());
                    for (i, l) in labels.iter().enumerate() {
                        let sel = ts.lift == i;
                        p.spawn((
                            Node { padding: UiRect::axes(px(12), px(6)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(9)), ..default() },
                            BackgroundColor(if sel { Color::srgba(0.52, 0.35, 0.16, 0.95) } else { WOOD_DEEP }),
                            BorderColor::all(if sel { HONEY_HI } else { Color::NONE }),
                            Tappable::Choose(TapScope::Dialogue, i),
                        ))
                        .with_children(|b| {
                            b.spawn(text(&ga, l.clone(), FontKind::Bold, 17.0, if sel { HONEY_HI } else { CREAM }));
                        });
                    }
                    hint_row(p, &ga, device, &[(Btn::A, "Fahren"), (Btn::B, "Zurück")]);
                });
            });
        }
        _ => {}
    }
}

pub struct TalkPlugin;

impl Plugin for TalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TalkState>()
            .add_systems(OnEnter(PlayState::Dialogue), enter)
            .add_systems(OnEnter(PlayState::Shop), enter)
            .add_systems(Update, (talk_input.run_if(in_state(PlayState::Dialogue).or_else(in_state(PlayState::Shop))), draw_talk).chain().run_if(in_state(AppState::Playing)));
    }
}
