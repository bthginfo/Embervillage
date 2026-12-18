//! Favours among friends: once someone likes the player (three hearts, later six), they ask for something of their own.
//! Bringing it gives money, things and sometimes a recipe they share.

use super::items::{Item, Stack};
use super::village::Npc;
use super::{no, Ev, Game, No};

/// A favour one villager asks of a friend.
pub struct Favor {
    /// how a save remembers it (never change one)
    pub id: &'static str,
    pub giver: Npc,
    /// the hearts it takes before they ask
    pub hearts: u32,
    pub title: &'static str,
    pub text: &'static str,
    pub needs: &'static [(Item, u32)],
    pub money: u64,
    pub items: &'static [(Item, u32)],
    /// a cooking recipe they teach
    pub recipe: Option<Item>,
}

pub const FAVORS: &[Favor] = &[
    Favor { id: "hanne3", giver: Npc::Hanne, hearts: 3, title: "Frisch aus dem Garten", text: "Ich möchte im Laden einmal richtig schönen Blumenkohl anbieten. Hast du welchen auf dem Feld?", needs: &[(Item::Cauliflower, 3)], money: 900, items: &[], recipe: Some(Item::VeggieSoup) },
    Favor { id: "hanne6", giver: Npc::Hanne, hearts: 6, title: "Eingemachtes fürs Regal", text: "Im Winter fragen alle nach Marmelade. Ich bräuchte ein paar volle Gläser.", needs: &[(Item::Jam, 4)], money: 1800, items: &[(Item::PreservesJar, 2)], recipe: None },
    Favor { id: "bruno3", giver: Npc::Bruno, hearts: 3, title: "Kupfer für die Esse", text: "Ich will neue Beschläge schmieden und hab kein Kupfer mehr. Fünf Barren, dann gehört dir mein Eisen.", needs: &[(Item::CopperBar, 5)], money: 1200, items: &[(Item::IronBar, 3)], recipe: None },
    Favor { id: "bruno6", giver: Npc::Bruno, hearts: 6, title: "Glutkerne", text: "Tief in der Mine, ab Ebene 30, tragen manche Wesen einen Glutkern in sich. Damit will ich meine Esse anfeuern.", needs: &[(Item::EmberCore, 3)], money: 6000, items: &[(Item::EmberBar, 2)], recipe: None },
    Favor { id: "greta3", giver: Npc::Greta, hearts: 3, title: "Feines Holz", text: "Ich baue an einem Schrank und brauche Hartholz von alten Stümpfen.", needs: &[(Item::Hardwood, 15)], money: 800, items: &[(Item::BigShelf, 1)], recipe: None },
    Favor { id: "greta6", giver: Npc::Greta, hearts: 6, title: "Ein Tisch für alle", text: "Fürs nächste Dorffest soll ein langer Tisch mit Decke her. Ich brauche Stoff und viel Hartholz.", needs: &[(Item::Cloth, 2), (Item::Hardwood, 30)], money: 2500, items: &[(Item::LongTable, 1)], recipe: None },
    Favor { id: "ole3", giver: Npc::Ole, hearts: 3, title: "Pilzzeit", text: "Meine Pilzpfanne soll noch besser werden. Bring mir frische Steinpilze aus dem Wald, dann verrate ich dir das Rezept.", needs: &[(Item::Porcini, 4)], money: 700, items: &[], recipe: Some(Item::MushroomPan) },
    Favor { id: "ole6", giver: Npc::Ole, hearts: 6, title: "Eintopf für den Stammtisch", text: "Der Stammtisch hat Hunger. Drei Töpfe Fischeintopf, und ich schenk dir mein altes Fass.", needs: &[(Item::FishStew, 3)], money: 2400, items: &[(Item::Keg, 1)], recipe: None },
    Favor { id: "marta3", giver: Npc::Marta, hearts: 3, title: "Ein Korb Eier", text: "Ich backe für den Markt und meine Hühner kommen nicht nach. Zehn Eier wären ein Segen.", needs: &[(Item::Egg, 10)], money: 900, items: &[(Item::Hay, 40)], recipe: Some(Item::StrawberryCake) },
    Favor { id: "marta6", giver: Npc::Marta, hearts: 6, title: "Käse für den Markt", text: "Ein Stand mit Hofkäse – das wäre was. Bringst du mir guten Käse?", needs: &[(Item::Cheese, 5)], money: 2600, items: &[], recipe: Some(Item::PumpkinSoup) },
    Favor { id: "albrecht3", giver: Npc::Albrecht, hearts: 3, title: "Für die Chronik", text: "Ich schreibe eine Chronik von Glimmbach. Für den Einband wünsche ich mir Edelsteine aus dem Berg.", needs: &[(Item::Quartz, 3), (Item::Amethyst, 1)], money: 1500, items: &[(Item::Banner, 1)], recipe: None },
    Favor { id: "lina3", giver: Npc::Lina, hearts: 3, title: "Muscheln für meine Sammlung", text: "Ich sammle Muscheln von der Sonnenküste. Fünf schöne hätte ich gern!", needs: &[(Item::Seashell, 5)], money: 400, items: &[(Item::Bottles, 1), (Item::PottedPlant, 1)], recipe: None },
    Favor { id: "kuno3", giver: Npc::Kuno, hearts: 3, title: "Forellen für den Winter", text: "Ich räuchere Fisch für den Winter. Bring mir Forellen – die beißen in Teich und See.", needs: &[(Item::Trout, 3)], money: 600, items: &[], recipe: Some(Item::FishStew) },
    Favor { id: "kuno6", giver: Npc::Kuno, hearts: 6, title: "Die Goldflosse", text: "Seit vierzig Jahren jage ich sie: die Goldflosse im Spiegelsee. Nur im Sommer, und erst wer gut angelt (ab Angeln Stufe 5), bekommt sie an den Haken.", needs: &[(Item::Goldfin, 1)], money: 8000, items: &[(Item::Coins, 1)], recipe: None },
    Favor { id: "selma3", giver: Npc::Selma, hearts: 3, title: "Kräuter für den Winter", text: "Ich trockne Kamille für Tee. Bringst du mir ein paar Blüten?", needs: &[(Item::Chamomile, 5)], money: 500, items: &[(Item::Tea, 4)], recipe: None },
    Favor { id: "selma6", giver: Npc::Selma, hearts: 6, title: "Seltene Morcheln", text: "Ich will Morcheln trocknen. Die findest du im Frühling und Herbst im Wald – mit etwas Glück.", needs: &[(Item::Morel, 3)], money: 1500, items: &[], recipe: Some(Item::BerryTart) },
    // (added later: always at the end, the ids stay)
    Favor { id: "albrecht6", giver: Npc::Albrecht, hearts: 6, title: "Eine Glocke fürs Rathaus", text: "Die alte Rathausglocke hat einen Sprung. Mit zwei Goldbarren lässt Bruno sie neu gießen.", needs: &[(Item::GoldBar, 2)], money: 3000, items: &[(Item::BannerBlue, 1)], recipe: None },
    Favor { id: "lina6", giver: Npc::Lina, hearts: 6, title: "Honig für Oma", text: "Meine Oma sagt, Honig hilft gegen alles. Bringst du mir zwei Gläser? Psst, es ist eine Überraschung!", needs: &[(Item::Honey, 2)], money: 1200, items: &[(Item::Pumpkinlamp, 1)], recipe: None },
];

