//! Every thing that can lie in a pocket: what it is called, what it is worth, how many fit on one place, what it is
//! good for, and how its little picture is painted.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Cat {
    Tool,
    Seed,
    Crop,
    Forage,
    Resource,
    Ore,
    Bar,
    Gem,
    Food,
    Animal,
    Artisan,
    Fish,
    Machine,
    Furniture,
    Loot,
}

impl Cat {
    pub fn name(self) -> &'static str {
        match self {
            Cat::Tool => "Werkzeug",
            Cat::Seed => "Saatgut",
            Cat::Crop => "Feldfrucht",
            Cat::Forage => "Fundstück",
            Cat::Resource => "Rohstoff",
            Cat::Ore => "Erz",
            Cat::Bar => "Barren",
            Cat::Gem => "Edelstein",
            Cat::Food => "Speise",
            Cat::Animal => "Tierprodukt",
            Cat::Artisan => "Handwerksware",
            Cat::Fish => "Fisch",
            Cat::Machine => "Gerät",
            Cat::Furniture => "Möbel",
            Cat::Loot => "Monsterbeute",
        }
    }
}

/// How an item's picture is painted (see `ui::icons`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Hoe,
    Heart,
    Can,
    Axe,
    Pick,
    Scythe,
    Sword,
    Rod,
    Packet,
    Round,
    Root,
    Long,
    Berry,
    Leaf,
    Mushroom,
    Log,
    Stone,
    Nugget,
    Bar,
    Gem,
    Bowl,
    Jar,
    Bottle,
    Egg,
    Drop,
    Wool,
    Fish,
    Box,
    Chair,
    Bed,
    Lamp,
    Plant,
    Rug,
    Wing,
    Bone,
    Thread,
    Grain,
    Cake,
    Shell,
    Sprinkler,
    Bag,
    Scarecrow,
}

pub struct ItemDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cat: Cat,
    /// what the shipping bin or a shop pays for one
    pub sell: u32,
    /// what a shop asks for one (0: sold nowhere)
    pub buy: u32,
    /// energy given when eaten (0: not to be eaten)
    pub energy: i32,
    pub shape: Shape,
    pub color: u32,
    pub accent: u32,
}

macro_rules! items {
    ($($id:ident => ($name:expr, $desc:expr, $cat:ident, $sell:expr, $buy:expr, $energy:expr, $shape:ident, $color:expr, $accent:expr)),* $(,)?) => {
        /// An item. Saved by name, so the list may grow and be reordered.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
        pub enum Item { $($id),* }

        impl Item {
            pub const ALL: &'static [Item] = &[$(Item::$id),*];
            pub fn def(self) -> &'static ItemDef {
                match self {
                    $(Item::$id => &ItemDef { name: $name, desc: $desc, cat: Cat::$cat, sell: $sell, buy: $buy, energy: $energy, shape: Shape::$shape, color: $color, accent: $accent }),*
                }
            }
        }
    };
}

