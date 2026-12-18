//! The running game: the [`Game`] state as a resource, the player's commands applied to it (and what happened sent
//! on as [`GameEvent`]s, or why not shown), the clock, the night, and saving each morning.

use crate::game::{tuning, Cmd, Ev, Game};
use crate::states::{in_world, AppState, PlayState};
use crate::ui::Toast;
use bevy::prelude::*;

/// Something the player does (from the buttons, a menu, the test bot).
#[derive(Message, Clone, Copy, Debug)]
pub struct PlayerCommand(pub Cmd);

/// Something that happened in the game.
#[derive(Message, Clone, Debug)]
pub struct GameEvent(pub Ev);

#[derive(Resource)]
pub struct Session {
    pub slot: usize,
    /// real seconds toward the next ten minutes
    pub acc: f32,
}

impl Default for Session {
    fn default() -> Self {
        Session { slot: 0, acc: 0.0 }
    }
}

/// The night between two days: how far the screen has gone dark, and the report.
#[derive(Resource, Default)]
pub struct Night {
    pub t: f32,
    pub fainted: bool,
    pub sale: u64,
    pub level_ups: Vec<String>,
}

fn apply_commands(
    mut game: ResMut<Game>,
    mut cmds: MessageReader<PlayerCommand>,
    mut evs: MessageWriter<GameEvent>,
    mut toasts: MessageWriter<Toast>,
    mut next: ResMut<NextState<PlayState>>,
    mut night: ResMut<Night>,
) {
    for PlayerCommand(c) in cmds.read() {
        match game.apply(*c) {
            Ok(list) => {
                for e in list {
                    match &e {
                        Ev::Slept | Ev::Fainted => {
                            *night = Night { t: 0.0, fainted: matches!(e, Ev::Fainted), sale: game.last_sale, level_ups: std::mem::take(&mut night.level_ups) };
                            next.set(PlayState::Night);
                        }
                        Ev::LevelUp(s, l) => {
                            night.level_ups.push(format!("{} – Stufe {}", s.name(), l));
                            let sub = if *l == 5 || *l == 10 { "Neues Talent: im Menü unter „Fähigkeiten“ wählen." } else { "Du bist besser geworden." };
                            toasts.write(Toast::banner(&format!("{} Stufe {}!", s.name(), l), sub));
                        }
                        Ev::GuideDone(i) => {
                            let done = crate::game::story::GUIDE[*i as usize].title;
                            let last = *i as usize + 1 == crate::game::story::GUIDE.len();
                            toasts.write(Toast::banner(&format!("Geschafft: {done}"), if last { "So wächst ein Hof. Jetzt lernst du das Dorf kennen." } else { "Gleich weiter mit dem nächsten Schritt." }));
                        }
                        Ev::BeaconLit => {
                            toasts.write(Toast::info("Die Schiffe kommen wieder: Alles, was du verkaufst, bringt 5 % mehr."));
                        }
                        Ev::Note(s) => {
                            toasts.write(Toast::info(s));
                        }
                        Ev::TalentChosen(t) => {
                            toasts.write(Toast::banner(&format!("Talent: {}", t.def().name), t.def().desc));
                        }
                        Ev::QuestReady(t, n) => {
                            toasts.write(Toast::banner(&format!("„{t}“ geschafft!"), &format!("Erzähl es {}.", n.name())));
                        }
                        Ev::QuestDone(t, m) => {
                            toasts.write(Toast::info(&format!("{t}: +{}", crate::ui::money(*m))));
                        }
                        Ev::Met(n) => {
                            toasts.write(Toast::info(&format!("Du hast {} kennengelernt.", n.name())));
                        }
                        Ev::Crafted(it) => {
                            toasts.write(Toast::info(&format!("Hergestellt: {}", it.name())));
                        }
                        Ev::Bought(st) => {
                            toasts.write(Toast::info(&format!("Gekauft: {}× {}", st.count, st.item.name())));
                        }
                        Ev::Sold(st, m) => {
                            toasts.write(Toast::info(&format!("Verkauft: {}× {} für {}", st.count, st.item.name(), crate::ui::money(*m))));
                        }
                        Ev::Built(h) => {
                            toasts.write(Toast::banner(&format!("{} gebaut!", h.name()), "Bei Marta gibt es jetzt Tiere dafür."));
                        }
                        Ev::NewAnimal(id) | Ev::Born(id) => {
                            if let Some(a) = game.ranch.animals.iter().find(|a| a.id == *id) {
                                let t = if matches!(e, Ev::Born(_)) { format!("Nachwuchs! {} ({}) ist geboren.", a.name, a.kind.def().name) } else { format!("{} ({}) wohnt jetzt auf deinem Hof.", a.name, a.kind.def().name) };
                                toasts.write(Toast::info(&t));
                            }
                        }
                        Ev::Upgraded(it, l) => {
                            toasts.write(Toast::banner(&crate::game::tool_full_name(*it, *l), "Bruno hat dein Werkzeug verbessert."));
                        }
                        Ev::HomeUpgraded(l) => {
                            let sub = if *l == 1 { "Mehr Platz und eine Küche zum Kochen." } else { "Jetzt ist richtig Platz für Gäste." };
                            toasts.write(Toast::banner("Dein Haus ist gewachsen!", sub));
                        }
                        Ev::Discovered(i) => {
                            toasts.write(Toast::info(&format!("Neu im Sammelbuch: {}", i.name())));
                        }
                        Ev::DiscoveredMany(n) => {
                            toasts.write(Toast::info(&format!("{n} neue Seiten im Sammelbuch")));
                        }
                        Ev::FavorOffered(n) => {
                            toasts.write(Toast::banner(&format!("{} hat eine Bitte an dich", n.name()), "Sprich mit der Person: „Kann ich helfen?“"));
                        }
                        Ev::Caught(f) => {
                            toasts.write(Toast::info(&format!("Gefangen: {}!", f.name())));
                        }
                        Ev::GreenhouseBuilt => {
                            toasts.write(Toast::banner("Gewächshaus gebaut!", "Drinnen wächst alles, zu jeder Jahreszeit. Gießen nicht vergessen."));
                        }
                        Ev::Enlarged(h) => {
                            toasts.write(Toast::banner(&format!("{} vergrößert!", h.name()), "Jetzt ist Platz für doppelt so viele Tiere."));
                        }
                        Ev::Decorated => {
                            toasts.write(Toast::info("Greta hat dein Haus verschönert."));
                        }
                        Ev::FestivalDay(f) => {
                            let sub = if *f == crate::game::festival::Festival::Lights { format!("{} Dein Wichtel: {}.", f.about(), game.wichtel().name()) } else { f.about().to_string() };
                            toasts.write(Toast::banner(&format!("Heute: {}!", f.name()), &sub));
                        }
                        Ev::CacheOpened => {
                            toasts.write(Toast::banner("Die Kiste der alten Bergleute!", "Der Glutwächter ist besiegt."));
                        }
                        Ev::KnockedOut => {
                            toasts.write(Toast::banner("Ohnmächtig …", "Jemand hat dich nach Hause gebracht."));
                        }
                        Ev::Floor(f) if *f > 0 => {
                            toasts.write(Toast::info(&format!("Mine – Ebene {f}")));
                        }
                        Ev::Dropped(st) => {
                            toasts.write(Toast::info(&format!("Kein Platz: {}× {} liegt in der Fundkiste an der Haustür.", st.count, st.item.name())));
                        }
                        _ => {}
                    }
                    evs.write(GameEvent(e));
                }
            }
            Err(no) => {
                toasts.write(Toast::error(&no.0));
            }
        }
    }
}

