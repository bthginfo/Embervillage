//! Things to do for others: the story of the first weeks (one step after the other, each shown in the journal), and
//! the requests on the board by the well (new ones every morning, a few days to bring them).

use super::crops::Season;
use super::items::{Cat, Item, Stack};
use super::skills::Skill;
use super::village::Npc;
use super::{no, Ev, Game, No};
use crate::util::Rng;
use serde::{Deserialize, Serialize};

/// A step of the story: what to do, how far the player is, what it gives.
pub struct StoryStep {
    pub title: &'static str,
    pub text: &'static str,
    pub giver: Npc,
    pub goal: Goal,
    pub money: u64,
    pub items: &'static [(Item, u32)],
}

/// What a story step asks for, counted from the game's own numbers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    VisitVillage,
    MeetPeople(u32),
    Harvest(u32),
    Ship(u32),
    Craft(u32),
    Forage(u32),
    Gather(Item, u32),
    Earn(u64),
    Requests(u32),
    Friends(u32),
    Fish(u32),
    MineFloor(u32),
    Animals(u32),
    Cook(u32),
    Greenhouse,
    /// the lighthouse's heart is found
    Heart,
    /// the Glutlicht burns
    Beacon,
}

pub const STORY: &[StoryStep] = &[
    StoryStep {
        title: "Ankommen",
        text: "Der Bürgermeister hat dir einen Zettel an die Tür geheftet: „Kommen Sie doch ins Dorf, wenn Sie sich eingerichtet haben!“ Folge dem Weg nach Osten bis Glimmbach.",
        giver: Npc::Albrecht,
        goal: Goal::VisitVillage,
        money: 100,
        items: &[(Item::PotatoSeeds, 5)],
    },
    StoryStep {
        title: "Neue Nachbarn",
        text: "Stell dich den Leuten im Dorf vor. Sprich mit fünf Bewohnern.",
        giver: Npc::Albrecht,
        goal: Goal::MeetPeople(5),
        money: 150,
        items: &[(Item::Bread, 2)],
    },
    StoryStep {
        title: "Die erste Ernte",
        text: "Hacken, säen, jeden Tag gießen – und dann ernten. Ernte zehn Feldfrüchte.",
        giver: Npc::Hanne,
        goal: Goal::Harvest(10),
        money: 200,
        items: &[(Item::Fertilizer, 10)],
    },
    StoryStep {
        title: "Ab in die Kiste",
        text: "Leg deine Ernte in die Versandkiste vor dem Haus oder verkauf sie im Dorf. Verkaufe 25 Dinge.",
        giver: Npc::Hanne,
        goal: Goal::Ship(25),
        money: 250,
        items: &[],
    },
    StoryStep {
        title: "Was die Insel schenkt",
        text: "Selma meint, die Insel ist voller Schätze. Sammle zwölf wilde Dinge: Beeren, Kräuter, Pilze, Muscheln.",
        giver: Npc::Selma,
        goal: Goal::Forage(12),
        money: 200,
        items: &[(Item::Tea, 3)],
    },
    StoryStep {
        title: "Selbst gemacht",
        text: "Greta zeigt dir, wie man aus Holz und Stein Nützliches baut. Bastle zwei Dinge (Menü → Handwerk).",
        giver: Npc::Greta,
        goal: Goal::Craft(2),
        money: 150,
        items: &[(Item::Wood, 50)],
    },
    StoryStep {
        title: "Stein auf Stein",
        text: "Bruno braucht Leute, die zupacken können. Sammle 60 Steine – auf dem Hof oder draußen an den Felsen.",
        giver: Npc::Bruno,
        goal: Goal::Gather(Item::Stone, 60),
        money: 300,
        items: &[(Item::Coal, 5)],
    },
    StoryStep {
        title: "Eine helfende Hand",
        text: "Am Brunnen hängt der Aushang. Erfülle drei Bitten der Dorfbewohner.",
        giver: Npc::Albrecht,
        goal: Goal::Requests(3),
        money: 400,
        items: &[],
    },
    StoryStep {
        title: "Freundschaften",
        text: "Glimmbach ist ein Dorf, in dem man sich kennt. Freunde dich mit drei Leuten im Dorf an (zwei Herzen).",
        giver: Npc::Albrecht,
        goal: Goal::Friends(3),
        money: 500,
        items: &[(Item::Sprinkler, 2)],
    },
    StoryStep {
        title: "Ein Hof mit Zukunft",
        text: "Zeig dem Dorf, dass der alte Hof wieder lebt: Verdiene insgesamt 5.000 Taler.",
        giver: Npc::Albrecht,
        goal: Goal::Earn(5000),
        money: 1000,
        items: &[],
    },
    StoryStep {
        title: "Am Wasser",
        text: "Kuno, der alte Fischer, sitzt meist am Steg an der Sonnenküste oder am Spiegelsee (Karte: M). Sprich mit ihm, hol dir eine Angel und fang fünf Fische.",
        giver: Npc::Kuno,
        goal: Goal::Fish(5),
        money: 400,
        items: &[(Item::Tea, 2)],
    },
    StoryStep {
        title: "Tief im Berg",
        text: "Bruno erzählt vom Kupferstollen im Norden. Nimm den Förderkorb hinab und schaff es bis Ebene 5.",
        giver: Npc::Bruno,
        goal: Goal::MineFloor(5),
        money: 600,
        items: &[(Item::CopperBar, 5)],
    },
    StoryStep {
        title: "Gackern auf dem Hof",
        text: "Marta hilft dir mit den ersten Tieren. Bau bei ihr einen Hühnerstall oder Kuhstall und hol dir zwei Tiere.",
        giver: Npc::Marta,
        goal: Goal::Animals(2),
        money: 800,
        items: &[(Item::Hay, 30)],
    },
    StoryStep {
        title: "Ein warmes Zuhause",
        text: "Ole schwört auf Hausmannskost. Lass dein Haus bei Greta in der Schreinerei ausbauen (dann gibt es eine Küche) und koche drei Gerichte.",
        giver: Npc::Ole,
        goal: Goal::Cook(3),
        money: 1000,
        items: &[(Item::Flour, 5)],
    },
    StoryStep {
        title: "Grün das ganze Jahr",
        text: "Hanne träumt von frischem Gemüse im Winter. Lass hinter deinem Haus ein Gewächshaus bauen.",
        giver: Npc::Hanne,
        goal: Goal::Greenhouse,
        money: 2500,
        items: &[(Item::StrawberrySeeds, 10)],
    },
    StoryStep {
        title: "Das Herz aus Glut",
        text: "Bruno ist sicher: Das Glutherz des Leuchtturms liegt in der Kiste der alten Bergleute, tief im Kupferstollen auf Ebene 50. Ein Wächter aus Glut steht davor. Nimm gutes Essen und ein gutes Schwert mit.",
        giver: Npc::Bruno,
        goal: Goal::Heart,
        money: 2000,
        items: &[(Item::Coal, 10)],
    },
    StoryStep {
        title: "Das Glutlicht",
        text: "Der Leuchtturm steht an der Sonnenküste, östlich vom Steg. Bring das Glutherz, 50 Holz und 10 Kohle hinauf und entzünde das Licht.",
        giver: Npc::Albrecht,
        goal: Goal::Beacon,
        money: 5000,
        items: &[(Item::Coins, 1)],
    },
];