impl Game {
    /// Good friends (five hearts) now and then leave something at the door in the morning: one a morning at most.
    pub(super) fn friends_morning(&mut self, ev: &mut Vec<Ev>) {
        let mut r = self.rng(0xF41E ^ self.day as u64);
        let friends: Vec<Npc> = self.bonds.iter().filter(|(_, b)| b.hearts() >= 5).map(|(n, _)| *n).collect();
        for n in friends {
            // (closer friends think of you more often)
            if !r.chance(if self.bond(n).hearts() >= 7 { 0.15 } else { 0.08 }) {
                continue;
            }
            let likes: Vec<Item> = n.def().likes.iter().copied().filter(|i| i.sellable() && !i.is_tool()).collect();
            if likes.is_empty() {
                continue;
            }
            let it = *r.pick(&likes);
            let count = if it.def().sell < 50 { 3 } else { 1 };
            self.give(Stack::new(it, count), ev);
            ev.push(Ev::Note(format!("{} hat dir heute früh etwas geschenkt: {count}× {}.", n.name(), it.name())));
            break;
        }
    }

    /// Can the player already cook this?
    pub fn knows_recipe(&self, dish: Item) -> bool {
        super::home::COOKING.iter().any(|r| r.out == dish && r.known(self))
    }

    /// What a favour pays, in words ("900 Taler + Rezept: Gemüsesuppe").
    pub fn favor_reward_text(&self, i: usize) -> String {
        let f = &FAVORS[i];
        let mut t = format!("{} Taler", f.money);
        for (it, c) in f.items {
            t += &format!(" + {c}× {}", it.name());
        }
        if let Some(r) = f.recipe {
            t += &if self.knows_recipe(r) { format!(" + 2× {}", r.name()) } else { format!(" + Rezept: {}", r.name()) };
        }
        t
    }

    fn favor_done(&self, i: usize) -> bool {
        self.quests.favors_done.iter().any(|d| d == FAVORS[i].id)
    }

