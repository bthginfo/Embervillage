//! Saving and loading: three places, each a JSON file with the save's version in it. Written to a new file first
//! and then moved over the old one, so that a save cut off half way never destroys the last good one.

use crate::game::{Game, SAVE_VERSION};
use std::path::PathBuf;

pub const SLOTS: usize = 3;

fn path(slot: usize) -> PathBuf {
    crate::platform::data_dir().join(format!("hof_{slot}.json"))
}

/// What the title shows of a save.
#[derive(Clone, Debug)]
pub struct Meta {
    pub name: String,
    pub farm: String,
    pub date: String,
    pub money: u64,
    /// there, but it cannot be read
    pub broken: bool,
}

/// The save before the last one: kept, in case the last one cannot be read.
fn backup(slot: usize) -> PathBuf {
    crate::platform::data_dir().join(format!("hof_{slot}.json.bak"))
}

pub fn save(slot: usize, game: &Game) -> Result<(), String> {
    let dir = crate::platform::data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string(game).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("hof_{slot}.json.tmp"));
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    // (the last good save becomes the backup, but only one that can still be read)
    if read(&path(slot)).is_ok() {
        let _ = std::fs::copy(path(slot), backup(slot));
    }
    std::fs::rename(&tmp, path(slot)).map_err(|e| e.to_string())
}

fn read(p: &std::path::Path) -> Result<Game, String> {
    let s = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
    let g: Game = serde_json::from_str(&s).map_err(|e| format!("Spielstand beschädigt: {e}"))?;
    if g.version > SAVE_VERSION {
        return Err(format!("Spielstand ist von einer neueren Version ({}).", g.version));
    }
    Ok(g)
}

/// The save of this place; if it cannot be read, the one before it.
pub fn load(slot: usize) -> Result<Game, String> {
    match read(&path(slot)) {
        Ok(g) => Ok(migrate(g)),
        Err(e) => read(&backup(slot)).map(migrate).map_err(|_| e),
    }
}

/// Bring an older save up to date.
pub(crate) fn migrate(mut g: Game) -> Game {
    // (a farm from before the tale was told has had its first day, and knows how it came here)
    if g.version < 2 {
        g.guide = crate::game::story::GUIDE.len() as u8;
        g.intro_seen = true;
        g.heart_for_old_save();
    }
    g.version = SAVE_VERSION;
    // (a game saved down in the mine goes on up on the island: the floor itself is not kept)
    g.mine.floor = 0;
    g.mine.broken.clear();
    g.mine.hits.clear();
    g.mine.foe_dmg.clear();
    g.mine.slain.clear();
    g.fill_book_from_old_save();
    g
}

/// What the title shows; a save that is there but cannot be read shows as such (never as a free place to start anew).
pub fn meta(slot: usize) -> Option<Meta> {
    if !path(slot).exists() && !backup(slot).exists() {
        return None;
    }
    Some(match load(slot) {
        Ok(g) => Meta { name: g.name.clone(), farm: g.farm_name.clone(), date: format!("{} · Jahr {}", g.date_text(), g.year()), money: g.money, broken: false },
        Err(e) => Meta { name: e.chars().take(60).collect(), farm: "Spielstand lässt sich nicht laden".into(), date: String::new(), money: 0, broken: true },
    })
}

pub fn delete(slot: usize) {
    let _ = std::fs::remove_file(path(slot));
    let _ = std::fs::remove_file(backup(slot));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_save_falls_back_and_is_never_taken_for_a_free_place() {
        // (the only test that touches the disk: its own folder)
        let dir = std::env::temp_dir().join(format!("embervillage-save-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        unsafe { std::env::set_var("EMBERVILLAGE_DATA", &dir) };
        let mut g = Game::new(3, "Test", "Hof", 0);
        save(2, &g).unwrap();
        g.money = 777;
        save(2, &g).unwrap();
        assert_eq!(load(2).unwrap().money, 777);
        // the last save cut off: the one before it loads
        std::fs::write(path(2), "{ kaputt").unwrap();
        assert_eq!(load(2).unwrap().money, Game::new(3, "Test", "Hof", 0).money);
        assert!(!meta(2).unwrap().broken);
        // both unreadable: the title shows a broken save, not an empty place
        std::fs::write(backup(2), "auch kaputt").unwrap();
        assert!(load(2).is_err());
        assert!(meta(2).unwrap().broken);
        delete(2);
        assert!(meta(2).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_game_saved_in_the_mine_loads_up_on_the_island() {
        let mut g = Game::new(1, "Test", "Hof", 0);
        g.mine.floor = 7;
        g.mine.broken.push(3);
        let g: Game = serde_json::from_str(&serde_json::to_string(&g).expect("save")).expect("load");
        let g = migrate(g);
        assert_eq!(g.mine.floor, 0);
        assert!(g.mine.broken.is_empty());
    }

    #[test]
    fn a_farm_from_before_the_tale_skips_the_first_day_and_gets_the_heart() {
        let mut g = Game::new(1, "Test", "Hof", 0);
        g.mine.treasure = true;
        let mut v = serde_json::to_value(&g).unwrap();
        // (as 3.0 wrote it: version 1, without the tale's fields)
        let o = v.as_object_mut().unwrap();
        o.insert("version".into(), 1.into());
        for k in ["guide", "intro_seen", "beacon_lit"] {
            o.remove(k);
        }
        let g = migrate(serde_json::from_value(v).unwrap());
        assert!(g.intro_seen && g.guide as usize == crate::game::story::GUIDE.len());
        assert_eq!(g.inv.count(crate::game::items::Item::EmberHeart), 1);
        // (and only once)
        let again = migrate(g.clone());
        assert_eq!(again, g);
    }
}
