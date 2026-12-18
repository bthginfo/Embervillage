//! The village's festivals: one a season, on the square. Everyone comes, and there is something to do at each.

use super::crops::Season;
use super::items::{Cat, Item, Stack};
use super::shop::ShopId;
use super::village::Npc;
use super::{no, Ev, Game, No};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Festival {
    /// spring: a market with what is not to be had otherwise
    Market,
    /// summer: everyone puts something into Ole's great pot
    Summer,
    /// autumn: the finest harvest is shown, the mayor judges
    Harvest,
    /// winter: lanterns, and a secret gift for one of the village
    Lights,
}

/// From this hour to that one the village is on the square.
pub const FROM: f32 = 9.0;
pub const TO: f32 = 22.0;

impl Festival {
    pub const ALL: [Festival; 4] = [Festival::Market, Festival::Summer, Festival::Harvest, Festival::Lights];

    pub fn name(self) -> &'static str {
        match self {
            Festival::Market => "Frühlingsmarkt",
            Festival::Summer => "Sommerfest",
            Festival::Harvest => "Erntefest",
            Festival::Lights => "Lichterfest",
        }
    }

    pub fn season(self) -> Season {
        match self {
            Festival::Market => Season::Spring,
            Festival::Summer => Season::Summer,
            Festival::Harvest => Season::Autumn,
            Festival::Lights => Season::Winter,
        }
    }

    /// The day of its season (counted from 1).
    pub fn day(self) -> u32 {
        match self {
            Festival::Market => 13,
            Festival::Summer => 20,
            Festival::Harvest => 22,
            Festival::Lights => 25,
        }
    }

    /// Who one goes to for it.
    pub fn host(self) -> Npc {
        match self {
            Festival::Market => Npc::Hanne,
            Festival::Summer => Npc::Ole,
            Festival::Harvest => Npc::Albrecht,
            Festival::Lights => Npc::Selma,
        }
    }

    /// What it is about, in a line.
    pub fn about(self) -> &'static str {
        match self {
            Festival::Market => "Hanne hat einen Marktstand mit Samen aller Jahreszeiten und schönen Dingen.",
            Festival::Summer => "Alle geben etwas in Oles großen Suppentopf. Je besser deine Zutat, desto mehr freut sich das Dorf.",
            Festival::Harvest => "Zeig Albrecht deine schönste Ernte oder Ware. Die besten bekommen einen Preis.",
            Festival::Lights => "Wichteln: Jemand aus dem Dorf wartet auf ein Geschenk von dir – und hat auch eins für dich.",
        }
    }

    /// The words on the option at the host.
    pub fn action(self) -> &'static str {
        match self {
            Festival::Market => "Marktstand ansehen",
            Festival::Summer => "Etwas in den Topf geben",
            Festival::Harvest => "Etwas zeigen",
            Festival::Lights => "Wichtelgeschenk geben",
        }
    }
}

/// What the market stand has: the seeds of every season (those of other seasons dearer) and a few fine things.
pub fn market_stock(now: Season) -> Vec<(Item, u32)> {
    let mut v: Vec<(Item, u32)> = Vec::new();
    for s in Season::ALL {
        for (it, p) in ShopId::Store.stock(s) {
            if it.cat() == Cat::Seed && !v.iter().any(|(i, _)| *i == it) {
                v.push((it, if s == now { p } else { p * 3 / 2 }));
            }
        }
    }
    for it in [Item::Fertilizer, Item::PottedPlant, Item::Pumpkinlamp, Item::BannerBlue, Item::Candles, Item::Coins] {
        v.push((it, super::shop::price(it)));
    }
    v
}

impl Game {
    /// Today's festival, if there is one.
    pub fn festival_today(&self) -> Option<Festival> {
        self.festival_on(self.day)
    }

