//! Talents: at level 5 and level 10 of a skill the player picks one of two, each changing how the game plays a
//! little.

use super::skills::Skill;
use super::{no, Ev, Game, No};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Talent {
    // farming
    Ackerbauer,
    Viehwirt,
    Gaertnermeister,
    Bodenkenner,
    // foraging and wood
    Sammler,
    Holzfaeller,
    Kraeuterkunde,
    Waldlaeufer,
    // mining
    Bergmann,
    Juwelier,
    Sprengmeister,
    Tiefgaenger,
    // combat
    Draufgaenger,
    Zaeh,
    Klingenmeister,
    Unverwuestlich,
    // crafting
    Sparsam,
    Haendler,
    Baumeister,
    Feinschliff,
    // husbandry
    Hirte,
    Zuechter,
    Kaeser,
    Tierfreund,
    // fishing
    Angler,
    Fischhaendler,
    Geduld,
    Meeresfreund,
}

pub struct TalentDef {
    pub skill: Skill,
    /// 5 or 10
    pub level: u8,
    pub name: &'static str,
    pub desc: &'static str,
}

impl Talent {
    pub const ALL: [Talent; 28] = [
        Talent::Ackerbauer,
        Talent::Viehwirt,
        Talent::Gaertnermeister,
        Talent::Bodenkenner,
        Talent::Sammler,
        Talent::Holzfaeller,
        Talent::Kraeuterkunde,
        Talent::Waldlaeufer,
        Talent::Bergmann,
        Talent::Juwelier,
        Talent::Sprengmeister,
        Talent::Tiefgaenger,
        Talent::Draufgaenger,
        Talent::Zaeh,
        Talent::Klingenmeister,
        Talent::Unverwuestlich,
        Talent::Sparsam,
        Talent::Haendler,
        Talent::Baumeister,
        Talent::Feinschliff,
        Talent::Hirte,
        Talent::Zuechter,
        Talent::Kaeser,
        Talent::Tierfreund,
        Talent::Angler,
        Talent::Fischhaendler,
        Talent::Geduld,
        Talent::Meeresfreund,
    ];

    pub fn def(self) -> TalentDef {
        use Skill::*;
        let (skill, level, name, desc) = match self {
            Talent::Ackerbauer => (Farming, 5, "Ackerbauer", "Feldfrüchte bringen 10 % mehr."),
            Talent::Viehwirt => (Farming, 5, "Viehwirt", "Eier, Milch und Wolle bringen 20 % mehr."),
            Talent::Gaertnermeister => (Farming, 10, "Gärtnermeister", "Ernten sind öfter von Gold-Qualität."),
            Talent::Bodenkenner => (Farming, 10, "Bodenkenner", "Hacken und Gießen kosten halb so viel Energie."),
            Talent::Sammler => (Foraging, 5, "Sammler", "Manchmal findest du zwei statt einem."),
            Talent::Holzfaeller => (Foraging, 5, "Holzfäller", "Bäume und Stämme geben mehr Holz."),
            Talent::Kraeuterkunde => (Foraging, 10, "Kräuterkunde", "Wildes Essen gibt die Hälfte mehr Energie."),
            Talent::Waldlaeufer => (Foraging, 10, "Waldläufer", "Gefundenes ist öfter von bester Qualität."),
            Talent::Bergmann => (Mining, 5, "Bergmann", "Jeder Erzbrocken gibt ein Erz mehr."),
            Talent::Juwelier => (Mining, 5, "Juwelier", "Edelsteine bringen 30 % mehr."),
            Talent::Sprengmeister => (Mining, 10, "Sprengmeister", "Die Spitzhacke kostet halb so viel Energie."),
            Talent::Tiefgaenger => (Mining, 10, "Tiefgänger", "Leitern nach unten kosten keine Energie."),
            Talent::Draufgaenger => (Combat, 5, "Draufgänger", "Dein Schwert trifft 25 % härter."),
            Talent::Zaeh => (Combat, 5, "Zäh", "Du nimmst ein Viertel weniger Schaden."),
            Talent::Klingenmeister => (Combat, 10, "Klingenmeister", "Schläge mit dem Schwert kosten keine Energie."),
            Talent::Unverwuestlich => (Combat, 10, "Unverwüstlich", "Plus 40 Gesundheit."),
            Talent::Sparsam => (Crafting, 5, "Sparsam", "Rezepte brauchen ein Fünftel weniger Holz und Stein."),
            Talent::Haendler => (Crafting, 5, "Händler", "Läden zahlen dir 15 % mehr."),
            Talent::Baumeister => (Crafting, 10, "Baumeister", "Hof-Gebäude kosten 25 % weniger."),
            Talent::Feinschliff => (Crafting, 10, "Feinschliff", "Werkzeug-Verbesserungen kosten halb so viel."),
            Talent::Hirte => (Husbandry, 5, "Hirte", "Tiere mögen dich doppelt so schnell."),
            Talent::Zuechter => (Husbandry, 5, "Züchter", "Tiere bekommen doppelt so oft Nachwuchs."),
            Talent::Kaeser => (Husbandry, 10, "Käser", "Tierprodukte sind öfter von Gold-Qualität."),
            Talent::Tierfreund => (Husbandry, 10, "Tierfreund", "Tiere werden nie traurig, wenn du sie einen Tag vergisst."),
            Talent::Angler => (Fishing, 5, "Angler", "Fische beißen schneller."),
            Talent::Fischhaendler => (Fishing, 5, "Fischhändler", "Fisch bringt 25 % mehr."),
            Talent::Geduld => (Fishing, 10, "Geduld", "Große Fische entkommen seltener."),
            Talent::Meeresfreund => (Fishing, 10, "Meeresfreund", "Manchmal hängt ein Schatz am Haken."),
        };
        TalentDef { skill, level, name, desc }
    }

