//! The village's shops: what each sells (seeds by season), when it is open, what it buys.

use super::crops::Season;
use super::items::{Cat, Item, Stack};
use super::village::{Npc, Spot};
use super::{no, Ev, Game, No};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ShopId {
    Store,
    Smithy,
    Carpenter,
    Tavern,
    Ranch,
    /// the stand at the spring market (only on that day; not among [`ShopId::ALL`])
    Market,
}

impl ShopId {
    pub const ALL: [ShopId; 5] = [ShopId::Store, ShopId::Smithy, ShopId::Carpenter, ShopId::Tavern, ShopId::Ranch];

    pub fn name(self) -> &'static str {
        match self {
            ShopId::Store => "Hannes Laden",
            ShopId::Smithy => "Schmiede",
            ShopId::Carpenter => "Schreinerei",
            ShopId::Tavern => "Zur Tafelrunde",
            ShopId::Ranch => "Martas Tierhof",
            ShopId::Market => "Marktstand",
        }
    }

    pub fn keeper(self) -> Npc {
        match self {
            ShopId::Store => Npc::Hanne,
            ShopId::Smithy => Npc::Bruno,
            ShopId::Carpenter => Npc::Greta,
            ShopId::Tavern => Npc::Ole,
            ShopId::Ranch => Npc::Marta,
            ShopId::Market => Npc::Hanne,
        }
    }

    /// The shop a villager keeps.
    pub fn of(n: Npc) -> Option<ShopId> {
        ShopId::ALL.into_iter().find(|s| s.keeper() == n)
    }

    /// Open now? (the keeper is at work)
    pub fn open(self, hour: f32, weekday: u32) -> bool {
        self.keeper().spot(hour, weekday, false) == Spot::Work
    }

    pub fn hours(self) -> &'static str {
        match self {
            ShopId::Store | ShopId::Carpenter => "9–17 Uhr, sonntags zu",
            ShopId::Smithy => "9–17 Uhr, sonntags zu",
            ShopId::Tavern => "11–22 Uhr",
            ShopId::Ranch => "8–16 Uhr, sonntags zu",
            ShopId::Market => "nur am Frühlingsmarkt",
        }
    }

    /// What it sells in this season, with prices.
    pub fn stock(self, season: Season) -> Vec<(Item, u32)> {
        let items: Vec<Item> = match self {
            ShopId::Store => {
                let mut v: Vec<Item> = match season {
                    Season::Spring => vec![Item::TurnipSeeds, Item::PotatoSeeds, Item::StrawberrySeeds, Item::CauliflowerSeeds],
                    Season::Summer => vec![Item::TomatoSeeds, Item::CornSeeds, Item::MelonSeeds, Item::BlueberrySeeds],
                    Season::Autumn => vec![Item::PumpkinSeeds, Item::EggplantSeeds, Item::BeetSeeds, Item::GrapeSeeds, Item::CornSeeds],
                    Season::Winter => vec![Item::KaleSeeds, Item::SnowRootSeeds],
                };
                if season != Season::Winter {
                    v.push(Item::WheatSeeds);
                }
                v.extend([Item::Fertilizer, Item::Bread, Item::Salad, Item::Flour]);
                v
            }
            ShopId::Smithy => vec![Item::Coal, Item::CopperOre, Item::IronOre],
            ShopId::Carpenter => {
                let mut v = vec![Item::Wood, Item::Stone, Item::WoodPath, Item::StonePath, Item::Fence];
                // (the furniture changes with the season)
                v.extend(match season {
                    Season::Spring => [Item::Table, Item::Chair, Item::Stool, Item::Shelf, Item::PottedPlant, Item::Candles, Item::Banner, Item::Bottles],
                    Season::Summer => [Item::LongTable, Item::Barrel, Item::Keg, Item::Crate, Item::BannerBlue, Item::FoodPlate, Item::Chair, Item::Stool],
                    Season::Autumn => [Item::Trunk, Item::BigShelf, Item::Pumpkinlamp, Item::Candles, Item::Shelf, Item::Table, Item::Barrel, Item::Bottles],
                    Season::Winter => [Item::BigBed, Item::Coins, Item::Trunk, Item::Keg, Item::Banner, Item::BannerBlue, Item::PottedPlant, Item::FoodPlate],
                });
                v
            }
            ShopId::Tavern => vec![Item::Tea, Item::Omelet, Item::BakedPotato, Item::VeggieSoup, Item::MushroomPan],
            ShopId::Ranch => vec![Item::Hay],
            ShopId::Market => return super::festival::market_stock(season),
        };
        items.into_iter().map(|i| (i, price(i))).collect()
    }

    /// Whether it buys this (at the bin's price).
    pub fn buys(self, it: Item) -> bool {
        if !it.sellable() {
            return false;
        }
        match self {
            ShopId::Store => matches!(it.cat(), Cat::Crop | Cat::Forage | Cat::Artisan | Cat::Seed),
            ShopId::Smithy => matches!(it.cat(), Cat::Ore | Cat::Bar | Cat::Gem | Cat::Loot | Cat::Resource),
            ShopId::Carpenter => matches!(it.cat(), Cat::Resource | Cat::Furniture),
            ShopId::Tavern => matches!(it.cat(), Cat::Fish | Cat::Food | Cat::Crop),
            ShopId::Ranch => matches!(it.cat(), Cat::Animal | Cat::Artisan),
            ShopId::Market => false,
        }
    }
}