items! {
    // ------------------------------------------------------------------------------------------------ tools
    Hoe => ("Hacke", "Lockert Erde zu Ackerboden.", Tool, 0, 0, 0, Hoe, 0x9a6a3a, 0xb8b8c0),
    WateringCan => ("Gießkanne", "Gießt Pflanzen. Am Wasser auffüllen.", Tool, 0, 0, 0, Can, 0x6a9ac8, 0x3a6a9a),
    Axe => ("Axt", "Fällt Bäume, zerlegt Äste und Baumstümpfe.", Tool, 0, 0, 0, Axe, 0x9a6a3a, 0xc0c0c8),
    Pickaxe => ("Spitzhacke", "Zerschlägt Steine und baut Erz ab.", Tool, 0, 0, 0, Pick, 0x9a6a3a, 0xa8a8b0),
    Scythe => ("Sichel", "Schneidet Unkraut und Gras, erntet Weizen.", Tool, 0, 0, 0, Scythe, 0x9a6a3a, 0xd0d0d8),
    Sword => ("Schwert", "Hält Schleime und Fledermäuse fern.", Tool, 0, 0, 0, Sword, 0x6a4a2a, 0xd8dce8),
    FishingRod => ("Angel", "Zum Fischen an Seen, Bächen und am Meer.", Tool, 0, 0, 0, Rod, 0x8a5a2a, 0xe8e0c8),

    // ------------------------------------------------------------------------------------------------ seeds
    TurnipSeeds => ("Rübensamen", "Frühling · 4 Tage.", Seed, 10, 20, 0, Packet, 0xe8e0f0, 0xb070c8),
    PotatoSeeds => ("Saatkartoffeln", "Frühling · 6 Tage.", Seed, 25, 50, 0, Packet, 0xd8b880, 0x8a6a3a),
    StrawberrySeeds => ("Erdbeersamen", "Frühling · 8 Tage, trägt danach alle 4 Tage.", Seed, 50, 100, 0, Packet, 0xff8888, 0xd83040),
    CauliflowerSeeds => ("Blumenkohlsamen", "Frühling · 10 Tage. Bringt viel ein.", Seed, 40, 80, 0, Packet, 0xf0f0e0, 0x6ab048),
    TomatoSeeds => ("Tomatensamen", "Sommer · 9 Tage, trägt danach alle 4 Tage.", Seed, 25, 50, 0, Packet, 0xff6050, 0x3a9a3a),
    CornSeeds => ("Maiskörner", "Sommer und Herbst · 12 Tage, trägt alle 4 Tage.", Seed, 60, 120, 0, Packet, 0xf8d848, 0x6aa040),
    MelonSeeds => ("Melonensamen", "Sommer · 12 Tage. Groß und süß.", Seed, 40, 80, 0, Packet, 0x7ac860, 0xf87070),
    BlueberrySeeds => ("Blaubeersamen", "Sommer · 13 Tage, trägt alle 4 Tage reichlich.", Seed, 40, 80, 0, Packet, 0x6070d8, 0x2a3a8a),
    PumpkinSeeds => ("Kürbiskerne", "Herbst · 13 Tage.", Seed, 50, 100, 0, Packet, 0xf8a040, 0xc86818),
    EggplantSeeds => ("Auberginensamen", "Herbst · 5 Tage, trägt alle 5 Tage.", Seed, 10, 20, 0, Packet, 0x9050b0, 0x5a2a7a),
    BeetSeeds => ("Rote-Bete-Samen", "Herbst · 6 Tage.", Seed, 10, 20, 0, Packet, 0xc03050, 0x6ab048),
    GrapeSeeds => ("Traubenstecklinge", "Herbst · 10 Tage, trägt alle 3 Tage.", Seed, 30, 60, 0, Packet, 0x8a5ab8, 0x4a8a3a),
    KaleSeeds => ("Grünkohlsamen", "Winter · 8 Tage. Wächst auch im Frost.", Seed, 35, 70, 0, Packet, 0x3a8a4a, 0x9ad070),
    SnowRootSeeds => ("Schneerübensamen", "Winter · 6 Tage.", Seed, 25, 50, 0, Packet, 0xe0f0ff, 0x8ab0d8),
    WheatSeeds => ("Weizensaat", "Frühling bis Herbst · 4 Tage. Futter und Mehl.", Seed, 5, 10, 0, Packet, 0xe8c860, 0xa88830),

    // ------------------------------------------------------------------------------------------------ crops
    Turnip => ("Rübe", "Knackig und mild.", Crop, 35, 0, 15, Root, 0xf0e8f8, 0xb070c8),
    Potato => ("Kartoffel", "Die gute alte Knolle.", Crop, 80, 0, 18, Round, 0xc8a060, 0x8a6a3a),
    Strawberry => ("Erdbeere", "Süß und duftend.", Crop, 120, 0, 25, Berry, 0xe83040, 0x4aa040),
    Cauliflower => ("Blumenkohl", "Ein prächtiger Kopf.", Crop, 175, 0, 30, Round, 0xf4f0e0, 0x6ab048),
    Tomato => ("Tomate", "Sonnengereift.", Crop, 60, 0, 12, Round, 0xe84030, 0x3a9a3a),
    Corn => ("Mais", "Goldene Kolben.", Crop, 50, 0, 12, Long, 0xf8d848, 0x8ab048),
    Melon => ("Melone", "Groß, saftig, sommerlich.", Crop, 250, 0, 45, Round, 0x6ab858, 0x2a7a3a),
    Blueberry => ("Blaubeere", "Eine Handvoll Sommer.", Crop, 50, 0, 10, Berry, 0x4a5ad0, 0x2a8a4a),
    Pumpkin => ("Kürbis", "Rund, orange, gemütlich.", Crop, 320, 0, 40, Round, 0xf08828, 0x6a8a3a),
    Eggplant => ("Aubergine", "Glänzend violett.", Crop, 60, 0, 14, Long, 0x7a3aa0, 0x4a8a3a),
    Beet => ("Rote Bete", "Erdig und süß.", Crop, 100, 0, 18, Root, 0xb02040, 0x5aa040),
    Grape => ("Trauben", "Eine volle Rispe.", Crop, 80, 0, 15, Berry, 0x7a4ab0, 0x4a8a3a),
    Kale => ("Grünkohl", "Schmeckt nach dem ersten Frost am besten.", Crop, 110, 0, 20, Leaf, 0x3a8a4a, 0x9ad070),
    SnowRoot => ("Schneerübe", "Eine weiße Wurzel, kühl wie Schnee.", Crop, 90, 0, 18, Root, 0xf0f8ff, 0x8ab0d8),
    Wheat => ("Weizen", "Für Mehl und als Tierfutter.", Crop, 25, 0, 0, Grain, 0xe8c860, 0xa88830),

    // ------------------------------------------------------------------------------------------------ foraged
    WildGarlic => ("Bärlauch", "Duftet nach Frühling.", Forage, 40, 0, 10, Leaf, 0x5ab040, 0xf0f0f0),
    Dandelion => ("Löwenzahn", "Eine kleine Sonne.", Forage, 30, 0, 8, Plant, 0xf8d830, 0x5aa040),
    Morel => ("Morchel", "Selten und begehrt.", Forage, 120, 0, 15, Mushroom, 0x9a7a5a, 0xe8d8b8),
    Raspberry => ("Himbeere", "Wild gewachsen am Waldrand.", Forage, 40, 0, 12, Berry, 0xe84a6a, 0x5aa040),
    Chamomile => ("Kamille", "Gut für Tee.", Forage, 45, 0, 8, Plant, 0xffffff, 0xf8d830),
    Blackberry => ("Brombeere", "Dornig zu pflücken, süß zu essen.", Forage, 30, 0, 12, Berry, 0x3a2a5a, 0x5aa040),
    Porcini => ("Steinpilz", "Der König der Pilze.", Forage, 90, 0, 15, Mushroom, 0x8a5a30, 0xe8d8b8),
    Hazelnut => ("Haselnuss", "Fällt im Herbst von den Sträuchern.", Forage, 60, 0, 10, Nugget, 0xa87040, 0xd8a868),
    WinterRoot => ("Winterwurzel", "Unter dem Schnee ausgegraben.", Forage, 70, 0, 12, Root, 0xb8a080, 0x7a6040),
    CrystalFruit => ("Kristallfrucht", "Glitzert im Winterlicht.", Forage, 150, 0, 20, Gem, 0xb8e8ff, 0xffffff),
    Seashell => ("Muschel", "Vom Strand der Sonnenküste.", Forage, 40, 0, 0, Shell, 0xf8e0d0, 0xe8a8a0),
    Coral => ("Koralle", "Rot und zart.", Forage, 80, 0, 0, Shell, 0xf07060, 0xffc0b0),
    Honey => ("Honig", "Golden und süß, von deinen Bienen.", Artisan, 100, 0, 20, Jar, 0xf8b830, 0xffe090),

    // ------------------------------------------------------------------------------------------------ resources
    Wood => ("Holz", "Zum Bauen und Basteln.", Resource, 2, 10, 0, Log, 0xa8784a, 0xd8b080),
    Hardwood => ("Hartholz", "Schwer und fest. Von alten Baumstümpfen.", Resource, 15, 0, 0, Log, 0x7a4a2a, 0xb8885a),
    Stone => ("Stein", "Ein ganz normaler Stein.", Resource, 2, 10, 0, Stone, 0xa8a8a8, 0xd0d0d0),
    Fiber => ("Faser", "Zähes Pflanzenmaterial.", Resource, 1, 0, 0, Thread, 0x8ab048, 0xc8e090),
    Sap => ("Harz", "Klebrig, aus Bäumen.", Resource, 2, 0, 0, Drop, 0xd89830, 0xf8d080),
    Clay => ("Lehm", "Weicher, formbarer Boden.", Resource, 20, 0, 0, Stone, 0xb87850, 0xd8a070),
    Coal => ("Kohle", "Brennt heiß im Schmelzofen.", Resource, 15, 0, 0, Stone, 0x2a2a30, 0x5a5a68),
    CopperOre => ("Kupfererz", "Im Schmelzofen zu Barren schmelzen.", Ore, 5, 0, 0, Nugget, 0xc87850, 0x8a8a8a),
    IronOre => ("Eisenerz", "Im Schmelzofen zu Barren schmelzen.", Ore, 10, 0, 0, Nugget, 0xb8c0c8, 0x7a7a7a),
    GoldOre => ("Golderz", "Im Schmelzofen zu Barren schmelzen.", Ore, 25, 0, 0, Nugget, 0xf8d040, 0x8a8a8a),
    EmberOre => ("Glutgestein", "Warm in der Hand. Nur ganz tief unten zu finden.", Ore, 50, 0, 0, Nugget, 0xff7030, 0x6a3a3a),
    CopperBar => ("Kupferbarren", "Für Werkzeuge und Geräte.", Bar, 60, 0, 0, Bar, 0xd88050, 0xf8b080),
    IronBar => ("Eisenbarren", "Für Werkzeuge und Geräte.", Bar, 120, 0, 0, Bar, 0xc0c8d0, 0xe8eef4),
    GoldBar => ("Goldbarren", "Für die besten Werkzeuge.", Bar, 250, 0, 0, Bar, 0xf8d040, 0xfff0a0),
    EmberBar => ("Glutbarren", "Glüht sanft. Das Beste, was die Schmiede kennt.", Bar, 500, 0, 0, Bar, 0xff7a30, 0xffd080),
    Quartz => ("Quarz", "Klar wie Wasser.", Gem, 25, 0, 0, Gem, 0xf0f0f8, 0xc8d0e0),
    Amethyst => ("Amethyst", "Ein violetter Kristall.", Gem, 100, 0, 0, Gem, 0xa060d8, 0xe0c0ff),
    Emerald => ("Smaragd", "Tiefgrün und kostbar.", Gem, 250, 0, 0, Gem, 0x30c060, 0xa0ffc0),
    Ruby => ("Rubin", "Funkelt wie Glut.", Gem, 250, 0, 0, Gem, 0xe02040, 0xffa0b0),
    EmberHeart => ("Glutherz", "Das Herz des alten Leuchtfeuers. Es ist warm wie eine Hand.", Gem, 0, 0, 0, Heart, 0xff8a30, 0xffe090),
    Diamond => ("Diamant", "Der seltenste Fund.", Gem, 750, 0, 0, Gem, 0xe0f8ff, 0xffffff),

    // ------------------------------------------------------------------------------------------------ from below
    Slime => ("Schleim", "Glibberig. Die Schmiede nimmt ihn zum Abschrecken.", Loot, 5, 0, 0, Drop, 0x70d070, 0xc0ffc0),
    BatWing => ("Fledermausflügel", "Ledrig und leicht.", Loot, 15, 0, 0, Wing, 0x5a4a6a, 0x9a8aaa),
    Bone => ("Knochen", "Ein alter Knochen.", Loot, 12, 0, 0, Bone, 0xf0e8d8, 0xc8bca8),
    SpiderSilk => ("Spinnenseide", "Fein und stark.", Loot, 20, 0, 0, Thread, 0xf0f0f8, 0xc0c0d8),
    EmberCore => ("Glutkern", "Das warme Herz der Wesen tief im Berg (ab Ebene 30).", Loot, 80, 0, 0, Gem, 0xff8a30, 0xffe0a0),

    // ------------------------------------------------------------------------------------------------ animals
    Egg => ("Ei", "Frisch aus dem Hühnerstall.", Animal, 50, 0, 10, Egg, 0xf8f0e0, 0xe0d0b8),
    BigEgg => ("Großes Ei", "Von einem sehr glücklichen Huhn.", Animal, 95, 0, 15, Egg, 0xfff8e8, 0xf0c070),
    Milk => ("Milch", "Frisch gemolken.", Animal, 125, 0, 20, Bottle, 0xffffff, 0x9ac8f0),
    Wool => ("Wolle", "Weich und warm.", Animal, 300, 0, 0, Wool, 0xf8f4ec, 0xd8d0c0),
    Hay => ("Heu", "Futter für deine Tiere.", Resource, 0, 50, 0, Grain, 0xd8c060, 0xa89040),

    // ------------------------------------------------------------------------------------------------ the workshop's goods
    Flour => ("Mehl", "Aus Weizen gemahlen.", Artisan, 50, 100, 0, Bag, 0xf8f4e8, 0xc8b890),
    Jam => ("Marmelade", "Frucht im Glas.", Artisan, 220, 0, 25, Jar, 0xd83050, 0xf8e0e0),
    Pickles => ("Eingelegtes", "Gemüse im Glas, sauer und gut.", Artisan, 180, 0, 20, Jar, 0x6aa040, 0xe0f0d0),
    Cheese => ("Käse", "Gereift aus deiner Milch.", Artisan, 230, 0, 30, Cake, 0xf8d860, 0xe8b840),
    Cloth => ("Stoff", "Gewebt aus Wolle.", Artisan, 470, 0, 0, Rug, 0xa8c8e8, 0xe8f0f8),
    Fertilizer => ("Dünger", "Lässt Pflanzen besser gedeihen.", Resource, 2, 20, 0, Bag, 0x8a6a40, 0x5a4a2a),

    // ------------------------------------------------------------------------------------------------ fish
    Trout => ("Forelle", "Aus Teich, See oder Meer.", Fish, 45, 0, 4, Fish, 0xc8a0a0, 0x7a8a6a),
    Perch => ("Barsch", "Aus dem Spiegelsee.", Fish, 35, 0, 4, Fish, 0x8ab060, 0xe08040),
    Carp => ("Karpfen", "Gemütlich und rund.", Fish, 25, 0, 3, Fish, 0xb8a060, 0x8a7040),
    Salmon => ("Lachs", "Kommt im Herbst aus dem Meer in den See.", Fish, 70, 0, 5, Fish, 0xe89070, 0x8a8aa0),
    Herring => ("Hering", "Aus dem Meer.", Fish, 25, 0, 3, Fish, 0xa8b8d0, 0x5a6a8a),
    Eel => ("Aal", "Nachts im Moor.", Fish, 90, 0, 5, Fish, 0x5a6a4a, 0x3a4a3a),
    Goldfin => ("Goldflosse", "Eine Legende im Spiegelsee.", Fish, 800, 0, 30, Fish, 0xf8c830, 0xff8a30),

    // ------------------------------------------------------------------------------------------------ food
    VeggieSoup => ("Gemüsesuppe", "Wärmt von innen.", Food, 380, 0, 60, Bowl, 0xe0a040, 0xf8e0b0),
    BakedPotato => ("Ofenkartoffel", "Mit Kräuterquark.", Food, 270, 0, 50, Bowl, 0xc8a060, 0xffffff),
    StrawberryCake => ("Erdbeerkuchen", "Ein Stück Glück.", Food, 650, 0, 80, Cake, 0xf8c8c8, 0xe83040),
    MushroomPan => ("Pilzpfanne", "Würzig und herzhaft.", Food, 290, 0, 70, Bowl, 0x9a6a40, 0xe8d8b8),
    PumpkinSoup => ("Kürbissuppe", "Der Geschmack des Herbstes.", Food, 580, 0, 90, Bowl, 0xf08828, 0xf8e0b0),
    Omelet => ("Omelett", "Fluffig gebraten.", Food, 240, 0, 55, Bowl, 0xf8e060, 0xffffff),
    Bread => ("Brot", "Frisch gebacken.", Food, 130, 260, 40, Cake, 0xc89050, 0xe8c080),
    FishStew => ("Fischeintopf", "Kräftig, mit Kräutern.", Food, 280, 0, 85, Bowl, 0xd8a070, 0x8ab0c8),
    Salad => ("Salat", "Frisch und knackig.", Food, 110, 220, 45, Bowl, 0x6ac050, 0xe84030),
    BerryTart => ("Beerentörtchen", "Mit Beeren vom Waldrand.", Food, 260, 0, 70, Cake, 0x6a4ab0, 0xf8d8a8),
    Tea => ("Kamillentee", "Beruhigt und erfrischt.", Food, 130, 0, 35, Jar, 0xf8e8a0, 0xffffff),

    // ------------------------------------------------------------------------------------------------ things to set up
    Chest => ("Truhe", "Bewahrt 30 Stapel auf. A zum Öffnen.", Machine, 0, 0, 0, Box, 0xa8784a, 0xd8b050),
    Sprinkler => ("Sprinkler", "Gießt jeden Morgen die vier Felder um sich.", Machine, 0, 0, 0, Sprinkler, 0xd08050, 0x6ab0e0),
    GoodSprinkler => ("Guter Sprinkler", "Gießt jeden Morgen die acht Felder um sich.", Machine, 0, 0, 0, Sprinkler, 0xc0c8d0, 0x6ab0e0),
    Scarecrow => ("Vogelscheuche", "Wacht über die Felder. Und sieht dabei gut aus.", Machine, 0, 0, 0, Scarecrow, 0xd8b050, 0x8a5a2a),
    PreservesJar => ("Einmachglas", "Macht aus Obst Marmelade, aus Gemüse Eingelegtes.", Machine, 0, 0, 0, Jar, 0xd8e8f0, 0xa8784a),
    CheesePress => ("Käsepresse", "Macht aus Milch Käse.", Machine, 0, 0, 0, Box, 0xc8a070, 0xf8d860),
    Loom => ("Webstuhl", "Webt aus Wolle Stoff.", Machine, 0, 0, 0, Box, 0xa8784a, 0xa8c8e8),
    BeeHouse => ("Bienenhaus", "Gibt alle vier Tage Honig.", Machine, 0, 0, 0, Box, 0xe8c070, 0xf8b830),
    Furnace => ("Schmelzofen", "Schmilzt Erz mit Kohle zu Barren.", Machine, 0, 0, 0, Box, 0x8a8a90, 0xff7a30),
    Mill => ("Handmühle", "Mahlt Weizen zu Mehl.", Machine, 0, 0, 0, Box, 0xb8a888, 0xe8c860),
    WoodPath => ("Holzweg", "Ein Pfad aus Holzplanken.", Machine, 0, 5, 0, Log, 0xb88858, 0x8a6a3a),
    StonePath => ("Steinweg", "Ein Pfad aus flachen Steinen.", Machine, 0, 5, 0, Stone, 0xb8b8b8, 0x8a8a8a),
    Fence => ("Zaun", "Ein Stück Holzzaun.", Machine, 0, 5, 0, Log, 0xc89868, 0x8a6a3a),
    Lantern => ("Laterne", "Leuchtet nachts.", Machine, 0, 0, 0, Lamp, 0xf8c860, 0x5a4a3a),

    // ------------------------------------------------------------------------------------------------ furniture
    Bed => ("Einfaches Bett", "Zum Schlafen. Steht schon im Haus.", Furniture, 0, 0, 0, Bed, 0xc8a070, 0xe8c8c8),
    BigBed => ("Großes Bett", "Bequem und mit Kissen.", Furniture, 200, 800, 0, Bed, 0xb87850, 0xd87878),
    Table => ("Tisch", "Ein Tisch aus Eichenholz.", Furniture, 60, 250, 0, Box, 0xa8784a, 0xd8b080),
    LongTable => ("Langer Tisch", "Mit Tischdecke, für viele Gäste.", Furniture, 120, 500, 0, Box, 0xa8784a, 0xe8e0d0),
    Chair => ("Stuhl", "Ein schlichter Stuhl.", Furniture, 30, 120, 0, Chair, 0xa8784a, 0xd8b080),
    Stool => ("Hocker", "Rund und gemütlich.", Furniture, 20, 80, 0, Chair, 0xb88858, 0xd8b080),
    Shelf => ("Regal", "Für Bücher und Krimskrams.", Furniture, 50, 200, 0, Box, 0x9a6a3a, 0xe8d0a0),
    BigShelf => ("Großes Regal", "Voller Fächer.", Furniture, 90, 380, 0, Box, 0x8a5a2a, 0xe8d0a0),
    Barrel => ("Fass", "Ein altes Eichenfass.", Furniture, 25, 100, 0, Box, 0x9a6a3a, 0x6a6a70),
    Keg => ("Zierfass", "Mit Zapfhahn.", Furniture, 50, 220, 0, Box, 0xa8784a, 0xd8b050),
    Crate => ("Kiste", "Eine stabile Holzkiste.", Furniture, 15, 60, 0, Box, 0xc8a070, 0x8a6a3a),
    Trunk => ("Reisetruhe", "Mit Messingbeschlägen.", Furniture, 70, 300, 0, Box, 0x8a5a2a, 0xd8b050),
    Candles => ("Kerzenständer", "Drei Kerzen, warmes Licht.", Furniture, 30, 150, 0, Lamp, 0xf8e8c8, 0xf8c860),
    Banner => ("Wandbehang", "Ein bunter Stoffbehang.", Furniture, 40, 180, 0, Rug, 0xd84a4a, 0xf8d860),
    BannerBlue => ("Blauer Wandbehang", "Mit Wappenmuster.", Furniture, 40, 180, 0, Rug, 0x4a6ad8, 0xf8f8f8),
    Pumpkinlamp => ("Kürbislaterne", "Grinst freundlich.", Furniture, 30, 0, 0, Lamp, 0xf08828, 0xf8e060),
    PottedPlant => ("Topfpflanze", "Ein bisschen Grün für drinnen.", Furniture, 30, 140, 0, Plant, 0x5ab048, 0xb87850),
    FoodPlate => ("Gedeckter Teller", "Sieht lecker aus. Nur Deko.", Furniture, 20, 90, 0, Bowl, 0xf8f0e0, 0xe0a040),
    Bottles => ("Flaschen", "Bunte Glasflaschen.", Furniture, 15, 70, 0, Bottle, 0x5ab07a, 0xe8f0e8),
    Coins => ("Münzstapel", "Glänzt verlockend. Nur Deko!", Furniture, 0, 1000, 0, Nugget, 0xf8d040, 0xfff0a0),
}

