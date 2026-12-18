//! Under the earth: the mines, ruins and crypts (they come in a later version). For now nothing is down there.

use bevy::prelude::*;

pub fn walkable(_p: Vec2) -> bool {
    false
}

pub fn name_at(_p: Vec2) -> &'static str {
    "Unter der Erde"
}
