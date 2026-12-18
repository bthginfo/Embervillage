//! The tale the game tells: the Glutlicht, the island's old beacon, has gone dark, and with the new farmer the
//! village brings it back. The first day is led by the hand (hoe, sow, water); after that there is always one next
//! thing to do, in chapters, and each chapter's end tells a little more.

use super::items::{Item, Stack};
use super::quests::{Goal, STORY};
use super::village::Npc;
use super::{no, Ev, Game, No};

/// The pages shown before the first morning.
pub const INTRO: &[&str] = &[
    "Früher sah man es von jedem Schiff aus: das Glutlicht, das Leuchtfeuer von Glimmbach. Jede Nacht brannte es warm über der Insel.",
    "Dann erlosch es. Die Schiffe blieben aus, die jungen Leute zogen fort, und der Hof am Dorfrand verwilderte.",
    "Bis ein Brief vom Bürgermeister kam: „Der alte Hof gehört jetzt Ihnen. Kommen Sie – die Insel kann jemanden wie Sie gebrauchen.“",
    "Heute Morgen bist du angekommen. Ein Haus, ein paar alte Werkzeuge, ein Sack Rübensamen. Irgendwo fängt alles an.",
];

/// A chapter of the tale: its name, the first story step in it, and what is told when its last step is handed in.
pub struct Chapter {
    pub name: &'static str,
    pub from: usize,
    pub pages: &'static [&'static str],
}

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        name: "Der alte Hof",
        from: 0,
        pages: &[
            "Hanne zählt die Münzen aus deiner ersten Ernte in deine Hand. „Weißt du, wie lange hier keiner mehr etwas verschickt hat?“",
            "Am Abend zeigt sie zur Küste. Dort steht ein dunkler Turm. „Das Glutlicht. Seit es aus ist, findet kein Schiff mehr her.“",
            "„Der Bürgermeister träumt davon, es wieder anzuzünden. Aber dafür braucht es ein Dorf, das zusammenhält.“ Sie lächelt. „Und vielleicht dich.“",
        ],
    },
    Chapter {
        name: "Ein Dorf hält zusammen",
        from: 4,
        pages: &[
            "Bürgermeister Albrecht ruft alle auf den Dorfplatz. „Glimmbach hat wieder einen Hof, der blüht. Dann schaffen wir auch den Turm!“",
            "Greta bringt Balken, Bruno Eisen, Ole kocht für alle. Nach ein paar Tagen ist der alte Leuchtturm geflickt und frisch gestrichen.",
            "Nur oben, in der Laterne, bleibt es dunkel. „Das Feuer braucht sein Herz“, sagt Bruno leise. „Und das liegt tief im Berg.“",
        ],
    },
    Chapter {
        name: "Die ganze Insel",
        from: 10,
        pages: &[
            "Du kennst jetzt den See, die Küste, den Stollen. Die Insel ist dir vertraut geworden – und du ihr.",
            "Bruno legt eine alte Karte auf den Amboss. „Mein Vater hat es erzählt: Die Bergleute haben das Glutherz versteckt, ganz unten, auf Ebene 50.“",
            "„Ein Wächter aus Glut passt darauf auf. Wer das Herz zurückbringt, bringt das Licht zurück.“",
        ],
    },
    Chapter {
        name: "Das Glutlicht",
        from: 15,
        pages: &[
            "Du legst das Glutherz in die Laterne. Erst glimmt es nur. Dann wächst das Feuer, warm und golden, und sein Schein wandert über das Meer.",
            "Unten am Steg steht das ganze Dorf. Kuno nimmt die Mütze ab. Hanne wischt sich über die Augen. Albrecht sagt zum ersten Mal gar nichts.",
            "Weit draußen antwortet ein Licht. Dann noch eins. Die Schiffe haben Glimmbach wiedergefunden.",
            "Das Glutlicht brennt. Und der Hof am Dorfrand ist wieder ein Zuhause. Danke, dass du gekommen bist.",
        ],
    },
];

/// The chapter a story step lies in.
pub fn chapter_of(step: usize) -> usize {
    CHAPTERS.iter().rposition(|c| c.from <= step).unwrap_or(0)
}

/// A step of the first day, done one after the other, each seen done by the game itself.
pub struct GuideStep {
    pub title: &'static str,
    pub how: &'static str,
    pub need: u64,
}

pub const GUIDE: &[GuideStep] = &[
    GuideStep { title: "Ein Beet anlegen", how: "Nimm die Hacke (Platz 1) und hacke vor dem Haus drei Felder.", need: 3 },
    GuideStep { title: "Säen", how: "Nimm die Rübensamen und säe sie auf die gehackte Erde.", need: 3 },
    GuideStep { title: "Gießen", how: "Nimm die Gießkanne und gieße deine Saat. Wasser gibt es am Teich.", need: 3 },
];