/// The price of a thing in a shop: its buying price, or (for what has none) two and a half times its worth.
pub fn price(it: Item) -> u32 {
    let d = it.def();
    if d.buy > 0 { d.buy } else { (d.sell * 5 / 2).max(5) }
}

/// Good friends of a shopkeeper (seven hearts) pay a tenth less.
pub const FRIEND_HEARTS: u32 = 7;

impl Game {
    /// Is the shop open now? (on a festival day the shops close, and the market stand opens)
    pub fn shop_open(&self, shop: ShopId) -> bool {
        match shop {
            ShopId::Market => self.festival_now() == Some(super::festival::Festival::Market),
            _ => self.festival_now().is_none() && shop.open(self.hour(), self.weekday_n()),
        }
    }

    /// A good friend of the keeper pays a tenth less for the goods (not for animals, upgrades or building).
    pub fn friend_discount(&self, shop: ShopId) -> bool {
        shop != ShopId::Market && self.bond(shop.keeper()).hearts() >= FRIEND_HEARTS
    }

    /// What it sells now, at the price for this player.
    pub fn shop_stock(&self, shop: ShopId) -> Vec<(Item, u32)> {
        let friend = self.friend_discount(shop);
        shop.stock(self.season()).into_iter().map(|(i, p)| (i, if friend { (p * 9).div_ceil(10) } else { p })).collect()
    }

    pub(super) fn buy(&mut self, shop: ShopId, item: Item, count: u32, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.shop_open(shop) {
            return no(format!("{} hat geschlossen ({}).", shop.name(), shop.hours()));
        }
        let Some((_, each)) = self.shop_stock(shop).into_iter().find(|(i, _)| *i == item) else {
            return no("Das gibt es hier gerade nicht.");
        };
        let count = count.max(1);
        let cost = each as u64 * count as u64;
        if self.money < cost {
            return no("Dafür reicht dein Geld nicht.");
        }
        let st = Stack::new(item, count);
        if self.inv.room_for(st) < count {
            return no("Dein Rucksack ist voll.");
        }
        self.money -= cost;
        self.stats.spent += cost;
        ev.push(Ev::Money(-(cost as i64)));
        self.give(st, ev);
        ev.push(Ev::Bought(st));
        Ok(())
    }

    pub(super) fn sell(&mut self, shop: ShopId, slot: usize, count: u32, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.shop_open(shop) {
            return no(format!("{} hat geschlossen.", shop.name()));
        }
        let Some(st) = self.inv.slots.get(slot).copied().flatten() else { return no("Da ist nichts.") };
        if !shop.buys(st.item) {
            return no(format!("{} kauft hier niemand.", st.item.name()));
        }
        let st = self.inv.take_slot(slot, count.max(1)).expect("slot");
        let k = if self.has_talent(super::talents::Talent::Haendler) { 1.15 } else { 1.0 };
        let gain = (self.sell_price(&st) as f32 * k).round() as u64 * st.count as u64;
        self.money += gain;
        self.stats.earned += gain;
        self.stats.shipped += st.count;
        ev.push(Ev::Money(gain as i64));
        ev.push(Ev::Sold(st, gain));
        Ok(())
    }
}

/// What making a tool one level better costs: money and bars.
pub fn upgrade_cost(next: u8) -> Option<(u64, Item)> {
    Some(match next {
        1 => (2000, Item::CopperBar),
        2 => (5000, Item::IronBar),
        3 => (10000, Item::GoldBar),
        4 => (25000, Item::EmberBar),
        _ => return None,
    })
}

pub const UPGRADABLE: [Item; 5] = [Item::Hoe, Item::WateringCan, Item::Axe, Item::Pickaxe, Item::Sword];

/// The bar an ore melts into.
pub fn bar_of(ore: Item) -> Option<Item> {
    Some(match ore {
        Item::CopperOre => Item::CopperBar,
        Item::IronOre => Item::IronBar,
        Item::GoldOre => Item::GoldBar,
        Item::EmberOre => Item::EmberBar,
        _ => return None,
    })
}