/// A request on the board.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Request {
    pub id: u32,
    pub giver: Npc,
    pub item: Item,
    pub count: u32,
    pub reward: u64,
    /// the last day to bring it
    pub until: u32,
    pub accepted: bool,
}

impl Request {
    pub fn text(&self) -> String {
        format!("{} sucht {}× {}", self.giver.name(), self.count, self.item.name())
    }
}

/// Everything about quests in the save.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Quests {
    /// the story step being worked on (STORY.len(): all done)
    pub story: usize,
    /// the step is done and waits to be handed in to its giver
    #[serde(default)]
    pub story_ready: bool,
    pub board: Vec<Request>,
    pub next_id: u32,
    pub requests_done: u32,
    /// friends' favours done (their ids in `friends::FAVORS`)
    #[serde(default)]
    pub favors_done: Vec<String>,
}

pub const BOARD_MAX: usize = 4;
pub const ACTIVE_MAX: usize = 3;

/// What villagers may ask for in a season (only what can be had then).
fn wanted(season: Season) -> &'static [(Item, u32, u32)] {
    match season {
        Season::Spring => &[(Item::Turnip, 3, 8), (Item::Potato, 2, 5), (Item::Strawberry, 2, 4), (Item::WildGarlic, 2, 4), (Item::Dandelion, 2, 5), (Item::Wood, 20, 40), (Item::Stone, 15, 30), (Item::Fiber, 10, 20), (Item::Cauliflower, 1, 2)],
        Season::Summer => &[(Item::Tomato, 3, 6), (Item::Blueberry, 4, 8), (Item::Corn, 2, 5), (Item::Melon, 1, 2), (Item::Raspberry, 3, 6), (Item::Chamomile, 2, 4), (Item::Wood, 20, 40), (Item::Seashell, 2, 4), (Item::Wheat, 5, 10)],
        Season::Autumn => &[(Item::Pumpkin, 1, 2), (Item::Eggplant, 3, 6), (Item::Beet, 2, 5), (Item::Grape, 3, 6), (Item::Blackberry, 4, 8), (Item::Hazelnut, 2, 5), (Item::Porcini, 1, 3), (Item::Hardwood, 2, 5), (Item::Stone, 20, 40)],
        Season::Winter => &[(Item::Kale, 2, 4), (Item::SnowRoot, 2, 4), (Item::WinterRoot, 1, 3), (Item::CrystalFruit, 1, 2), (Item::Wood, 30, 50), (Item::Coal, 3, 6), (Item::CopperOre, 5, 10)],
    }
}