/// Where the next thing to do is (the view knows the places).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    None,
    /// the fields before the house
    Field,
    Bed,
    Bin,
    Village,
    Board,
    Person(Npc),
    Mine,
    Lighthouse,
}

/// The next thing to do, as the HUD shows it.
#[derive(Clone, PartialEq, Debug)]
pub struct Objective {
    pub chapter: &'static str,
    pub title: String,
    pub how: String,
    pub progress: Option<(u64, u64)>,
    pub target: Target,
}

/// What the lighthouse needs to burn again, besides its heart.
pub const BEACON_NEEDS: [(Item, u32); 3] = [(Item::EmberHeart, 1), (Item::Wood, 50), (Item::Coal, 10)];

/// What a story step's goal asks in a few words, and where it is done.
fn how(goal: Goal) -> (&'static str, Target) {
    match goal {
        Goal::VisitVillage => ("Folge dem Weg nach Osten bis ins Dorf.", Target::Village),
        Goal::MeetPeople(_) => ("Sprich die Leute im Dorf an.", Target::Village),
        Goal::Harvest(_) => ("Jeden Morgen gießen. Was reif ist, ernten.", Target::Field),
        Goal::Ship(_) => ("Leg Ernte in die Versandkiste am Haus.", Target::Bin),
        Goal::Craft(_) => ("Menü öffnen, dann „Handwerk“.", Target::None),
        Goal::Forage(_) => ("Beeren, Kräuter, Pilze und Muscheln aufheben.", Target::None),
        Goal::Gather(..) => ("Steine mit der Spitzhacke zerschlagen.", Target::None),
        Goal::Earn(_) => ("Verkaufe Ernte, Fisch und Funde.", Target::Bin),
        Goal::Requests(_) => ("Am Aushang beim Brunnen Bitten annehmen.", Target::Board),
        Goal::Friends(_) => ("Jeden Tag reden und schenken, was jemand mag.", Target::Village),
        Goal::Fish(_) => ("Kauf bei Kuno eine Angel und wirf sie am Wasser aus.", Target::Person(Npc::Kuno)),
        Goal::MineFloor(_) => ("Zum Kupferstollen im Norden, mit dem Förderkorb hinab.", Target::Mine),
        Goal::Animals(_) => ("Bei Marta am Tierhof Stall und Tiere kaufen.", Target::Person(Npc::Marta)),
        Goal::Cook(_) => ("Haus bei Greta ausbauen, dann in der Küche kochen.", Target::Person(Npc::Greta)),
        Goal::Greenhouse => ("Bei Greta das Gewächshaus bestellen.", Target::Person(Npc::Greta)),
        Goal::Heart => ("Im Kupferstollen bis Ebene 50, den Glutwächter besiegen.", Target::Mine),
        Goal::Beacon => ("Bring Glutherz, 50 Holz und 10 Kohle zum Leuchtturm an der Küste.", Target::Lighthouse),
    }
}

impl Game {
    /// How far the first day's step is.
    pub fn guide_progress(&self) -> Option<(u64, u64)> {
        let s = GUIDE.get(self.guide as usize)?;
        let done = match self.guide {
            0 => self.farm.soil.len() as u64,
            1 => self.farm.soil.values().filter(|s| s.crop.is_some()).count() as u64,
            _ => self.farm.soil.values().filter(|s| s.crop.is_some() && s.watered).count() as u64,
        };
        Some((done.min(s.need), s.need))
    }

    /// After anything happened: is the first day's step done?
    pub(super) fn check_guide(&mut self, ev: &mut Vec<Ev>) {
        while let Some((a, b)) = self.guide_progress() {
            if a < b {
                break;
            }
            ev.push(Ev::GuideDone(self.guide));
            self.guide += 1;
        }
    }