impl Game {
    pub(super) fn upgrade(&mut self, tool: Item, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.shop_open(ShopId::Smithy) {
            return no("Die Schmiede hat geschlossen.");
        }
        if !UPGRADABLE.contains(&tool) {
            return no("Das kann Bruno nicht verbessern.");
        }
        if tool == Item::Sword && !self.inv.has(Item::Sword, 1) {
            return no("Du hast kein Schwert.");
        }
        let next = self.tools.of(tool) + 1;
        let Some((money, bar)) = upgrade_cost(next) else { return no("Besser geht es nicht.") };
        let money = if self.has_talent(super::talents::Talent::Feinschliff) { money / 2 } else { money };
        if self.money < money || !self.inv.has(bar, 5) {
            return no(format!("Dafür braucht Bruno {} Taler und 5× {}.", money, bar.name()));
        }
        self.money -= money;
        self.stats.spent += money;
        self.inv.take(bar, 5);
        if let Some(l) = self.tools.of_mut(tool) {
            *l = next;
        }
        if tool == Item::WateringCan {
            self.water = self.can_capacity();
        }
        ev.push(Ev::Money(-(money as i64)));
        ev.push(Ev::Upgraded(tool, next));
        Ok(())
    }

    pub(super) fn smelt(&mut self, ore: Item, ev: &mut Vec<Ev>) -> Result<(), No> {
        if !self.shop_open(ShopId::Smithy) {
            return no("Die Schmiede hat geschlossen.");
        }
        let Some(bar) = bar_of(ore) else { return no("Das lässt sich nicht schmelzen.") };
        if !self.inv.has(ore, 5) || !self.inv.has(Item::Coal, 1) {
            return no(format!("Zum Schmelzen: 5× {} und 1 Kohle.", ore.name()));
        }
        self.inv.take(ore, 5);
        self.inv.take(Item::Coal, 1);
        self.give(Stack::new(bar, 1), ev);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    fn at_noon() -> Game {
        let mut g = Game::new(3, "T", "H", 0);
        g.clock = 12 * 60;
        g
    }

    #[test]
    fn the_smith_melts_and_upgrades() {
        let mut g = at_noon();
        g.money = 10_000;
        g.inv.add(Stack::new(Item::CopperOre, 25));
        g.inv.add(Stack::new(Item::Coal, 5));
        for _ in 0..5 {
            g.apply(Cmd::Smelt(Item::CopperOre)).unwrap();
        }
        assert_eq!(g.inv.count(Item::CopperBar), 5);
        g.apply(Cmd::Upgrade(Item::Pickaxe)).unwrap();
        assert_eq!(g.tools.pick, 1);
        assert!(g.apply(Cmd::Upgrade(Item::Pickaxe)).is_err(), "iron bars needed");
    }

    #[test]
    fn buying_seeds_costs_money() {
        let mut g = at_noon();
        let m = g.money;
        g.apply(Cmd::Buy { shop: ShopId::Store, item: Item::PotatoSeeds, count: 4 }).unwrap();
        assert_eq!(g.inv.count(Item::PotatoSeeds), 4);
        assert_eq!(g.money, m - 4 * Item::PotatoSeeds.def().buy as u64);
    }

    #[test]
    fn shops_close() {
        let mut g = at_noon();
        g.clock = 20 * 60;
        assert!(g.apply(Cmd::Buy { shop: ShopId::Store, item: Item::TurnipSeeds, count: 1 }).is_err());
        g.clock = 12 * 60;
        g.day = 6; // a Sunday
        assert!(g.apply(Cmd::Buy { shop: ShopId::Store, item: Item::TurnipSeeds, count: 1 }).is_err());
    }

    #[test]
    fn out_of_season_seeds_are_not_sold_and_money_is_needed() {
        let mut g = at_noon();
        assert!(g.apply(Cmd::Buy { shop: ShopId::Store, item: Item::PumpkinSeeds, count: 1 }).is_err());
        g.money = 5;
        assert!(g.apply(Cmd::Buy { shop: ShopId::Store, item: Item::CauliflowerSeeds, count: 1 }).is_err());
    }

    #[test]
    fn selling_pays_at_once() {
        let mut g = at_noon();
        g.inv.slots[12] = Some(Stack::new(Item::Turnip, 5));
        let m = g.money;
        g.apply(Cmd::Sell { shop: ShopId::Store, slot: 12, count: 5 }).unwrap();
        assert_eq!(g.money, m + 5 * Item::Turnip.def().sell as u64);
        assert!(g.apply(Cmd::Sell { shop: ShopId::Store, slot: 0, count: 1 }).is_err(), "no one buys a hoe");
    }

    #[test]
    fn every_shop_sells_something_all_year() {
        for s in ShopId::ALL {
            for season in [Season::Spring, Season::Summer, Season::Autumn, Season::Winter] {
                assert!(!s.stock(season).is_empty());
            }
        }
    }
}