/// Crops that need a good part of a season to grow.
fn slow_crop(i: Item) -> bool {
    matches!(i, Item::Cauliflower | Item::Melon | Item::Pumpkin | Item::Blueberry | Item::Corn | Item::Grape | Item::Strawberry | Item::Tomato | Item::Kale)
}

impl Quests {
    /// The morning's new requests (and the old ones that ran out gone).
    pub fn morning(&mut self, day: u32, season: Season, seed: u64) {
        self.board.retain(|r| r.until >= day);
        let mut r = Rng::new(seed ^ (day as u64).wrapping_mul(0xB0A2D) ^ 0x51);
        // (one new request most mornings)
        let open = self.board.iter().filter(|q| !q.accepted).count();
        if self.board.len() < BOARD_MAX && open < 2 && (r.chance(0.75) || self.board.is_empty()) {
            // (what grows slowly is not asked for when the season ends before it could grow)
            let late = day % super::DAYS_PER_SEASON >= super::DAYS_PER_SEASON - 10;
            let can: Vec<(Item, u32, u32)> = wanted(season).iter().copied().filter(|(i, _, _)| !(late && slow_crop(*i))).collect();
            let (item, lo, hi) = *r.pick(&can);
            let count = r.int(lo as i32, hi as i32) as u32;
            let giver = *r.pick(&Npc::ALL);
            let reward = ((item.def().sell.max(2) as u64 * count as u64 * 5 / 2) / 10 * 10).max(60);
            // (what grows slowly gets time to grow)
            let slow = slow_crop(item);
            let days = if slow { r.int(12, 16) } else { r.int(3, 6) } as u32;
            self.next_id += 1;
            self.board.push(Request { id: self.next_id, giver, item, count, reward, until: day + days, accepted: false });
        }
    }
}