    /// The next thing to do. There is always one until the tale is told.
    pub fn objective(&self) -> Option<Objective> {
        // (late at night nothing matters more than the bed)
        if self.clock >= 24 * 60 && self.mine.floor == 0 {
            return Some(Objective {
                chapter: "Es ist spät",
                title: "Schlafen gehen".into(),
                how: "Um 2 Uhr fällst du um. Geh ins Haus und leg dich ins Bett.".into(),
                progress: None,
                target: Target::Bed,
            });
        }
        if let (Some(s), Some(p)) = (GUIDE.get(self.guide as usize), self.guide_progress()) {
            return Some(Objective { chapter: "Der erste Tag", title: s.title.into(), how: s.how.into(), progress: Some(p), target: Target::Field });
        }
        let Some(s) = STORY.get(self.quests.story) else {
            // (the tale is told: the island stays)
            return self.beacon_lit.then(|| Objective {
                chapter: "Das Glutlicht brennt",
                title: "Dein Inselleben".into(),
                how: "Die Geschichte ist erzählt. Füll das Sammelbuch, pflege deine Freundschaften und bau den Hof aus.".into(),
                progress: None,
                target: Target::None,
            });
        };
        let chapter = CHAPTERS[chapter_of(self.quests.story)].name;
        if self.quests.story_ready {
            return Some(Objective {
                chapter,
                title: s.title.into(),
                how: format!("Geschafft! Erzähl es {}.", s.giver.name()),
                progress: None,
                target: Target::Person(s.giver),
            });
        }
        let (mut text, mut target) = how(s.goal);
        // (what is already there is not sent for again)
        match s.goal {
            Goal::Fish(_) if self.inv.has(Item::FishingRod, 1) => (text, target) = ("Stell dich mit der Angel ans Wasser und wirf sie aus.", Target::None),
            Goal::Cook(_) if self.home.level >= 1 => (text, target) = ("Koch etwas in der Küche in deinem Haus.", Target::None),
            Goal::Heart if self.mine.treasure => (text, target) = ("Das Glutherz liegt in einer deiner Truhen oder in der Fundkiste an der Haustür. Nimm es in den Rucksack.", Target::None),
            _ => {}
        }
        let progress = self.story_progress().filter(|(_, b)| *b > 1);
        Some(Objective { chapter, title: s.title.into(), how: text.into(), progress, target })
    }

    /// How far the lighthouse is: 0 dark and worn, 1 mended (the village has built), 2 its lamp waits for the
    /// heart, 3 it burns.
    pub fn beacon_stage(&self) -> u8 {
        if self.beacon_lit {
            3
        } else {
            match chapter_of(self.quests.story.min(STORY.len() - 1)) {
                0 | 1 => u8::from(self.quests.story >= CHAPTERS[2].from),
                2 => 1,
                _ => 2,
            }
        }
    }

    /// Light the beacon (at the lighthouse, with its heart and the first fire's wood and coal).
    pub(super) fn light_beacon(&mut self, ev: &mut Vec<Ev>) -> Result<(), No> {
        if self.beacon_lit {
            return no("Das Glutlicht brennt schon.");
        }
        if !STORY.get(self.quests.story).is_some_and(|s| s.goal == Goal::Beacon) {
            return no(match self.beacon_stage() {
                _ if self.inv.has(Item::EmberHeart, 1) => "Du hast das Glutherz! Zeig es zuerst Bruno, er weiß, wie man es einsetzt.",
                0 => "Der alte Leuchtturm ist dunkel und morsch. Erst muss das Dorf wieder zusammenfinden.",
                1 => "Der Turm ist geflickt. Aber oben in der Laterne fehlt das Herz.",
                _ => "Die Laterne wartet auf das Glutherz. Es liegt tief im Kupferstollen.",
            });
        }
        let missing: Vec<String> = BEACON_NEEDS.iter().filter(|(it, n)| !self.inv.has(*it, *n)).map(|(it, n)| format!("{}× {}", n.saturating_sub(self.inv.count(*it)), it.name())).collect();
        if !missing.is_empty() {
            return no(format!("Dir fehlt noch: {}.", missing.join(", ")));
        }
        for (it, n) in BEACON_NEEDS {
            self.inv.take(it, n);
        }
        self.beacon_lit = true;
        ev.push(Ev::BeaconLit);
        Ok(())
    }

