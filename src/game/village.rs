//! The people of Glimmbach: who they are, where they are at what hour, what they say, what they like, and how well
//! the player knows them.

use super::items::{Cat, Item};
use super::Game;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Npc {
    Hanne,
    Bruno,
    Greta,
    Ole,
    Marta,
    Albrecht,
    Lina,
    Kuno,
    Selma,
}

/// Where someone is (the world turns it into a place).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spot {
    /// at home (indoors at night: not to be met)
    Home,
    /// at work, before the door of their workplace
    Work,
    /// on the village square
    Square,
    /// in front of the tavern
    Tavern,
    /// on the pier at the coast
    Pier,
    /// at the lake's shore
    Lake,
    /// at the edge of the forest
    Forest,
    /// asleep: not out
    Asleep,
}

impl Spot {
    pub fn outside(self) -> bool {
        self != Spot::Asleep
    }
}

pub struct NpcDef {
    pub name: &'static str,
    /// what they do, for the panel
    pub role: &'static str,
    pub loves: &'static [Item],
    pub likes: &'static [Item],
    pub hates: &'static [Item],
    /// lines on any day
    pub lines: &'static [&'static str],
    /// one line for each season (spring, summer, autumn, winter)
    pub season_lines: [&'static str; 4],
    /// lines once they are friends (3 hearts and more)
    pub friend_lines: &'static [&'static str],
    /// the first words
    pub hello: &'static str,
}

impl Npc {
    pub const ALL: [Npc; 9] = [Npc::Hanne, Npc::Bruno, Npc::Greta, Npc::Ole, Npc::Marta, Npc::Albrecht, Npc::Lina, Npc::Kuno, Npc::Selma];

