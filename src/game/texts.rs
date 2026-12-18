//! Checks on the game's words: quotes that open and close, no doubled marks, and the mayor who says "Sie".

use super::festival::Festival;
use super::friends::FAVORS;
use super::scenes::SCENES;
use super::village::Npc;
use super::Game;

/// Everything a person can say (lines, scenes, wishes, festival words), with who says it.
fn all_words() -> Vec<(Npc, String)> {
    let mut v = Vec::new();
    for n in Npc::ALL {
        let d = n.def();
        v.push((n, d.hello.to_string()));
        v.extend(d.lines.iter().chain(d.friend_lines).chain(d.season_lines.iter()).map(|l| (n, l.to_string())));
    }
    for s in SCENES {
        v.extend(s.lines.iter().map(|l| (s.npc, l.to_string())));
    }
    for f in FAVORS {
        v.push((f.giver, f.text.to_string()));
    }
    // (the festival words, for everyone, before and after taking part)
    let mut g = Game::new(9, "T", "H", 0);
    for f in Festival::ALL {
        g.day = f.season() as u32 * super::DAYS_PER_SEASON + f.day() - 1;
        g.clock = 10 * 60;
        for joined in [false, true] {
            g.festival_joined = joined.then_some(g.day);
            for n in Npc::ALL {
                // (each person once as the drawn one at the Lights)
                v.push((n, g.festival_line(n, f)));
            }
        }
    }
    v
}

#[test]
fn quotes_open_and_close() {
    for (n, l) in all_words() {
        assert!(!l.trim().is_empty(), "{n:?}: an empty line");
        assert!(!l.contains("„„") && !l.contains("““") && !l.contains("\"\""), "{n:?}: doubled quotes in {l}");
        assert!(!l.contains('"'), "{n:?}: straight quotes in {l}");
        assert_eq!(l.matches('„').count(), l.matches('“').count(), "{n:?}: quotes do not close in {l}");
    }
}

#[test]
fn the_mayor_says_sie() {
    const DU: [&str; 9] = ["du", "dich", "dir", "dein", "deine", "deinen", "deinem", "deiner", "bleib"];
    for (n, l) in all_words() {
        if n != Npc::Albrecht {
            continue;
        }
        // („das Du anbieten“ is about the word, not to the player)
        let l = l.replace("das Du", "");
        for w in l.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()) {
            assert!(!DU.contains(&w.to_lowercase().as_str()), "Albrecht says „{w}“ in: {l}");
        }
    }
}

#[test]
fn lines_fit_the_talk_panel() {
    // (the panel has room for about three lines of text)
    for (n, l) in all_words() {
        assert!(l.chars().count() <= 230, "{n:?}: too long ({} chars): {l}", l.chars().count());
    }
}
