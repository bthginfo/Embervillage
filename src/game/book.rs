//! The collection book: every crop, find, fish, ore, gem, good and dish the player has ever held. Filling it pays.

use super::items::{Cat, Item};
use super::{Ev, Game};

/// What belongs in the book.
pub fn collectible(i: Item) -> bool {
    matches!(i.cat(), Cat::Crop | Cat::Forage | Cat::Fish | Cat::Ore | Cat::Bar | Cat::Gem | Cat::Animal | Cat::Artisan | Cat::Food | Cat::Loot)
}

/// The book's pages: everything collectible, in the order of the item list.
pub fn pages() -> Vec<Item> {
    Item::ALL.iter().copied().filter(|i| collectible(*i)).collect()
}

/// Where an unknown page may be found: a hint, never the whole answer.
pub fn hint(i: Item) -> &'static str {
    match i {
        Item::Goldfin => "Nur im Sommer im Spiegelsee, ab Angeln Stufe 5.",
        Item::Salmon => "Beißt im Herbst – nicht im Teich.",
        Item::Eel => "Kommt nachts oder bei Regen an den Haken.",
        Item::EmberOre => "Ganz tief in der Mine, ab Ebene 35. Nur mit guter Spitzhacke.",
        Item::EmberCore => "Manche Wesen tragen ihn in sich, ab Ebene 30.",
        Item::Honey => "Aus dem Bienenhaus – nicht im Winter.",
        _ => match i.cat() {
            Cat::Crop => "Auf dem Feld anbauen. Saatgut gibt es bei Hanne, je nach Jahreszeit.",
            Cat::Forage => "Wächst wild: in Wald, Wiese, Moor oder am Strand. Jede Jahreszeit hat andere Funde.",
            Cat::Fish => "Mit der Angel an Teich, See oder Meer. Jahreszeit und Wetter ändern, was beißt.",
            Cat::Ore => "In der Mine aus dem Fels schlagen.",
            Cat::Bar => "Fünf Erz im Schmelzofen schmelzen.",
            Cat::Gem => "In der Mine – die schönen erst tief unten.",
            Cat::Animal => "Von deinen Tieren. Wer gut gepflegt wird, gibt Besseres.",
            Cat::Artisan => "Aus einem Gerät: Einmachglas, Käsepresse, Webstuhl, Mühle oder Bienenhaus.",
            Cat::Food => "In der eigenen Küche kochen (Hausausbau beim Schreiner).",
            Cat::Loot => "Lassen die Wesen in der Mine fallen.",
            _ => "",
        },
    }
}

/// At these shares of the book (in percent) the village pays.
pub const MILESTONES: [(u32, u64); 5] = [(10, 500), (25, 1500), (50, 4000), (75, 8000), (100, 20000)];

impl Game {
    /// How many pages are filled, of how many.
    pub fn book_progress(&self) -> (u32, u32) {
        let all = pages();
        (all.iter().filter(|i| self.seen.contains(i)).count() as u32, all.len() as u32)
    }

    /// A game from before the book: what lies in the backpack and the chests fills it, and the milestones
    /// already reached are paid at once, without a note for every page.
    pub fn fill_book_from_old_save(&mut self) {
        if !self.seen.is_empty() {
            return;
        }
        let held = self.inv.slots.iter().flatten().chain(self.farm.chests.values().flatten().flatten()).map(|s| s.item);
        self.seen.extend(held.filter(|i| collectible(*i)));
        let (have, all) = self.book_progress();
        while let Some(&(pct, money)) = MILESTONES.get(self.book_paid as usize) {
            if have * 100 < pct * all {
                break;
            }
            self.book_paid += 1;
            self.money += money;
            self.stats.earned += money;
        }
    }

    /// After every command: what is new in the backpack goes into the book; a milestone pays.
    pub(super) fn note_seen(&mut self, ev: &mut Vec<Ev>) {
        let new: Vec<Item> = self.inv.slots.iter().flatten().map(|s| s.item).filter(|i| collectible(*i) && !self.seen.contains(i)).collect();
        if new.is_empty() {
            return;
        }
        let fresh: Vec<Item> = new.into_iter().filter(|i| self.seen.insert(*i)).collect();
        // (many at once, e.g. after loading an old game: one note)
        if fresh.len() > 2 {
            ev.push(Ev::DiscoveredMany(fresh.len() as u32));
        } else {
            ev.extend(fresh.into_iter().map(Ev::Discovered));
        }
        let (have, all) = self.book_progress();
        while let Some(&(pct, money)) = MILESTONES.get(self.book_paid as usize) {
            if have * 100 < pct * all {
                break;
            }
            self.book_paid += 1;
            self.money += money;
            self.stats.earned += money;
            ev.push(Ev::Money(money as i64));
            ev.push(Ev::Note(format!("Sammelbuch zu {pct} % voll! Der Bürgermeister schickt {money} Taler.")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn the_book_fills_and_pays() {
        let mut g = Game::new(4, "T", "H", 0);
        let ev = g.apply(Cmd::Pick(Item::Turnip, 1)).unwrap();
        assert!(ev.contains(&Ev::Discovered(Item::Turnip)));
        assert!(!g.apply(Cmd::Pick(Item::Turnip, 1)).unwrap().contains(&Ev::Discovered(Item::Turnip)), "once only");
        assert!(!g.seen.contains(&Item::Hoe), "tools are no pages");
        let (_, all) = g.book_progress();
        let money = g.money;
        // a tenth of the book
        let mut slot = 0;
        for i in pages().into_iter().take((all as usize).div_ceil(10)) {
            g.inv.slots[29 - slot % 20] = Some(crate::game::items::Stack::new(i, 1));
            slot += 1;
            let _ = g.apply(Cmd::Select(0));
        }
        assert!(g.money >= money + 500);
    }

    #[test]
    fn an_old_game_gets_its_book_filled_quietly() {
        let mut g = Game::new(4, "T", "H", 0);
        g.inv.slots[5] = Some(crate::game::items::Stack::new(Item::Trout, 1));
        g.farm.chests.insert((1, 1), vec![Some(crate::game::items::Stack::new(Item::CopperOre, 3))]);
        g.fill_book_from_old_save();
        assert!(g.seen.contains(&Item::Trout) && g.seen.contains(&Item::CopperOre));
        let ev = g.apply(Cmd::Select(0)).unwrap();
        assert!(!ev.iter().any(|e| matches!(e, Ev::Discovered(_) | Ev::DiscoveredMany(_))), "no flood of notes after loading");
    }
}