    pub fn name(self) -> &'static str {
        self.def().name
    }

    pub fn def(self) -> &'static NpcDef {
        match self {
            Npc::Hanne => &NpcDef {
                name: "Hanne",
                role: "Gemischtwaren",
                loves: &[Item::StrawberryCake, Item::Cauliflower, Item::Chamomile],
                likes: &[Item::Strawberry, Item::Tea, Item::Dandelion, Item::Jam],
                hates: &[Item::Slime, Item::Bone],
                hello: "Ach, du hast den alten Hof übernommen! Willkommen in Glimmbach. Samen gibt's bei mir, immer passend zur Jahreszeit.",
                lines: &[
                    "Wer früh sät, erntet früh. Sagt meine Mutter. Und die hatte meistens recht.",
                    "Der Laden hat von neun bis fünf auf. Sonntags ruhe ich mich aus.",
                    "Hast du schon den Aushang am Brunnen gesehen? Da suchen immer Leute Hilfe.",
                    "Was in der Versandkiste landet, holt nachts der Fuhrmann ab. Frag mich nicht, wann der schläft.",
                    "Gießen nicht vergessen! Ohne Wasser wächst nichts, auch nicht bei dir.",
                    "Ich habe heute schon drei Kunden gehabt. Ein guter Tag!",
                ],
                season_lines: [
                    "Frühling! Rüben, Kartoffeln, Erdbeeren – jetzt ist die Zeit.",
                    "Im Sommer verkaufe ich Melonensamen. Die werden riesig, wenn man sie lässt.",
                    "Kürbisse im Herbst. Nichts ist gemütlicher als ein Kürbis vor der Tür.",
                    "Im Winter wächst nur Zähes: Grünkohl und Schneerüben.",
                ],
                friend_lines: &["Weißt du, seit du da bist, ist mehr los im Dorf. Das tut uns gut.", "Für dich lege ich immer die schönsten Samentütchen zurück."],
            },
            Npc::Bruno => &NpcDef {
                name: "Bruno",
                role: "Schmied",
                loves: &[Item::GoldBar, Item::Ruby, Item::PumpkinSoup],
                likes: &[Item::CopperBar, Item::IronBar, Item::Coal, Item::BakedPotato],
                hates: &[Item::Dandelion, Item::Chamomile],
                hello: "Hm. Du hast also den alten Hof übernommen. Wenn deine Werkzeuge stumpf werden, komm her. Ich mache sie besser.",
                lines: &[
                    "Kupfer, Eisen, Gold. In der Reihenfolge. Keine Abkürzungen.",
                    "Die alte Mine in den Kupferbergen ist wieder offen. Bring mir Erz, dann reden wir.",
                    "Ein gutes Werkzeug spart dir die halbe Kraft.",
                    "Hitze, Hammer, Geduld. Mehr braucht's nicht.",
                    "Kohle findest du in großen Felsbrocken. Und tiefer unten.",
                    "Auf Ebene 50 sollen die alten Bergleute eine Kiste versteckt haben. Gefunden hat sie keiner.",
                ],
                season_lines: ["Frühling. Die Esse ist trotzdem heiß.", "Im Sommer schwitzt man hier doppelt.", "Herbst ist Schmiedezeit. Alle wollen vor dem Winter fertig sein.", "Im Winter ist die Schmiede der wärmste Ort im Dorf. Komm ruhig rein."],
                friend_lines: &["Du schlägst dich gut. Für jemanden vom Acker. … Das war ein Lob.", "Wenn du je einen Glutkern findest – bring ihn mir. Ich will sehen, was man daraus macht."],
            },
            Npc::Greta => &NpcDef {
                name: "Greta",
                role: "Schreinerin",
                loves: &[Item::Hardwood, Item::Amethyst, Item::BerryTart],
                likes: &[Item::Wood, Item::Sap, Item::Hazelnut, Item::Bread],
                hates: &[Item::Slime],
                hello: "Hallo! Ich bin Greta, ich mache hier alles aus Holz. Wenn du mal Möbel brauchst oder Baumaterial – du weißt, wo du mich findest.",
                lines: &[
                    "Holz ist geduldig. Es verzeiht fast jeden Fehler.",
                    "Ein Weg aus Steinen hält das Unkraut fern. Probier's mal auf deinem Hof.",
                    "Ich habe heute eine Truhe gebaut. Rate mal, was drin ist? Noch nichts!",
                    "Alte Baumstümpfe geben Hartholz. Dafür brauchst du aber kräftige Arme.",
                    "Riechst du das? Frisch gesägte Eiche.",
                ],
                season_lines: ["Im Frühling bauen alle Zäune. Ich komme kaum hinterher.", "Sommerholz trocknet schnell.", "Im Herbst sammle ich Haselnüsse am Waldrand. Pssst.", "Winter ist Möbelzeit. Drinnen, am Ofen."],
                friend_lines: &["Für dich würde ich sogar ein Regal mit Geheimfach bauen.", "Dein Hof sieht jedes Mal besser aus, wenn ich vorbeikomme."],
            },
            Npc::Ole => &NpcDef {
                name: "Ole",
                role: "Wirt",
                loves: &[Item::Melon, Item::FishStew, Item::Grape],
                likes: &[Item::Potato, Item::Tomato, Item::Egg, Item::Trout, Item::Porcini],
                hates: &[Item::Fiber, Item::Stone],
                hello: "Na, eine neue Nase! Ich bin Ole, mir gehört die Tafelrunde. Wer hier arbeitet, hat auch einen guten Teller verdient.",
                lines: &[
                    "Die Suppe ist heute besonders gut. Das sage ich jeden Tag, und jeden Tag stimmt's.",
                    "Ab elf habe ich offen, bis zehn am Abend.",
                    "Kuno erzählt wieder von der Goldflosse. Glaub ihm kein Wort. Oder doch?",
                    "Frische Zutaten vom Hof? Bring sie mir, dann wird's ein Fest.",
                    "Abends ist hier am meisten los. Komm vorbei!",
                ],
                season_lines: ["Frühlingssuppe mit Bärlauch. Ein Gedicht.", "Im Sommer stelle ich Tische nach draußen.", "Kürbissuppe! Endlich wieder Kürbissuppe!", "Im Winter brennt der Kamin den ganzen Tag."],
                friend_lines: &["Für dich ist immer ein Platz am Fenster frei.", "Du gehörst jetzt hierher, weißt du das?"],
            },
            Npc::Marta => &NpcDef {
                name: "Marta",
                role: "Tierhof",
                loves: &[Item::Cheese, Item::Cloth, Item::Pumpkin],
                likes: &[Item::Hay, Item::Wheat, Item::Milk, Item::Egg],
                hates: &[Item::BatWing],
                hello: "Hallo! Ich kümmere mich um die Tiere hier. Hühner, Kühe, Schafe – wenn du je welche willst, komm zu mir.",
                lines: &[
                    "Ein glückliches Huhn legt größere Eier. Das ist Wissenschaft.",
                    "Heu kaufen kannst du bei mir. Tiere brauchen jeden Tag Futter.",
                    "Meine Kuh Liesel hat heute dreimal gemuht. Ich glaube, sie mag dich.",
                    "Weizen kannst du selbst anbauen und mit der Sichel ernten. Gutes Futter.",
                ],
                season_lines: ["Im Frühling kommen die Küken.", "Sommer heißt: Schafe scheren.", "Im Herbst muss das Heu für den Winter reichen.", "Im Winter bleiben alle im Stall. Ich auch, ehrlich gesagt."],
                friend_lines: &["Wenn du einen Stall baust, helfe ich dir mit den ersten Tieren.", "Du hast ein Händchen für Lebewesen. Das merkt man."],
            },
            Npc::Albrecht => &NpcDef {
                name: "Albrecht",
                role: "Bürgermeister",
                loves: &[Item::Diamond, Item::Cheese, Item::Goldfin],
                likes: &[Item::Cauliflower, Item::Tea, Item::Jam, Item::Wool],
                hates: &[Item::Slime, Item::Fiber],
                hello: "Willkommen, willkommen! Albrecht, Bürgermeister von Glimmbach. Ihre Großtante war eine wunderbare Frau. Der Hof braucht wieder jemanden wie sie.",
                lines: &[
                    "Glimmbach ist klein, aber es hat ein großes Herz.",
                    "Am Brunnen hängen die Aufträge. Helfen Sie, wo Sie können – das Dorf dankt es Ihnen.",
                    "Früher kamen Händler von weit her. Vielleicht wieder, wenn Ihr Hof gedeiht.",
                    "Das Rathaus steht allen offen. Nur nicht nach drei.",
                ],
                season_lines: ["Der Frühling ist die Zeit der guten Vorsätze.", "Im Sommer feiern wir am Strand. Fast immer.", "Herbst: Erntezeit. Die beste Zeit des Jahres.", "Im Winter rückt das Dorf zusammen."],
                friend_lines: &["Ich bin sehr froh, dass Sie gekommen sind.", "Ihre Großtante wäre stolz auf Sie."],
            },
            Npc::Lina => &NpcDef {
                name: "Lina",
                role: "Schülerin",
                loves: &[Item::Strawberry, Item::Seashell, Item::CrystalFruit],
                likes: &[Item::Dandelion, Item::Raspberry, Item::Blueberry, Item::Coral],
                hates: &[Item::Coal, Item::Fertilizer],
                hello: "Hi! Wohnst du jetzt auf dem alten Hof? Da gibt's einen Teich! Und manchmal Frösche! Darf ich mal kommen?",
                lines: &[
                    "Ich sammle Muscheln. Am Strand im Süden gibt's die schönsten!",
                    "Opa Kuno sagt, im Spiegelsee wohnt ein goldener Fisch. So groß wie ich!",
                    "Ich will später auch einen Hof. Mit hundert Hühnern.",
                    "Hast du schon mal eine Erdbeere direkt vom Feld gegessen? Die besten!",
                    "Im Wald gibt's Stellen, wo Pilze im Kreis wachsen. Unheimlich, oder?",
                ],
                season_lines: ["Löwenzahn! Ich puste alle aus!", "Sommerferien! Endlich!", "Im Herbst kann man durch die Blätter springen.", "Schneeballschlacht? Morgen? Bitte?"],
                friend_lines: &["Von allen Erwachsenen magst du mich am liebsten. Und ich dich.", "Ich hab dir ein Bild gemalt. Es ist ein Huhn. Oder eine Kuh. Such's dir aus."],
            },
            Npc::Kuno => &NpcDef {
                name: "Kuno",
                role: "Fischer",
                loves: &[Item::Goldfin, Item::Salmon, Item::FishStew],
                likes: &[Item::Trout, Item::Perch, Item::Tea, Item::Bread],
                hates: &[Item::Dandelion],
                hello: "Hrm. Kuno. Ich fische. Seit sechzig Jahren. Wenn du Fragen hast – stell sie leise, die Fische hören mit.",
                lines: &[
                    "Die Goldflosse. Ich hab sie gesehen. Zweimal. Keiner glaubt mir.",
                    "Morgens beißen sie am besten. Abends auch. Mittags schlafen sie. Wie ich.",
                    "Der Steg an der Küste ist mein Lieblingsplatz.",
                    "Geduld ist das Einzige, was man beim Fischen braucht. Und ein Köder.",
                ],
                season_lines: ["Im Frühling beißen die Forellen im See am besten.", "Sommer. Zu warm für Fische, zu warm für mich.", "Im Herbst kommt der Lachs.", "Eisfischen? Nein danke. Ich bleib beim Ofen."],
                friend_lines: &["Du hast ein ruhiges Gemüt. Daraus wird mal was beim Fischen.", "Ich zeig dir irgendwann meine geheime Stelle. Irgendwann."],
            },
            Npc::Selma => &NpcDef {
                name: "Selma",
                role: "Kräuterkundige",
                loves: &[Item::Morel, Item::Chamomile, Item::Amethyst],
                likes: &[Item::WildGarlic, Item::Porcini, Item::Tea, Item::Honey],
                hates: &[Item::IronBar, Item::Coal],
                hello: "Oh. Ein neues Gesicht. Ich bin Selma. Ich kenne jedes Kraut auf dieser Insel – und die meisten kennen mich.",
                lines: &[
                    "Im Flüsterwald wachsen die besten Pilze. Wenn man weiß, wo man schauen muss.",
                    "Kamille für den Schlaf, Bärlauch für die Kraft. Merk dir das.",
                    "Die Insel atmet. Hörst du's nicht? Hör genauer hin.",
                    "Morcheln sind selten. Wenn du eine findest, ist das ein gutes Zeichen.",
                ],
                season_lines: ["Bärlauch und Löwenzahn – der Frühling schmeckt grün.", "Im Sommer blühen die Kräuter am Blütenhügel.", "Pilzzeit! Steinpilze unter den alten Bäumen.", "Unter dem Schnee schlafen die Wurzeln. Manche kann man ausgraben."],
                friend_lines: &["Du hast ein gutes Auge für das, was wächst.", "Ich lehre dich gern mehr über die Kräuter. Wenn du Zeit hast."],
            },
        }
    }

    /// Where they are at this hour of this day (weekday 0 = Monday … 6 = Sunday).
    pub fn spot(self, hour: f32, weekday: u32, raining: bool) -> Spot {
        let sunday = weekday == 6;
        if !(7.0..22.0).contains(&hour) {
            return Spot::Asleep;
        }
        let work = |from: f32, to: f32| (from..to).contains(&hour) && !sunday;
        match self {
            Npc::Hanne | Npc::Greta | Npc::Bruno => {
                if work(9.0, 17.0) {
                    Spot::Work
                } else if (18.0..21.0).contains(&hour) {
                    Spot::Tavern
                } else if hour < 9.0 || raining {
                    Spot::Home
                } else {
                    Spot::Square
                }
            }
            Npc::Ole => {
                if hour >= 11.0 {
                    Spot::Work
                } else {
                    Spot::Square
                }
            }
            Npc::Marta => {
                if work(8.0, 16.0) {
                    Spot::Work
                } else if hour < 19.0 {
                    Spot::Square
                } else {
                    Spot::Tavern
                }
            }
            Npc::Albrecht => {
                if work(9.0, 15.0) {
                    Spot::Work
                } else if hour < 19.0 {
                    Spot::Square
                } else {
                    Spot::Home
                }
            }
            Npc::Lina => {
                if raining {
                    Spot::Home
                } else if (9.0..13.0).contains(&hour) && !sunday && weekday != 5 {
                    Spot::Square
                } else if hour < 18.0 {
                    if weekday.is_multiple_of(2) { Spot::Lake } else { Spot::Pier }
                } else {
                    Spot::Home
                }
            }
            Npc::Kuno => {
                if (7.0..12.0).contains(&hour) {
                    Spot::Pier
                } else if (12.0..17.0).contains(&hour) {
                    Spot::Lake
                } else if hour < 20.0 {
                    Spot::Tavern
                } else {
                    Spot::Home
                }
            }
            Npc::Selma => {
                if raining || hour >= 19.0 {
                    Spot::Home
                } else if hour < 15.0 {
                    Spot::Forest
                } else {
                    Spot::Square
                }
            }
        }
    }

    /// How they take a gift.
    pub fn taste(self, it: Item) -> Taste {
        let d = self.def();
        if d.loves.contains(&it) {
            Taste::Love
        } else if d.likes.contains(&it) {
            Taste::Like
        } else if d.hates.contains(&it) || matches!(it.cat(), Cat::Tool | Cat::Machine | Cat::Furniture) {
            Taste::Hate
        } else {
            Taste::Neutral
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Taste {
    Love,
    Like,
    Neutral,
    Hate,
}

impl Taste {
    pub fn points(self) -> i32 {
        match self {
            Taste::Love => 80,
            Taste::Like => 45,
            Taste::Neutral => 20,
            Taste::Hate => -25,
        }
    }
    pub fn reply(self, npc: Npc) -> String {
        let n = npc.name();
        match self {
            Taste::Love => format!("{n}: „Oh! Das ist ja wunderbar! Woher wusstest du das? Danke, wirklich!“"),
            Taste::Like => format!("{n}: „Wie aufmerksam, danke schön!“"),
            Taste::Neutral => format!("{n}: „Oh, danke.“"),
            Taste::Hate => format!("{n}: „Ähm … das ist … nett gemeint. Glaube ich.“"),
        }
    }
}

pub const HEART: i32 = 100;
pub const MAX_POINTS: i32 = 1000;

/// How well the player knows someone.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub struct Bond {
    pub points: i32,
    pub met: bool,
    /// the day of the last talk and the last gift (talks and gifts count once a day)
    pub talked: Option<u32>,
    pub gifted: Option<u32>,
    /// gifts this week (two a week)
    pub week_gifts: u8,
}

impl Bond {
    pub fn hearts(&self) -> u32 {
        (self.points.max(0) / HEART) as u32
    }
}

impl Game {
    pub fn bond(&self, n: Npc) -> Bond {
        self.bonds.get(&n).copied().unwrap_or_default()
    }

    pub(super) fn befriend(&mut self, n: Npc, pts: i32) {
        let b = self.bonds.entry(n).or_default();
        b.points = (b.points + pts).clamp(0, MAX_POINTS);
    }

    /// Talk to them: the first talk is meeting them, a talk a day counts a little.
    pub(super) fn talk(&mut self, n: Npc, ev: &mut Vec<super::Ev>) {
        let line = self.line(n);
        let day = self.day;
        let b = self.bonds.entry(n).or_default();
        if !b.met {
            b.met = true;
            ev.push(super::Ev::Met(n));
        }
        let talked_today = b.talked == Some(day);
        b.talked = Some(day);
        if !talked_today {
            self.befriend(n, 12);
        }
        // (the fisher gives the newcomer an old rod of his, and another one to whoever lost theirs)
        let rod_somewhere = self.inv.has(Item::FishingRod, 1) || self.farm.chests.values().flatten().flatten().any(|s| s.item == Item::FishingRod);
        if n == Npc::Kuno && !rod_somewhere {
            self.give(super::items::Stack::new(Item::FishingRod, 1), ev);
            ev.push(super::Ev::Note("Kuno schenkt dir seine alte Angel. „Am Wasser X drücken. Wenn's zieht: A!“".into()));
        }
        // (at four, eight and ten hearts they have something to tell: at the first talk of a day, one at a time)
        if !talked_today && let Some(i) = self.scene_due(n) {
            self.play_scene(i, ev);
            return;
        }
        ev.push(super::Ev::Said(n, line));
    }

    /// Give them what is in the hand (once a day, twice a week).
    pub(super) fn gift(&mut self, n: Npc, ev: &mut Vec<super::Ev>) -> Result<(), super::No> {
        let Some(st) = self.in_hand() else { return super::no("Du hast nichts in der Hand.") };
        if st.item.is_tool() || (!st.item.sellable() && st.item != Item::Hay) {
            return super::no(format!("{} willst du behalten.", st.item.name()));
        }
        let b = self.bond(n);
        if b.gifted == Some(self.day) {
            return super::no(format!("{} hat heute schon ein Geschenk von dir.", n.name()));
        }
        if b.week_gifts >= 2 {
            return super::no(format!("Diese Woche hast du {} schon zweimal beschenkt.", n.name()));
        }
        let taste = n.taste(st.item);
        self.inv.take_slot(self.selected, 1);
        let day = self.day;
        let b = self.bonds.entry(n).or_default();
        b.met = true;
        b.gifted = Some(day);
        b.week_gifts += 1;
        // (better quality pleases more)
        let pts = taste.points() + if taste.points() > 0 { st.q as i32 * 10 } else { 0 };
        self.befriend(n, pts);
        ev.push(super::Ev::Gifted(n, st.item));
        ev.push(super::Ev::Said(n, taste.reply(n)));
        Ok(())
    }

    /// What they say when talked to today (the same all day).
    pub fn line(&self, n: Npc) -> String {
        let d = n.def();
        let b = self.bond(n);
        if !b.met {
            return d.hello.to_string();
        }
        if let Some(f) = self.festival_now() {
            return self.festival_line(n, f);
        }
        let mut r = crate::util::Rng::new(self.seed ^ (self.day as u64 * 7919) ^ (n as u64 * 104_729));
        let mut pool: Vec<&str> = d.lines.to_vec();
        pool.push(d.season_lines[self.season() as usize]);
        if b.hearts() >= 3 {
            pool.extend_from_slice(d.friend_lines);
        }
        if self.weather.wets() {
            pool.push(match self.weather {
                super::Weather::Snow => "Schnee! Alles ist so still heute.",
                _ => "Bei Regen muss man wenigstens nicht gießen, was?",
            });
        }
        r.pick(&pool).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_sleeps_at_night_and_is_out_in_the_day() {
        for n in Npc::ALL {
            assert_eq!(n.spot(2.0, 0, false), Spot::Asleep);
            assert_eq!(n.spot(23.0, 3, false), Spot::Asleep);
            assert!(n.spot(13.0, 2, false).outside(), "{n:?}");
        }
    }

    #[test]
    fn talking_and_gifts_make_friends() {
        let mut g = Game::new(3, "T", "H", 0);
        let ev = g.apply(crate::game::Cmd::Talk(Npc::Hanne)).unwrap();
        assert!(ev.iter().any(|e| matches!(e, crate::game::Ev::Met(Npc::Hanne))));
        let p = g.bond(Npc::Hanne).points;
        g.apply(crate::game::Cmd::Talk(Npc::Hanne)).unwrap();
        assert_eq!(g.bond(Npc::Hanne).points, p, "one talk a day counts");
        let love = Npc::Hanne.def().loves[0];
        g.inv.slots[9] = Some(crate::game::items::Stack::new(love, 2));
        g.selected = 9;
        g.apply(crate::game::Cmd::Gift(Npc::Hanne)).unwrap();
        assert_eq!(g.bond(Npc::Hanne).points, p + 80);
        assert!(g.apply(crate::game::Cmd::Gift(Npc::Hanne)).is_err(), "one gift a day");
        g.selected = 0;
        assert!(g.apply(crate::game::Cmd::Gift(Npc::Bruno)).is_err(), "tools are kept");
    }

    #[test]
    fn shopkeepers_work_on_weekdays_not_sundays() {
        assert_eq!(Npc::Hanne.spot(10.0, 1, false), Spot::Work);
        assert_ne!(Npc::Hanne.spot(10.0, 6, false), Spot::Work);
    }

    #[test]
    fn everyone_has_words_and_tastes() {
        for n in Npc::ALL {
            let d = n.def();
            assert!(!d.lines.is_empty() && !d.loves.is_empty() && !d.likes.is_empty(), "{n:?}");
            for it in d.loves {
                assert_eq!(n.taste(*it), Taste::Love);
            }
        }
    }
}
