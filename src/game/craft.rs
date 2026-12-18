//! Making things from what one has: the recipes, what they need, and when they are learnt.

use super::items::{Item, Stack};
use super::skills::Skill;
use super::{no, Ev, Game, No};

pub struct Recipe {
    pub out: Item,
    pub count: u32,
    pub needs: &'static [(Item, u32)],
    /// learnt at this level of this skill (None: known from the start)
    pub learn: Option<(Skill, u8)>,
}

pub const RECIPES: &[Recipe] = &[
    Recipe { out: Item::Chest, count: 1, needs: &[(Item::Wood, 50)], learn: None },
    Recipe { out: Item::WoodPath, count: 5, needs: &[(Item::Wood, 2)], learn: None },
    Recipe { out: Item::StonePath, count: 5, needs: &[(Item::Stone, 2)], learn: None },
    Recipe { out: Item::Fence, count: 4, needs: &[(Item::Wood, 4)], learn: None },
    Recipe { out: Item::Fertilizer, count: 3, needs: &[(Item::Fiber, 3), (Item::Sap, 1)], learn: None },
    Recipe { out: Item::Scarecrow, count: 1, needs: &[(Item::Wood, 25), (Item::Fiber, 10), (Item::Coal, 1)], learn: Some((Skill::Farming, 1)) },
    Recipe { out: Item::Sprinkler, count: 1, needs: &[(Item::CopperBar, 1), (Item::Stone, 10)], learn: Some((Skill::Farming, 2)) },
    Recipe { out: Item::Lantern, count: 1, needs: &[(Item::Wood, 10), (Item::Coal, 1), (Item::Sap, 2)], learn: Some((Skill::Foraging, 1)) },
    Recipe { out: Item::Furnace, count: 1, needs: &[(Item::Stone, 30), (Item::CopperOre, 15), (Item::Clay, 2)], learn: Some((Skill::Mining, 1)) },
    Recipe { out: Item::PreservesJar, count: 1, needs: &[(Item::Wood, 40), (Item::Stone, 30), (Item::Coal, 5)], learn: Some((Skill::Farming, 3)) },
    Recipe { out: Item::Mill, count: 1, needs: &[(Item::Stone, 40), (Item::Hardwood, 5)], learn: Some((Skill::Farming, 4)) },
    Recipe { out: Item::CheesePress, count: 1, needs: &[(Item::Wood, 45), (Item::Stone, 45), (Item::CopperBar, 1)], learn: Some((Skill::Husbandry, 2)) },
    Recipe { out: Item::Loom, count: 1, needs: &[(Item::Wood, 60), (Item::Fiber, 30), (Item::Hardwood, 2)], learn: Some((Skill::Husbandry, 4)) },
    Recipe { out: Item::BeeHouse, count: 1, needs: &[(Item::Wood, 40), (Item::Coal, 4), (Item::IronBar, 1)], learn: Some((Skill::Foraging, 3)) },
    Recipe { out: Item::GoodSprinkler, count: 1, needs: &[(Item::IronBar, 1), (Item::GoldBar, 1), (Item::Quartz, 1)], learn: Some((Skill::Farming, 6)) },
    Recipe { out: Item::Crate, count: 1, needs: &[(Item::Wood, 15)], learn: Some((Skill::Crafting, 1)) },
    Recipe { out: Item::Stool, count: 1, needs: &[(Item::Wood, 12)], learn: Some((Skill::Crafting, 1)) },
    Recipe { out: Item::Chair, count: 1, needs: &[(Item::Wood, 20), (Item::Fiber, 5)], learn: Some((Skill::Crafting, 2)) },
    Recipe { out: Item::Table, count: 1, needs: &[(Item::Wood, 35), (Item::Hardwood, 2)], learn: Some((Skill::Crafting, 2)) },
    Recipe { out: Item::Shelf, count: 1, needs: &[(Item::Wood, 30), (Item::Hardwood, 3)], learn: Some((Skill::Crafting, 3)) },
    Recipe { out: Item::Barrel, count: 1, needs: &[(Item::Wood, 25), (Item::CopperBar, 1)], learn: Some((Skill::Crafting, 3)) },
    Recipe { out: Item::PottedPlant, count: 1, needs: &[(Item::Clay, 3), (Item::Fiber, 10)], learn: Some((Skill::Crafting, 4)) },
    Recipe { out: Item::Candles, count: 1, needs: &[(Item::CopperBar, 1), (Item::Sap, 5)], learn: Some((Skill::Crafting, 4)) },
    Recipe { out: Item::BigShelf, count: 1, needs: &[(Item::Hardwood, 10), (Item::Wood, 40)], learn: Some((Skill::Crafting, 5)) },
    Recipe { out: Item::LongTable, count: 1, needs: &[(Item::Hardwood, 12), (Item::Cloth, 1)], learn: Some((Skill::Crafting, 6)) },
    Recipe { out: Item::BigBed, count: 1, needs: &[(Item::Hardwood, 15), (Item::Cloth, 2), (Item::Wool, 2)], learn: Some((Skill::Crafting, 7)) },
];