    pub fn festival_on(&self, day: u32) -> Option<Festival> {
        let d = day % super::DAYS_PER_SEASON + 1;
        Festival::ALL.into_iter().find(|f| f.season() == Season::of_day(day) && f.day() == d)
    }

    /// Is the festival going on right now (the village on the square)?
    pub fn festival_now(&self) -> Option<Festival> {
        self.festival_today().filter(|_| (FROM..TO).contains(&self.hour()))
    }

    /// The next festival and in how many days (0: today, while it is still to come or going on).
    pub fn next_festival(&self) -> (Festival, u32) {
        let over = self.festival_today().is_some() && (self.hour() >= TO || self.joined_festival());
        (u32::from(over)..=super::DAYS_PER_SEASON * 4).find_map(|k| self.festival_on(self.day + k).map(|f| (f, k))).expect("a festival a season")
    }

    /// Where someone is: on a festival day everyone is on the square.
    pub fn npc_spot(&self, n: Npc) -> super::village::Spot {
        if self.festival_now().is_some() {
            return super::village::Spot::Square;
        }
        n.spot(self.hour(), self.weekday_n(), self.weather.wets())
    }

    /// The one the player gives a winter gift to this year (and gets one from).
    pub fn wichtel(&self) -> Npc {
        let mut r = crate::util::Rng::new(self.seed ^ (self.year() as u64).wrapping_mul(0x11C7));
        *r.pick(&Npc::ALL)
    }

    /// Has the player taken part in today's festival already?
    pub fn joined_festival(&self) -> bool {
        self.festival_joined == Some(self.day)
    }