    /// The two to choose from for this skill at this level.
    pub fn choices(skill: Skill, level: u8) -> Vec<Talent> {
        Talent::ALL.iter().copied().filter(|t| t.def().skill == skill && t.def().level == level).collect()
    }
}

impl Game {
    pub fn has_talent(&self, t: Talent) -> bool {
        self.talents.contains(&t)
    }

    /// A choice the player has yet to make: the skill and the level.
    pub fn talent_due(&self) -> Option<(Skill, u8)> {
        for s in Skill::ALL {
            for l in [5u8, 10] {
                if self.skills.level(s) >= l && !Talent::choices(s, l).iter().any(|t| self.has_talent(*t)) {
                    return Some((s, l));
                }
            }
        }
        None
    }

    pub(super) fn choose_talent(&mut self, t: Talent, ev: &mut Vec<Ev>) -> Result<(), No> {
        let d = t.def();
        if self.talent_due() != Some((d.skill, d.level)) && !(self.skills.level(d.skill) >= d.level && !Talent::choices(d.skill, d.level).iter().any(|x| self.has_talent(*x))) {
            return no("Dieses Talent kannst du jetzt nicht wählen.");
        }
        self.talents.push(t);
        if t == Talent::Unverwuestlich {
            self.max_health += 40.0;
            self.health += 40.0;
        }
        ev.push(Ev::TalentChosen(t));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn two_choices_at_each_step() {
        for s in Skill::ALL {
            for l in [5, 10] {
                assert_eq!(Talent::choices(s, l).len(), 2, "{s:?} {l}");
            }
        }
    }

    #[test]
    fn a_talent_comes_at_level_five() {
        let mut g = Game::new(1, "T", "H", 0);
        assert_eq!(g.talent_due(), None);
        assert!(g.apply(Cmd::ChooseTalent(Talent::Bergmann)).is_err());
        g.skills.add(Skill::Mining, 2200);
        assert_eq!(g.talent_due(), Some((Skill::Mining, 5)));
        assert!(g.apply(Cmd::ChooseTalent(Talent::Sprengmeister)).is_err(), "a level-ten talent");
        g.apply(Cmd::ChooseTalent(Talent::Bergmann)).unwrap();
        assert_eq!(g.talent_due(), None);
        assert!(g.apply(Cmd::ChooseTalent(Talent::Juwelier)).is_err(), "only one of the two");
    }
}
