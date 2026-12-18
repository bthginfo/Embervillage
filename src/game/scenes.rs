//! Heart scenes: at four, eight and ten hearts each person has something to tell (and sometimes to give).

use super::items::{Item, Stack};
use super::village::Npc;
use super::{Ev, Game};

pub struct Scene {
    /// kept in the save: never change one
    pub id: &'static str,
    pub npc: Npc,
    pub hearts: u32,
    pub lines: &'static [&'static str],
    pub gift: Option<(Item, u32)>,
}

pub const SCENES: &[Scene] = &[
    // Hanne
    Scene { id: "hanne4", npc: Npc::Hanne, hearts: 4, lines: &[
        "Hanne holt ein altes Foto aus der Schürzentasche.",
        "„Das ist dein Hof, vor dreißig Jahren. Siehst du die Erdbeeren? Da hat meine Mutter jeden Sommer eingekauft.“",
        "„Sie hat immer gesagt: Ein Hof ist so gut wie die Hände, die ihn pflegen.“",
        "„Ich glaube, sie hätte dich gemocht.“",
    ], gift: None },
    Scene { id: "hanne8", npc: Npc::Hanne, hearts: 8, lines: &[
        "„Manchmal denke ich, ich sollte den Laden abgeben. Und dann kommst du rein und kaufst Samen, und ich weiß wieder, warum ich das mache.“",
        "„Hier. Die Pflanze stand dreißig Jahre im Fenster meiner Mutter. Bei dir hat sie es gut.“",
    ], gift: Some((Item::PottedPlant, 1)) },
    Scene { id: "hanne10", npc: Npc::Hanne, hearts: 10, lines: &[
        "„Weißt du was? Du gehörst jetzt zur Familie. Ob du willst oder nicht.“",
        "„Ich hab dir Dünger zurückgelegt. Viel Dünger. Sag nichts, nimm ihn einfach.“",
    ], gift: Some((Item::Fertilizer, 30)) },
    // Bruno
    Scene { id: "bruno4", npc: Npc::Bruno, hearts: 4, lines: &[
        "Bruno wird ungewöhnlich still.",
        "„Mein Vater war Bergmann. Ebene vierzig, jeden Tag. Er hat immer gesagt, unten im Berg schlägt ein Herz aus Glut.“",
        "„Ich hab's ihm nie geglaubt. Aber wenn du da unten bist … pass auf dich auf, ja?“",
    ], gift: None },
    Scene { id: "bruno8", npc: Npc::Bruno, hearts: 8, lines: &[
        "„Du kommst oft vorbei. Das tun nicht viele. Die meisten finden mich zu laut.“",
        "„Nimm die Barren. Ich hab zu viele, und du baust ja dauernd irgendwas.“",
    ], gift: Some((Item::IronBar, 5)) },
    Scene { id: "bruno10", npc: Npc::Bruno, hearts: 10, lines: &[
        "Bruno räuspert sich lange.",
        "„Ich bin froh, dass du da bist. So. Jetzt ist es gesagt. Hier, Gold. Und jetzt raus, ich hab zu tun.“",
    ], gift: Some((Item::GoldBar, 3)) },
    // Greta
    Scene { id: "greta4", npc: Npc::Greta, hearts: 4, lines: &[
        "„In meiner Werkstatt steht ein halbfertiger Stuhl. Mein erster. Ich war zwölf. Ein Bein ist zu kurz.“",
        "„Ich hab ihn nie fertig gemacht. Damit ich nicht vergesse, wie man anfängt.“",
    ], gift: None },
    Scene { id: "greta8", npc: Npc::Greta, hearts: 8, lines: &[
        "„Ich hab etwas für dein Haus gebaut. Einfach so, weil mir danach war.“",
        "„Wenn's wackelt, sag Bescheid. Es wackelt nicht.“",
    ], gift: Some((Item::BigShelf, 1)) },
    Scene { id: "greta10", npc: Npc::Greta, hearts: 10, lines: &[
        "„Weißt du, warum ich hier geblieben bin, statt in die Stadt zu gehen? Wegen Leuten wie dir.“",
        "„Hartholz, das beste aus meinem Lager. Bau dir was Schönes.“",
    ], gift: Some((Item::Hardwood, 40)) },
    // Ole
    Scene { id: "ole4", npc: Npc::Ole, hearts: 4, lines: &[
        "Ole drückt dir eine Kostprobe in die Hand. „Neues Rezept. Sag ehrlich.“",
        "Du probierst. Es ist … ungewöhnlich. Ole lacht schallend.",
        "„Ehrlichkeit! Endlich mal jemand. Die anderen sagen immer nur ‚lecker‘.“",
    ], gift: None },
    Scene { id: "ole8", npc: Npc::Ole, hearts: 8, lines: &[
        "„Weißt du, was das Wirtshaus braucht? Gäste, die wiederkommen. Und du kommst wieder.“",
        "„Hier, für zu Hause. Damit du nicht vergisst, wo es das beste Essen gibt.“",
    ], gift: Some((Item::FishStew, 3)) },
    Scene { id: "ole10", npc: Npc::Ole, hearts: 10, lines: &[
        "„Im Wirtshaus hängt jetzt ein kleines Schild über dem Tisch am Fenster: ‚Reserviert‘.“",
        "„Das ist dein Platz. Für immer. Und die Kerzen sind für deinen Tisch daheim – damit's bei dir auch so warm ist.“",
    ], gift: Some((Item::Candles, 1)) },
    // Marta
    Scene { id: "marta4", npc: Npc::Marta, hearts: 4, lines: &[
        "„Ich hab ein Huhn, Berta, das läuft mir hinterher wie ein Hund. Sie glaubt, sie ist meine Tochter.“",
        "„Tiere merken, wer es gut mit ihnen meint. Leute übrigens auch.“",
    ], gift: None },
    Scene { id: "marta8", npc: Npc::Marta, hearts: 8, lines: &[
        "„Ich hab ein gutes Gefühl bei dir. Bei Tieren und bei Leuten irre ich mich selten.“",
        "„Heu für den Winter. Deine Tiere sollen nicht frieren.“",
    ], gift: Some((Item::Hay, 60)) },
    Scene { id: "marta10", npc: Npc::Marta, hearts: 10, lines: &[
        "„Weißt du, was das Schönste ist? Wenn du über den Hof gehst und alle Tiere dich begrüßen.“",
        "„So geht's mir, wenn du vorbeikommst. Ein bisschen jedenfalls.“",
    ], gift: Some((Item::Cheese, 3)) },
    // Albrecht
    Scene { id: "albrecht4", npc: Npc::Albrecht, hearts: 4, lines: &[
        "Albrecht senkt die Stimme. „Darf ich Ihnen etwas gestehen? Ich wollte nie Bürgermeister werden.“",
        "„Ich wollte Gärtner sein. Aber dann hat mich keiner gefragt, ob ich will.“",
        "„Ihr Hof erinnert mich daran, dass es nie zu spät ist für einen Garten.“",
    ], gift: None },
    Scene { id: "albrecht8", npc: Npc::Albrecht, hearts: 8, lines: &[
        "„Die Chronik von Glimmbach hat ein neues Kapitel. Es handelt von Ihnen.“",
        "„Das Banner hing früher im Rathaus. Es gehört jetzt in Ihr Haus.“",
    ], gift: Some((Item::Banner, 1)) },
    Scene { id: "albrecht10", npc: Npc::Albrecht, hearts: 10, lines: &[
        "„In dreißig Jahren als Bürgermeister habe ich niemandem das Du angeboten. Dabei bleibt es. Aber bei Ihnen fällt es mir zum ersten Mal schwer.“",
        "Albrecht lächelt. „Aber nehmen Sie das hier. Aus der Gemeindekasse. Für besondere Verdienste.“",
    ], gift: Some((Item::Coins, 1)) },
    // Lina
    Scene { id: "lina4", npc: Npc::Lina, hearts: 4, lines: &[
        "Lina zeigt dir ihre Muschelsammlung. „Die da hab ich am Tag gefunden, als mein Papa weggegangen ist.“",
        "„Oma sagt, er kommt zurück. Ich glaub ihr. Meistens.“",
    ], gift: None },
    Scene { id: "lina8", npc: Npc::Lina, hearts: 8, lines: &[
        "„Ich hab dir was gemalt! Das bist du. Und das ist deine Kuh. Oder dein Hund. Weiß ich selber nicht mehr.“",
        "„Und die Muschel ist auch für dich. Das ist meine zweitschönste!“",
    ], gift: Some((Item::Seashell, 1)) },
    Scene { id: "lina10", npc: Npc::Lina, hearts: 10, lines: &[
        "„Dich hab ich am allerliebsten auf der ganzen Insel. Nach Oma. Aber Oma zählt nicht, die ist Oma.“",
        "„Hier, mein größter Schatz: ein lila Stein. Den hat Papa mal aus der Mine mitgebracht. Pass gut drauf auf!“",
    ], gift: Some((Item::Amethyst, 1)) },
    // Kuno
    Scene { id: "kuno4", npc: Npc::Kuno, hearts: 4, lines: &[
        "Kuno schaut lange in die Ferne. „Meine Frau hat beim Angeln immer neben mir gesessen. Hat nie was gefangen. War ihr egal.“",
        "„Sie sagte: Ich angle nicht nach Fischen, Kuno. Ich angle nach Ruhe.“",
    ], gift: None },
    Scene { id: "kuno8", npc: Npc::Kuno, hearts: 8, lines: &[
        "„Du hast ein Händchen fürs Wasser. Das sieht man nicht oft.“",
        "„Nimm die. Frische Forellen, heute früh gefangen. Die besten beißen, bevor der Nebel weg ist.“",
    ], gift: Some((Item::Trout, 5)) },
    Scene { id: "kuno10", npc: Npc::Kuno, hearts: 10, lines: &[
        "„Wenn ich mal nicht mehr da bin, wer angelt dann die Goldflosse? Du. Ganz klar.“",
        "„Hier, die drei schönsten Lachse aus meinem Fang. Und wenn du die Goldflosse hast, zeigst du sie mir zuerst.“",
    ], gift: Some((Item::Salmon, 3)) },
    // Selma
    Scene { id: "selma4", npc: Npc::Selma, hearts: 4, lines: &[
        "Selma hält inne und lauscht. „Hörst du das? Der Wald atmet. Sogar bis hierher.“",
        "„Die meisten hören nur Wind. Du hast zugehört. Das merke ich mir.“",
    ], gift: None },
    Scene { id: "selma8", npc: Npc::Selma, hearts: 8, lines: &[
        "„Ich hab Tee für dich gemischt. Kamille, Minze, und etwas, das ich dir nicht verrate.“",
        "„Wenn du müde bist, trink ihn. Dann geht's wieder.“",
    ], gift: Some((Item::Tea, 6)) },
    Scene { id: "selma10", npc: Npc::Selma, hearts: 10, lines: &[
        "„Morcheln wachsen im Frühling dort, wo im Herbst das Laub am dicksten lag. Das wissen nur wenige. Jetzt du.“",
        "„Und die hier hab ich letzten Herbst gefunden. Für dich.“",
    ], gift: Some((Item::Morel, 3)) },
];