    /// Take part: what is in the hand goes into the pot, to the judge, or to the one drawn for a winter gift.
    pub(super) fn join_festival(&mut self, n: Npc, ev: &mut Vec<Ev>) -> Result<(), No> {
        let Some(f) = self.festival_now() else { return no("Heute ist kein Fest.") };
        if f == Festival::Market {
            return no("Am Markt kauft man einfach ein.");
        }
        let host = if f == Festival::Lights { self.wichtel() } else { f.host() };
        if n != host {
            return no(format!("Dafür ist {} da.", host.name()));
        }
        if self.joined_festival() {
            return no("Du hast heute schon mitgemacht.");
        }
        let Some(st) = self.in_hand() else { return no("Nimm erst etwas in die Hand.") };
        if st.item.is_tool() || !st.item.sellable() || matches!(st.item.cat(), Cat::Machine | Cat::Furniture | Cat::Seed) {
            return no(format!("{} passt nicht zum Fest.", st.item.name()));
        }
        // (the pot takes only what can be eaten; the judge looks only at harvests and goods)
        let food = matches!(st.item.cat(), Cat::Crop | Cat::Forage | Cat::Fish | Cat::Animal | Cat::Food | Cat::Artisan);
        let harvest = matches!(st.item.cat(), Cat::Crop | Cat::Forage | Cat::Fish | Cat::Animal | Cat::Artisan);
        if f == Festival::Summer && !food {
            return no(format!("Ole schüttelt den Kopf: „{} in die Suppe? Lieber nicht.“", st.item.name()));
        }
        if f == Festival::Harvest && !harvest {
            return no(format!("Albrecht: „Gezeigt wird Ernte – Feldfrüchte, Fisch, Tierisches oder Eingemachtes. {} leider nicht.“", st.item.name()));
        }
        let one = Stack { count: 1, ..st };
        let worth = self.sell_price(&one);
        match f {
            Festival::Summer => {
                self.inv.take_slot(self.selected, 1);
                let (pts, line) = if worth >= 200 {
                    (60, "Ole probiert und strahlt. „Das ist die beste Suppe seit Jahren!“ Das ganze Dorf jubelt.")
                } else if worth >= 60 {
                    (35, "Ole rührt um und nickt. „Gut! Richtig gut.“ Alle nehmen sich einen zweiten Teller.")
                } else {
                    (15, "Ole rührt um. „Gemütlich. Wie es sein soll.“ Alle löffeln zufrieden.")
                };
                for m in Npc::ALL {
                    if self.bond(m).met {
                        self.befriend(m, pts);
                    }
                }
                ev.push(Ev::Said(Npc::Ole, line.to_string()));
            }
            Festival::Harvest => {
                // (shown, not given: it goes back into the backpack)
                let (place, money) = match worth {
                    300.. => (1, 3000),
                    150.. => (2, 1500),
                    60.. => (3, 600),
                    _ => (0, 0),
                };
                if money > 0 {
                    self.money += money;
                    self.stats.earned += money;
                    ev.push(Ev::Money(money as i64));
                }
                if place == 1 {
                    self.give(Stack::new(Item::Pumpkinlamp, 1), ev);
                }
                self.befriend(Npc::Albrecht, 30);
                let words = match place {
                    1 => format!("Erster Platz! {} – so etwas Schönes hat Glimmbach lange nicht gesehen. Dazu eine Kürbislaterne für Ihr Haus.", st.item.name()),
                    2 => format!("Zweiter Platz! Ein prächtiges Stück, {}.", st.item.name()),
                    3 => format!("Dritter Platz! {} kann sich sehen lassen.", st.item.name()),
                    _ => "Danke fürs Mitmachen! Nächstes Jahr klappt es mit dem Preis.".to_string(),
                };
                let prize = if money > 0 { format!(" ({money} Taler)") } else { String::new() };
                ev.push(Ev::Said(Npc::Albrecht, format!("Albrecht: „{words}“{prize}")));
            }
            Festival::Lights => {
                self.inv.take_slot(self.selected, 1);
                let taste = n.taste(st.item);
                // (a winter gift counts double, and does not count against the week's two)
                self.befriend(n, taste.points().max(0) * 2 + 20);
                let back = *self.rng(0x11C7).pick(&[Item::Candles, Item::Tea, Item::StrawberryCake, Item::Amethyst, Item::Honey, Item::PottedPlant]);
                let count = if back == Item::Tea { 3 } else { 1 };
                self.give(Stack::new(back, count), ev);
                ev.push(Ev::Said(n, format!("{}: „Für mich? Frohes Lichterfest! Und das hier ist von mir.“ ({count}× {})", n.name(), back.name())));
                ev.push(Ev::Gifted(n, st.item));
            }
            Festival::Market => {}
        }
        self.festival_joined = Some(self.day);
        self.stats.festivals += 1;
        Ok(())
    }

