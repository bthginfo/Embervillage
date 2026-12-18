//! What the player gets better at by doing it: seven skills, each with ten levels.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Skill {
    Farming,
    Foraging,
    Mining,
    Combat,
    Crafting,
    Husbandry,
    Fishing,
}

impl Skill {
    pub const ALL: [Skill; 7] = [Skill::Farming, Skill::Foraging, Skill::Mining, Skill::Combat, Skill::Crafting, Skill::Husbandry, Skill::Fishing];
    pub fn name(self) -> &'static str {
        match self {
            Skill::Farming => "Landwirtschaft",
            Skill::Foraging => "Sammeln & Holz",
            Skill::Mining => "Bergbau",
            Skill::Combat => "Kampf",
            Skill::Crafting => "Handwerk",
            Skill::Husbandry => "Tierzucht",
            Skill::Fishing => "Angeln",
        }
    }
    pub fn idx(self) -> usize {
        Skill::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// The experience needed for each level (level 1 at 100, level 10 at 15000).
pub const LEVEL_XP: [u32; 10] = [100, 380, 770, 1300, 2150, 3300, 4800, 6900, 10000, 15000];

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub struct Skills {
    pub xp: [u32; 7],
}

impl Skills {
    pub fn xp_of(&self, s: Skill) -> u32 {
        self.xp[s.idx()]
    }
    pub fn level(&self, s: Skill) -> u8 {
        LEVEL_XP.iter().filter(|t| self.xp[s.idx()] >= **t).count() as u8
    }
    /// Add experience; the new level if one was reached.
    pub fn add(&mut self, s: Skill, n: u32) -> Option<u8> {
        let before = self.level(s);
        self.xp[s.idx()] = self.xp[s.idx()].saturating_add(n);
        let after = self.level(s);
        (after > before).then_some(after)
    }
    /// Progress toward the next level, 0..1.
    pub fn progress(&self, s: Skill) -> f32 {
        let l = self.level(s) as usize;
        if l >= 10 {
            return 1.0;
        }
        let lo = if l == 0 { 0 } else { LEVEL_XP[l - 1] };
        let hi = LEVEL_XP[l];
        (self.xp[s.idx()] - lo) as f32 / (hi - lo) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_come_at_their_thresholds() {
        let mut s = Skills::default();
        assert_eq!(s.level(Skill::Farming), 0);
        assert_eq!(s.add(Skill::Farming, 99), None);
        assert_eq!(s.add(Skill::Farming, 1), Some(1));
        assert_eq!(s.add(Skill::Farming, 20000), Some(10));
        assert_eq!(s.progress(Skill::Farming), 1.0);
        assert_eq!(s.level(Skill::Mining), 0);
    }
}