impl Game {
    /// A scene that waits for this person (hearts reached, not seen yet): the earliest first.
    pub fn scene_due(&self, n: Npc) -> Option<usize> {
        let h = self.bond(n).hearts();
        SCENES.iter().position(|s| s.npc == n && h >= s.hearts && !self.scenes_seen.iter().any(|d| d == s.id))
    }

    /// Play it: mark it seen, give what comes with it.
    pub(super) fn play_scene(&mut self, i: usize, ev: &mut Vec<Ev>) {
        let s = &SCENES[i];
        self.scenes_seen.push(s.id.to_string());
        ev.push(Ev::Scene(i));
        if let Some((it, c)) = s.gift {
            self.give(Stack::new(it, c), ev);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Cmd;

    #[test]
    fn every_person_has_three_scenes_with_their_own_ids() {
        for n in Npc::ALL {
            let mine: Vec<u32> = SCENES.iter().filter(|s| s.npc == n).map(|s| s.hearts).collect();
            assert_eq!(mine, vec![4, 8, 10], "{n:?}");
        }
        for (i, s) in SCENES.iter().enumerate() {
            assert!(SCENES[..i].iter().all(|o| o.id != s.id), "{}", s.id);
            assert!(!s.lines.is_empty());
        }
    }

    #[test]
    fn a_scene_plays_once_at_its_hearts() {
        let mut g = Game::new(6, "T", "H", 0);
        g.bonds.entry(Npc::Bruno).or_default().met = true;
        g.bonds.entry(Npc::Bruno).or_default().points = 4 * super::super::village::HEART;
        let ev = g.apply(Cmd::Talk(Npc::Bruno)).unwrap();
        let i = SCENES.iter().position(|s| s.id == "bruno4").unwrap();
        assert!(ev.contains(&Ev::Scene(i)));
        let ev = g.apply(Cmd::Talk(Npc::Bruno)).unwrap();
        assert!(!ev.iter().any(|e| matches!(e, Ev::Scene(_))), "once");
        // eight hearts: a scene with a gift, but not a second scene the same day
        g.bonds.entry(Npc::Bruno).or_default().points = 8 * super::super::village::HEART;
        let ev = g.apply(Cmd::Talk(Npc::Bruno)).unwrap();
        assert!(!ev.iter().any(|e| matches!(e, Ev::Scene(_))), "one a day");
        assert!(!g.inv.has(Item::IronBar, 5));
        g.day += 1;
        g.apply(Cmd::Talk(Npc::Bruno)).unwrap();
        assert!(g.inv.has(Item::IronBar, 5));
    }
}