impl Item {
    pub fn name(self) -> &'static str {
        self.def().name
    }
    pub fn cat(self) -> Cat {
        self.def().cat
    }
    pub fn is_tool(self) -> bool {
        self.cat() == Cat::Tool
    }
    /// How many fit on one place in the backpack.
    pub fn stack(self) -> u32 {
        match self.cat() {
            Cat::Tool => 1,
            Cat::Furniture | Cat::Machine if !matches!(self, Item::WoodPath | Item::StonePath | Item::Fence) => 9,
            _ => 99,
        }
    }
    /// Whether the shipping bin takes it.
    pub fn sellable(self) -> bool {
        self.def().sell > 0 && !self.is_tool()
    }
    /// The seed's crop, if this is a seed.
    pub fn crop(self) -> Option<super::crops::CropId> {
        super::crops::CropId::ALL.iter().copied().find(|c| c.def().seed == self)
    }
    pub fn edible(self) -> bool {
        self.def().energy > 0
    }
    /// Fruit (for jam) or vegetable (for pickles)?
    pub fn is_fruit(self) -> bool {
        matches!(self, Item::Strawberry | Item::Melon | Item::Blueberry | Item::Grape | Item::Raspberry | Item::Blackberry | Item::CrystalFruit)
    }
}

/// A pile of one kind of thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Stack {
    pub item: Item,
    pub count: u32,
    /// quality: 0 normal, 1 silver, 2 gold
    #[serde(default)]
    pub q: u8,
}