impl Game {
    /// How far the current story step is (done, out of).
    pub fn story_progress(&self) -> Option<(u64, u64)> {
        let s = STORY.get(self.quests.story)?;
        let met = self.bonds.values().filter(|b| b.met).count() as u64;
        let friends = self.bonds.values().filter(|b| b.hearts() >= 2).count() as u64;
        Some(match s.goal {
            Goal::VisitVillage => (u64::from(self.stats.visited_village), 1),
            Goal::MeetPeople(n) => (met, n as u64),
            Goal::Harvest(n) => (self.stats.harvested as u64, n as u64),
            Goal::Ship(n) => (self.stats.shipped as u64, n as u64),
            Goal::Craft(n) => (self.stats.crafted as u64, n as u64),
            Goal::Forage(n) => (self.stats.foraged as u64, n as u64),
            Goal::Gather(Item::Stone, n) => (self.stats.stone as u64, n as u64),
            Goal::Gather(_, n) => (0, n as u64),
            Goal::Earn(n) => (self.stats.earned, n),
            Goal::Requests(n) => (self.quests.requests_done as u64, n as u64),
            Goal::Friends(n) => (friends, n as u64),
            Goal::Fish(n) => (self.stats.caught as u64, n as u64),
            Goal::MineFloor(n) => (self.mine.deepest as u64, n as u64),
            Goal::Animals(n) => (self.ranch.animals.len() as u64, n as u64),
            Goal::Cook(n) => (self.stats.cooked as u64, n as u64),
            Goal::Greenhouse => (u64::from(self.farm.greenhouse), 1),
            Goal::Heart => (u64::from(self.inv.count(Item::EmberHeart) > 0 || self.beacon_lit), 1),
            Goal::Beacon => (u64::from(self.beacon_lit), 1),
        })
    }

    /// After anything happened: is the story step done? (Then it waits for its giver.)
    pub(super) fn check_story(&mut self, ev: &mut Vec<Ev>) {
        if self.quests.story_ready {
            return;
        }
        if let (Some((a, b)), Some(s)) = (self.story_progress(), STORY.get(self.quests.story))
            && a >= b {
                self.quests.story_ready = true;
                ev.push(Ev::QuestReady(s.title, s.giver));
            }
    }

    /// Hand in what can be handed in to this villager: the story step, then accepted requests.
    pub(super) fn hand_in(&mut self, n: Npc, ev: &mut Vec<Ev>) -> Result<(), No> {
        if self.quests.story_ready {
            let s = &STORY[self.quests.story];
            if s.giver == n {
                let room = s.items.iter().all(|(i, c)| self.inv.room_for(Stack::new(*i, *c)) >= *c);
                if !room {
                    return no("Mach erst Platz im Rucksack für die Belohnung.");
                }
                self.money += s.money;
                ev.push(Ev::Money(s.money as i64));
                for (i, c) in s.items {
                    self.give(Stack::new(*i, *c), ev);
                }
                self.befriend(n, 60);
                ev.push(Ev::Said(n, thanks(n)));
                ev.push(Ev::QuestDone(s.title, s.money));
                self.quests.story += 1;
                self.quests.story_ready = false;
                // (a chapter's last step: its pages are told)
                let was = super::story::chapter_of(self.quests.story - 1);
                if self.quests.story >= STORY.len() || super::story::chapter_of(self.quests.story) != was {
                    ev.push(Ev::Chapter(was));
                }
                self.check_story(ev);
                return Ok(());
            }
        }
        if let Some(i) = self.favor_to_hand_in(n) {
            self.hand_in_favor(i, ev)?;
            ev.push(Ev::Said(n, thanks(n)));
            return Ok(());
        }
        let Some(idx) = self.quests.board.iter().position(|r| r.accepted && r.giver == n && self.inv.count(r.item) >= r.count) else {
            return no(format!("{} hat gerade nichts für dich.", n.name()));
        };
        let r = self.quests.board.remove(idx);
        self.inv.take(r.item, r.count);
        self.money += r.reward;
        self.stats.earned += r.reward;
        ev.push(Ev::Money(r.reward as i64));
        self.befriend(n, 90);
        ev.push(Ev::Said(n, thanks(n)));
        self.quests.requests_done += 1;
        self.xp(Skill::Foraging, 10, ev);
        ev.push(Ev::QuestDone("Bitte erfüllt", r.reward));
        self.check_story(ev);
        Ok(())
    }

    /// Something can be handed in to this villager now.
    pub fn can_hand_in(&self, n: Npc) -> bool {
        (self.quests.story_ready && STORY.get(self.quests.story).is_some_and(|s| s.giver == n)) || self.favor_to_hand_in(n).is_some() || self.quests.board.iter().any(|r| r.accepted && r.giver == n && self.inv.count(r.item) >= r.count)
    }