impl Recipe {
    pub fn known(&self, g: &Game) -> bool {
        self.learn.is_none_or(|(s, l)| g.skills.level(s) >= l) || g.learned.contains(&self.out)
    }
    /// What it needs for this player (a thrifty one needs less wood and stone).
    pub fn needs_for(&self, g: &Game) -> Vec<(Item, u32)> {
        let thrifty = g.has_talent(super::talents::Talent::Sparsam);
        self.needs.iter().map(|(i, n)| (*i, if thrifty && matches!(i, Item::Wood | Item::Stone) { (*n * 4).div_ceil(5) } else { *n })).collect()
    }
    pub fn affordable(&self, g: &Game) -> bool {
        self.needs_for(g).iter().all(|(i, n)| g.inv.has(*i, *n))
    }
}

pub fn recipe(out: Item) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.out == out)
}

impl Game {
    pub(super) fn craft(&mut self, out: Item, ev: &mut Vec<Ev>) -> Result<(), No> {
        let Some(r) = recipe(out) else { return no("Dafür gibt es kein Rezept.") };
        if !r.known(self) {
            let (s, l) = r.learn.expect("learn");
            return no(format!("Das lernst du mit {} Stufe {}.", s.name(), l));
        }
        if !r.affordable(self) {
            return no("Dafür fehlt dir noch Material.");
        }
        let st = Stack::new(out, r.count);
        // (the materials leave room too: check with them taken)
        let mut trial = self.inv.clone();
        let needs = r.needs_for(self);
        for (i, n) in &needs {
            trial.take(*i, *n);
        }
        if trial.room_for(st) < r.count {
            return no("Dein Rucksack ist voll.");
        }
        self.inv = trial;
        self.give(st, ev);
        self.stats.crafted += 1;
        ev.push(Ev::Crafted(out));
        let xp = 4 + needs.iter().map(|(_, n)| n).sum::<u32>() / 6;
        self.xp(Skill::Crafting, xp, ev);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn a_chest_from_wood() {
        let mut g = Game::new(1, "T", "H", 0);
        assert!(g.apply(Cmd::Craft(Item::Chest)).is_err());
        g.inv.add(Stack::new(Item::Wood, 60));
        g.apply(Cmd::Craft(Item::Chest)).unwrap();
        assert_eq!(g.inv.count(Item::Chest), 1);
        assert_eq!(g.inv.count(Item::Wood), 10);
        assert_eq!(g.stats.crafted, 1);
    }

    #[test]
    fn recipes_are_learnt_with_skill() {
        let mut g = Game::new(1, "T", "H", 0);
        g.inv.add(Stack::new(Item::Wood, 99));
        g.inv.add(Stack::new(Item::Fiber, 20));
        g.inv.add(Stack::new(Item::Coal, 2));
        assert!(g.apply(Cmd::Craft(Item::Scarecrow)).is_err());
        g.skills.add(Skill::Farming, 100);
        g.apply(Cmd::Craft(Item::Scarecrow)).unwrap();
    }

    #[test]
    fn every_recipe_makes_something_new() {
        for r in RECIPES {
            assert!(r.needs.iter().all(|(i, _)| *i != r.out), "{:?}", r.out);
            assert!(r.count >= 1);
        }
    }
}