    /// An old save whose miners' cache is already open gets the heart that now lies in it.
    pub(crate) fn heart_for_old_save(&mut self) {
        if self.mine.treasure && !self.beacon_lit {
            let mut ev = Vec::new();
            self.give(Stack::new(Item::EmberHeart, 1), &mut ev);
            self.seen.insert(Item::EmberHeart);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::farm::Tile;
    use crate::game::Cmd;

    #[test]
    fn the_first_day_leads_from_the_hoe_to_the_can() {
        let mut g = Game::new(3, "T", "H", 0);
        g.weather = crate::game::Weather::Sun;
        assert_eq!(g.objective().unwrap().title, "Ein Beet anlegen");
        // (clear a row and work it)
        let tiles: Vec<Tile> = (0..40).flat_map(|x| (0..40).map(move |y| (x, y))).filter(|t| g.farm.tillable(*t)).take(3).collect();
        g.selected = 0;
        let mut done = Vec::new();
        for t in &tiles {
            done.extend(g.apply(Cmd::UseOn(*t)).unwrap());
        }
        assert!(done.contains(&Ev::GuideDone(0)), "{done:?}");
        assert_eq!(g.objective().unwrap().title, "Säen");
        g.selected = 5;
        for t in &tiles {
            g.apply(Cmd::UseOn(*t)).unwrap();
        }
        assert_eq!(g.objective().unwrap().title, "Gießen");
        g.selected = 1;
        let mut done = Vec::new();
        for t in &tiles {
            done.extend(g.apply(Cmd::UseOn(*t)).unwrap());
        }
        assert!(done.contains(&Ev::GuideDone(2)));
        // (then the tale takes over, and points to the village)
        let o = g.objective().unwrap();
        assert_eq!((o.chapter, o.target), ("Der alte Hof", Target::Village));
    }

    #[test]
    fn there_is_always_a_next_thing_until_the_light_burns() {
        let mut g = Game::new(3, "T", "H", 0);
        g.guide = GUIDE.len() as u8;
        for i in 0..STORY.len() {
            g.quests.story = i;
            g.quests.story_ready = false;
            let o = g.objective().unwrap();
            assert!(!o.how.is_empty() && o.how.chars().count() <= 70, "{}: {}", o.title, o.how);
            g.quests.story_ready = true;
            assert_eq!(g.objective().unwrap().target, Target::Person(STORY[i].giver));
        }
        g.quests.story = STORY.len();
        assert!(g.objective().is_none());
        // (but late at night the bed comes first)
        g.quests.story = 2;
        g.clock = 24 * 60 + 30;
        assert_eq!(g.objective().unwrap().target, Target::Bed);
    }

    #[test]
    fn the_heart_from_the_deep_lights_the_beacon() {
        let mut g = Game::new(3, "T", "H", 0);
        g.guide = GUIDE.len() as u8;
        g.quests.story = STORY.iter().position(|s| s.goal == Goal::Heart).unwrap();
        g.clock = 10 * 60;
        assert_eq!(g.beacon_stage(), 2);
        assert!(g.apply(Cmd::LightBeacon).is_err(), "not before the heart is found");
        // (the heart lies in the miners' cache)
        g.mine.treasure = false;
        g.open_cache_for_test();
        assert_eq!(g.inv.count(Item::EmberHeart), 1);
        assert!(g.quests.story_ready);
        g.apply(Cmd::HandIn(Npc::Bruno)).unwrap();
        assert_eq!(g.inv.count(Item::EmberHeart), 1, "Bruno only looks at it");
        assert!(g.apply(Cmd::LightBeacon).is_err(), "wood and coal are missing");
        g.apply(Cmd::Pick(Item::Wood, 50)).unwrap();
        g.apply(Cmd::Pick(Item::Coal, 10)).unwrap();
        let ev = g.apply(Cmd::LightBeacon).unwrap();
        assert!(ev.contains(&Ev::BeaconLit));
        assert_eq!((g.beacon_stage(), g.inv.count(Item::EmberHeart), g.inv.count(Item::Wood)), (3, 0, 0));
        assert!(g.quests.story_ready);
        let ev = g.apply(Cmd::HandIn(Npc::Albrecht)).unwrap();
        assert!(ev.contains(&Ev::Chapter(3)), "{ev:?}");
        assert_eq!(g.quests.story, STORY.len());
        assert!(g.apply(Cmd::LightBeacon).is_err());
    }

    #[test]
    fn chapters_end_with_their_pages() {
        let mut g = Game::new(3, "T", "H", 0);
        g.guide = GUIDE.len() as u8;
        g.quests.story = CHAPTERS[1].from - 1;
        g.quests.story_ready = true;
        let ev = g.apply(Cmd::HandIn(STORY[g.quests.story].giver)).unwrap();
        assert!(ev.contains(&Ev::Chapter(0)), "{ev:?}");
        assert_eq!(chapter_of(g.quests.story), 1);
        // (every chapter starts at a step that is there, in order)
        for w in CHAPTERS.windows(2) {
            assert!(w[0].from < w[1].from && w[1].from < STORY.len());
        }
    }

    #[test]
    fn the_tale_reads_well() {
        for l in INTRO.iter().chain(CHAPTERS.iter().flat_map(|c| c.pages)) {
            assert!(l.chars().count() <= 200, "too long ({}): {l}", l.chars().count());
            assert!(!l.contains('"'), "straight quotes in {l}");
            assert_eq!(l.matches('„').count(), l.matches('“').count(), "quotes do not close in {l}");
        }
        for s in GUIDE {
            assert!(s.how.chars().count() <= 70, "{}", s.how);
        }
    }
}