    /// What someone says on the square today (a keeper also says why the shop is shut).
    pub fn festival_line(&self, n: Npc, f: Festival) -> String {
        let host = if f == Festival::Lights { self.wichtel() } else { f.host() };
        if n == host && !self.joined_festival() {
            return match f {
                Festival::Market => "Schau dir meinen Stand an! Samen aus allen Jahreszeiten, nur heute.",
                Festival::Summer => "Der Topf ist heiß! Gib was Gutes hinein – Gemüse, Fisch, was du hast.",
                Festival::Harvest => "Ah, Sie! Zeigen Sie mir Ihre schönste Ernte. Ich bin ein strenger, aber gerechter Richter.",
                Festival::Lights if n == Npc::Albrecht => "Frohes Lichterfest! Ich habe so ein Gefühl, Sie haben heute etwas für mich …",
                Festival::Lights => "Frohes Lichterfest! Ich hab das Gefühl, du hast heute etwas für mich …",
            }
            .to_string();
        }
        if let Some(shop) = ShopId::of(n).filter(|_| n != Festival::Market.host() || f != Festival::Market) {
            let what = match shop {
                ShopId::Store => "der Laden",
                ShopId::Smithy => "die Schmiede",
                ShopId::Carpenter => "die Schreinerei",
                ShopId::Tavern => "das Wirtshaus",
                ShopId::Ranch | ShopId::Market => "der Tierhof",
            };
            return format!("Heute bleibt {what} zu – heute wird gefeiert! Morgen wieder.");
        }
        // (the mayor speaks for the village, and never says du)
        if n == Npc::Albrecht {
            return match f {
                Festival::Market => "Ein Markt wie früher. So muss Glimmbach sein.",
                Festival::Summer => "Oles Suppe ist die schönste Tradition unserer Gemeinde.",
                Festival::Harvest => "Ich habe gesehen, was ich sehen musste. Ein ausgezeichnetes Jahr für Glimmbach.",
                Festival::Lights => "Ein Lichterfest wie aus dem Bilderbuch. Ich bin stolz auf unser Dorf.",
            }
            .to_string();
        }
        let k = n as usize % 3;
        match f {
            Festival::Market => ["Hannes Markt ist das Beste am Frühling. Nach den Blüten.", "Ich hab mir Samen für den Herbst geholt. Man muss vorausdenken!", "So viele Leute auf einmal! Ganz Glimmbach ist hier."][k],
            Festival::Summer => ["Riechst du das? Oles Suppe. Jedes Jahr anders, jedes Jahr gut.", "Ich hab Karotten reingetan. Wie immer.", "Am Sommerfest ist niemand schlecht gelaunt. Das ist Gesetz."][k],
            Festival::Harvest => ["Albrecht schaut sich jede Rübe an, als wäre sie aus Gold.", "Mein Kürbis letztes Jahr: zweiter Platz. Dieses Jahr wird's der erste!", "Die Tische biegen sich. Ein gutes Jahr."][k],
            Festival::Lights => ["Die Lichter auf dem Platz … so schön war's lange nicht.", "Wichteln ist das Beste. Man weiß nie, was man bekommt.", "Bleib noch ein bisschen. Es ist warm hier bei den Kerzen."][k],
        }
        .to_string()
    }