impl Stack {
    pub fn new(item: Item, count: u32) -> Self {
        Stack { item, count, q: 0 }
    }
    pub fn price(&self) -> u32 {
        let base = self.item.def().sell;
        let k = match self.q {
            1 => 1.25,
            2 => 1.5,
            _ => 1.0,
        };
        (base as f32 * k).round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_is_named_and_painted() {
        for it in Item::ALL {
            let d = it.def();
            assert!(!d.name.is_empty() && !d.desc.is_empty(), "{it:?}");
            assert!(d.color <= 0xffffff && d.accent <= 0xffffff, "{it:?}");
        }
        // (no two share a name)
        let mut names: Vec<&str> = Item::ALL.iter().map(|i| i.name()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(n, names.len(), "two items share a name");
    }

    #[test]
    fn items_save_by_name() {
        let s = serde_json::to_string(&Stack::new(Item::Strawberry, 3)).unwrap();
        assert!(s.contains("Strawberry"));
        let back: Stack = serde_json::from_str(&s).unwrap();
        assert_eq!(back.item, Item::Strawberry);
    }

    #[test]
    fn a_seed_is_cheaper_than_its_harvest() {
        for it in Item::ALL {
            if let Some(c) = it.crop() {
                let d = c.def();
                let harvest = d.harvest.def().sell * d.yield_n.max(1);
                assert!(it.def().buy < harvest * if d.regrow > 0 { 3 } else { 1 }, "{it:?} does not pay");
            }
        }
    }
}