    /// The favours friends ask now (hearts reached, not yet done), as indices into [`FAVORS`].
    pub fn favors_open(&self) -> Vec<usize> {
        FAVORS
            .iter()
            .enumerate()
            .filter(|(i, f)| !self.favor_done(*i) && self.bonds.get(&f.giver).is_some_and(|b| b.hearts() >= f.hearts))
            // (one at a time from each person: the earlier first)
            .filter(|(i, f)| !FAVORS[..*i].iter().enumerate().any(|(j, g)| g.giver == f.giver && !self.favor_done(j)))
            .map(|(i, _)| i)
            .collect()
    }

    /// Has the player everything for this favour?
    pub fn favor_ready(&self, i: usize) -> bool {
        FAVORS[i].needs.iter().all(|(it, n)| self.inv.count(*it) >= *n)
    }

    /// The favour this person can be given now, if any.
    pub fn favor_to_hand_in(&self, n: Npc) -> Option<usize> {
        self.favors_open().into_iter().find(|i| FAVORS[*i].giver == n && self.favor_ready(*i))
    }

    pub(super) fn hand_in_favor(&mut self, i: usize, ev: &mut Vec<Ev>) -> Result<(), No> {
        let f = &FAVORS[i];
        if !f.items.iter().all(|(it, c)| self.inv.room_for(Stack::new(*it, *c)) >= *c) {
            return no("Mach erst Platz im Rucksack für die Belohnung.");
        }
        for (it, n) in f.needs {
            self.inv.take(*it, *n);
        }
        self.money += f.money;
        self.stats.earned += f.money;
        ev.push(Ev::Money(f.money as i64));
        for (it, c) in f.items {
            self.give(Stack::new(*it, *c), ev);
        }
        if let Some(r) = f.recipe {
            if self.knows_recipe(r) {
                // (known already: a taste of it instead)
                self.give(Stack::new(r, 2), ev);
                ev.push(Ev::Note(format!("{} schenkt dir zwei Portionen {}.", f.giver.name(), r.name())));
            } else {
                self.learned.push(r);
                ev.push(Ev::Note(format!("{} zeigt dir das Rezept: {}.", f.giver.name(), r.name())));
            }
        }
        self.quests.favors_done.push(f.id.to_string());
        self.befriend(f.giver, 120);
        ev.push(Ev::QuestDone(f.title, f.money));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn friends_ask_favors_and_teach_recipes() {
        let mut g = Game::new(9, "T", "H", 0);
        assert!(g.favors_open().is_empty(), "strangers ask nothing");
        g.bonds.entry(Npc::Kuno).or_default().points = 3 * super::super::village::HEART;
        let open = g.favors_open();
        assert_eq!(open.len(), 1);
        let i = open[0];
        assert_eq!(FAVORS[i].title, "Forellen für den Winter");
        assert!(!g.can_hand_in(Npc::Kuno));
        g.apply(Cmd::Pick(Item::Trout, 3)).unwrap();
        assert!(g.can_hand_in(Npc::Kuno));
        let money = g.money;
        g.apply(Cmd::HandIn(Npc::Kuno)).unwrap();
        assert_eq!(g.money, money + FAVORS[i].money);
        assert!(g.learned.contains(&Item::FishStew));
        assert!(!g.inv.has(Item::Trout, 1));
        // the next one waits for six hearts
        assert!(g.favors_open().iter().all(|j| FAVORS[*j].giver != Npc::Kuno || g.bond(Npc::Kuno).hearts() >= 6));
    }

    #[test]
    fn a_new_wish_is_announced_and_a_known_recipe_becomes_dishes() {
        let mut g = Game::new(9, "T", "H", 0);
        g.bonds.entry(Npc::Kuno).or_default().points = 3 * super::super::village::HEART - 5;
        let ev = g.apply(Cmd::Talk(Npc::Kuno)).unwrap();
        assert!(ev.contains(&Ev::FavorOffered(Npc::Kuno)), "{ev:?}");
        // fishing level 3 teaches the stew anyway: then the reward is two pots of it
        g.skills.add(crate::game::skills::Skill::Fishing, 100_000);
        assert!(g.knows_recipe(Item::FishStew));
        assert!(g.favor_reward_text(g.favors_open()[0]).contains("2× Fischeintopf"));
        g.apply(Cmd::Pick(Item::Trout, 3)).unwrap();
        g.apply(Cmd::HandIn(Npc::Kuno)).unwrap();
        assert!(g.inv.has(Item::FishStew, 2));
    }

    #[test]
    fn wish_ids_are_unique() {
        for (i, f) in FAVORS.iter().enumerate() {
            assert!(FAVORS[..i].iter().all(|g| g.id != f.id), "{}", f.id);
        }
    }
}