fn tick_clock(time: Res<Time>, mut s: ResMut<Session>, mut cmds: MessageWriter<PlayerCommand>) {
    s.acc += time.delta_secs();
    let step = tuning::REAL_SECONDS_PER_10_MIN * crate::devtools::time_scale();
    if s.acc >= step {
        s.acc -= step;
        cmds.write(PlayerCommand(Cmd::Tick(10)));
    }
}

fn sync_daylight(game: Res<Game>, s: Res<Session>, mut dl: ResMut<crate::paint::DayLight>, play: Option<Res<State<PlayState>>>) {
    let frac = if play.is_some_and(|p| *p.get() == PlayState::World) { s.acc / tuning::REAL_SECONDS_PER_10_MIN * 10.0 / 60.0 } else { 0.0 };
    let h = game.hour() + frac;
    if (dl.hour - h).abs() > 1e-3 {
        dl.hour = h;
    }
}

/// Save now (in the morning, and when leaving to the title).
pub fn save_now(game: &Game, s: &Session, toasts: &mut MessageWriter<Toast>) {
    match crate::save::save(s.slot, game) {
        Ok(()) => {}
        Err(e) => {
            toasts.write(Toast::error(&format!("Speichern fehlgeschlagen: {e}")));
        }
    }
}

/// The session's systems (commands applied, clock); what reacts to the game's events runs after them.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct SessionSet;

/// When Android sends the app to the background, the day so far is kept (the system may close it there).
fn save_on_suspend(mut ev: MessageReader<bevy::window::AppLifecycle>, game: Option<Res<Game>>, s: Res<Session>, mut toasts: MessageWriter<Toast>) {
    let suspend = ev.read().any(|e| matches!(e, bevy::window::AppLifecycle::WillSuspend | bevy::window::AppLifecycle::Suspended));
    if let (true, Some(game)) = (suspend, game) {
        save_now(&game, &s, &mut toasts);
    }
}

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerCommand>()
            .add_message::<GameEvent>()
            .init_resource::<Session>()
            .add_systems(Update, save_on_suspend.run_if(in_state(AppState::Playing)))
            .init_resource::<Night>()
            .add_systems(Update, (tick_clock.run_if(in_world), apply_commands, sync_daylight).chain().in_set(SessionSet).run_if(in_state(AppState::Playing)).after(crate::player::PlayerSet));
    }
}
