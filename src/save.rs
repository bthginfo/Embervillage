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
}

pub fn save(slot: usize, game: &Game) -> Result<(), String> {
    let dir = crate::platform::data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string(game).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("hof_{slot}.json.tmp"));
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path(slot)).map_err(|e| e.to_string())
}

pub fn load(slot: usize) -> Result<Game, String> {
    let s = std::fs::read_to_string(path(slot)).map_err(|e| e.to_string())?;
    let g: Game = serde_json::from_str(&s).map_err(|e| format!("Spielstand beschädigt: {e}"))?;
    if g.version > SAVE_VERSION {
        return Err(format!("Spielstand ist von einer neueren Version ({}).", g.version));
    }
    Ok(migrate(g))
}

/// Bring an older save up to date.
fn migrate(mut g: Game) -> Game {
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

pub fn meta(slot: usize) -> Option<Meta> {
    let g = load(slot).ok()?;
    Some(Meta { name: g.name.clone(), farm: g.farm_name.clone(), date: format!("{} · Jahr {}", g.date_text(), g.year()), money: g.money })
}

pub fn delete(slot: usize) {
    let _ = std::fs::remove_file(path(slot));
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