    pub(super) fn accept(&mut self, id: u32) -> Result<(), No> {
        let active = self.quests.board.iter().filter(|r| r.accepted).count();
        let Some(r) = self.quests.board.iter_mut().find(|r| r.id == id) else { return no("Diesen Auftrag gibt es nicht mehr.") };
        if r.accepted {
            return no("Den hast du schon angenommen.");
        }
        if active >= ACTIVE_MAX {
            return no("Du hast schon drei Aufträge. Erfülle erst einen.");
        }
        r.accepted = true;
        Ok(())
    }
}

/// (for the tests and the journal: a forage item is anything of the forage kind)
pub fn is_forage(it: Item) -> bool {
    it.cat() == Cat::Forage
}

/// What a villager says when something is handed in (the mayor stays formal).
fn thanks(n: Npc) -> String {
    if n == Npc::Albrecht { "Vielen Dank! Genau das habe ich gebraucht." } else { "Danke dir! Genau das habe ich gebraucht." }.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn the_board_fills_and_requests_pay() {
        let mut g = Game::new(5, "T", "H", 0);
        g.clock = 12 * 60;
        for d in 0..6 {
            g.quests.morning(d, Season::Spring, g.seed);
        }
        assert!(!g.quests.board.is_empty());
        let r = g.quests.board[0];
        g.apply(Cmd::Accept(r.id)).unwrap();
        assert!(g.apply(Cmd::HandIn(r.giver)).is_err(), "nothing to bring yet");
        g.inv.add(Stack::new(r.item, r.count));
        let m = g.money;
        g.apply(Cmd::HandIn(r.giver)).unwrap();
        assert_eq!(g.money, m + r.reward);
        assert_eq!(g.inv.count(r.item), 0);
        assert!(g.bond(r.giver).points > 0);
    }

    #[test]
    fn the_story_moves_on_when_its_step_is_handed_in() {
        let mut g = Game::new(5, "T", "H", 0);
        assert_eq!(g.quests.story, 0);
        let ev = g.apply(Cmd::Visit).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Ev::QuestReady(..))));
        g.apply(Cmd::HandIn(Npc::Albrecht)).unwrap();
        assert_eq!(g.quests.story, 1);
        assert_eq!(g.inv.count(Item::PotatoSeeds), 5);
    }

    #[test]
    fn the_later_story_leads_to_the_greenhouse() {
        let mut g = Game::new(5, "T", "H", 0);
        g.quests.story = STORY.iter().position(|s| s.goal == Goal::Greenhouse).unwrap();
        g.money = 100_000;
        for (it, n) in [(Item::Wood, 300), (Item::Stone, 100), (Item::CopperBar, 10)] {
            g.apply(Cmd::Pick(it, n)).unwrap();
        }
        g.clock = 10 * 60;
        let ev = g.apply(Cmd::BuildGreenhouse).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Ev::QuestReady(_, Npc::Hanne))), "{ev:?}");
        let at = g.quests.story;
        let ev = g.apply(Cmd::HandIn(Npc::Hanne)).unwrap();
        // (after the greenhouse the tale goes on to the lighthouse's heart)
        assert_eq!(g.quests.story, at + 1);
        assert_eq!(STORY[g.quests.story].goal, Goal::Heart);
        assert!(ev.contains(&Ev::Chapter(2)));
    }

    #[test]
    fn no_slow_crops_are_asked_for_at_the_end_of_a_season() {
        for seed in 0..40u64 {
            let mut q = Quests::default();
            for day in 19..28 {
                q.morning(day, Season::Spring, seed);
                for r in &q.board {
                    assert!(!slow_crop(r.item), "{:?} on day {day}", r.item);
                }
            }
        }
    }

    #[test]
    fn requests_ask_for_what_the_season_has() {
        for s in [Season::Spring, Season::Summer, Season::Autumn, Season::Winter] {
            for (it, _, _) in wanted(s) {
                if let Some(c) = super::super::crops::CropId::ALL.iter().find(|c| c.def().harvest == *it) {
                    assert!(c.grows_in(s), "{it:?} in {s:?}");
                }
            }
        }
    }
}