    /// In the morning: tell of a festival today or tomorrow.
    pub(super) fn festival_morning(&self, ev: &mut Vec<Ev>) {
        if let Some(f) = self.festival_today() {
            ev.push(Ev::FestivalDay(f));
        } else if let Some(f) = self.festival_on(self.day + 1) {
            ev.push(Ev::Note(format!("Morgen ist {} auf dem Dorfplatz!", f.name())));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    fn on(g: &mut Game, f: Festival) {
        g.day = f.season() as u32 * super::super::DAYS_PER_SEASON + f.day() - 1;
        g.clock = 10 * 60;
    }

    #[test]
    fn one_festival_a_season_and_everyone_comes() {
        let mut g = Game::new(3, "T", "H", 0);
        let mut seen = Vec::new();
        for d in 0..super::super::DAYS_PER_SEASON * 4 {
            if let Some(f) = g.festival_on(d) {
                seen.push(f);
            }
        }
        assert_eq!(seen, Festival::ALL.to_vec());
        on(&mut g, Festival::Summer);
        assert_eq!(g.festival_now(), Some(Festival::Summer));
        for n in Npc::ALL {
            assert_eq!(g.npc_spot(n), super::super::village::Spot::Square);
        }
        g.clock = 23 * 60;
        assert_eq!(g.festival_now(), None);
        g.day = 0;
        assert_eq!(g.next_festival(), (Festival::Market, 12));
    }

    #[test]
    fn festival_rules_are_fair() {
        let mut g = Game::new(4, "T", "H", 0);
        for n in Npc::ALL {
            g.bonds.entry(n).or_default().met = true;
        }
        g.selected = 5;
        // summer: wood is refused, and nobody loses anything
        on(&mut g, Festival::Summer);
        g.inv.slots[5] = Some(Stack::new(Item::Wood, 3));
        assert!(g.apply(Cmd::JoinFestival(Npc::Ole)).is_err());
        assert!(g.inv.has(Item::Wood, 3) && !g.joined_festival());
        assert!(Npc::ALL.iter().all(|n| g.bond(*n).points == 0));
        // the shopkeepers say why the shop is shut
        assert!(g.line(Npc::Bruno).contains("zu"));
        assert!(!g.shop_open(ShopId::Carpenter));
        // autumn: a bar is no harvest; a common turnip wins nothing
        on(&mut g, Festival::Harvest);
        g.inv.slots[5] = Some(Stack::new(Item::IronBar, 1));
        assert!(g.apply(Cmd::JoinFestival(Npc::Albrecht)).is_err());
        g.inv.slots[5] = Some(Stack::new(Item::Fiber, 1));
        assert!(g.apply(Cmd::JoinFestival(Npc::Albrecht)).is_err(), "fiber is no harvest");
        // after joining, the diary looks to the next festival
        assert_eq!(g.next_festival(), (Festival::Harvest, 0));
        g.inv.slots[5] = Some(Stack::new(Item::Pumpkin, 1));
        g.apply(Cmd::JoinFestival(Npc::Albrecht)).unwrap();
        assert_eq!(g.next_festival().0, Festival::Lights);
        // spring: spring seeds at the stand cost what they cost in the shop, others more
        on(&mut g, Festival::Market);
        let stand = g.shop_stock(ShopId::Market);
        let shop = ShopId::Store.stock(Season::Spring);
        let spring = shop.iter().find(|(i, _)| i.cat() == Cat::Seed).unwrap();
        assert_eq!(stand.iter().find(|(i, _)| *i == spring.0).unwrap().1, spring.1);
        assert!(stand.iter().any(|(i, p)| *i == Item::MelonSeeds && *p > super::super::shop::price(Item::MelonSeeds)));
    }

    #[test]
    fn the_pot_the_judge_and_the_winter_gift() {
        let mut g = Game::new(3, "T", "H", 0);
        for n in Npc::ALL {
            g.bonds.entry(n).or_default().met = true;
        }
        // summer: a melon into the pot pleases everyone
        on(&mut g, Festival::Summer);
        g.inv.slots[5] = Some(Stack::new(Item::Melon, 1));
        g.selected = 5;
        assert!(g.apply(Cmd::JoinFestival(Npc::Hanne)).is_err(), "Ole has the pot");
        g.apply(Cmd::JoinFestival(Npc::Ole)).unwrap();
        assert!(Npc::ALL.iter().all(|n| g.bond(*n).points > 0));
        assert!(g.apply(Cmd::JoinFestival(Npc::Ole)).is_err(), "once a festival");
        // autumn: a pumpkin wins, and is kept
        on(&mut g, Festival::Harvest);
        g.inv.slots[5] = Some(Stack::new(Item::Pumpkin, 1));
        let money = g.money;
        g.apply(Cmd::JoinFestival(Npc::Albrecht)).unwrap();
        assert_eq!(g.money, money + 3000);
        assert!(g.inv.has(Item::Pumpkin, 1) && g.inv.has(Item::Pumpkinlamp, 1));
        // winter: the drawn one gets a gift and gives one back
        on(&mut g, Festival::Lights);
        let w = g.wichtel();
        let before = g.bond(w).points;
        g.inv.slots[5] = Some(Stack::new(Item::Tea, 1));
        g.apply(Cmd::JoinFestival(w)).unwrap();
        assert!(g.bond(w).points > before);
        assert!(!g.inv.has(Item::Tea, 1) || g.inv.count(Item::Tea) == 3);
        // the market stand: only on market day
        assert!(g.apply(Cmd::Buy { shop: ShopId::Market, item: Item::MelonSeeds, count: 1 }).is_err());
        on(&mut g, Festival::Market);
        g.money = 10_000;
        g.apply(Cmd::Buy { shop: ShopId::Market, item: Item::MelonSeeds, count: 1 }).unwrap();
        assert!(g.inv.has(Item::MelonSeeds, 1), "summer seeds in spring, at the market");
    }
}
