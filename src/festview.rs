//! A festival day dresses the square: flags all round, warm lights, and the festival's own things.

use crate::game::festival::Festival;
use crate::game::Game;
use crate::states::AppState;
use crate::world::layout::SQUARE;
use crate::world::terrain::Terrain;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Something put up for a festival (taken down after).
#[derive(Component)]
struct FestThing;

/// The day the square is dressed for (if any).
#[derive(Resource, Default)]
struct Dressed(Option<u32>);

/// (model, offset from the square, yaw, scale)
fn things(f: Festival) -> Vec<(&'static str, Vec2, f32, f32)> {
    let mut v = Vec::new();
    // flags all round, in turn
    let flags = ["models/town/flag_red.gltf", "models/town/flag_yellow.gltf", "models/town/flag_blue.gltf", "models/town/flag_green.gltf"];
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU + 0.13;
        v.push((flags[i % 4], Vec2::from_angle(a) * 15.5, -a, 3.6));
    }
    match f {
        Festival::Market => {
            v.push(("models/town/tent.gltf", Vec2::new(12.0, 6.0), -1.2, 3.0));
            v.push(("models/town/crate_A_big.gltf", Vec2::new(10.5, 9.0), 0.4, 3.0));
            v.push(("models/town/sack.gltf", Vec2::new(13.5, 2.5), 1.0, 3.5));
            v.push(("models/town/crate_B_big.gltf", Vec2::new(-12.0, 5.0), 0.2, 3.0));
        }
        Festival::Summer => {
            v.push(("models/dungeon/keg_decorated.glb", Vec2::new(0.0, -12.5), 0.0, 1.4));
            v.push(("models/dungeon/table_long_decorated_A.glb", Vec2::new(11.0, 6.0), 1.2, 1.1));
            v.push(("models/dungeon/table_long_decorated_A.glb", Vec2::new(-11.0, 6.0), -1.2, 1.1));
        }
        Festival::Harvest => {
            v.push(("models/dungeon/table_medium_tablecloth_decorated_B.glb", Vec2::new(0.0, -12.5), 0.0, 1.2));
            v.push(("models/town/crate_A_big.gltf", Vec2::new(-3.0, -12.5), 0.3, 2.6));
            v.push(("models/town/sack.gltf", Vec2::new(3.2, -12.2), 0.8, 3.0));
            v.push(("models/town/building_grain.gltf", Vec2::new(-13.0, -4.0), 0.9, 1.6));
        }
        Festival::Lights => {
            for i in 0..10 {
                let a = i as f32 / 10.0 * TAU;
                v.push(("models/dungeon/candle_triple.glb", Vec2::from_angle(a) * 12.0, a, 1.6));
            }
        }
    }
    v
}

fn dress_square(mut commands: Commands, game: Res<Game>, mut dressed: ResMut<Dressed>, server: Res<AssetServer>, terrain: Res<Terrain>, old: Query<Entity, With<FestThing>>) {
    if !game.is_changed() {
        return;
    }
    let today = game.festival_today().map(|_| game.day);
    if dressed.0 == today {
        return;
    }
    dressed.0 = today;
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(f) = game.festival_today() else { return };
    for (path, off, yaw, scale) in things(f) {
        let p = SQUARE + off;
        let h = terrain.height(p.x, p.y);
        commands.spawn((
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
            Transform::from_xyz(p.x, h - 0.05, p.y).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(scale)),
            FestThing,
            DespawnOnExit(AppState::Playing),
        ));
    }
    // warm lights over the square (they show at dusk)
    let col = if f == Festival::Lights { Color::srgb(1.0, 0.75, 0.45) } else { Color::srgb(1.0, 0.85, 0.6) };
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.5;
        let p = SQUARE + Vec2::from_angle(a) * 11.0;
        let h = terrain.height(p.x, p.y);
        commands.spawn((PointLight { color: col, intensity: 250_000.0, range: 14.0, ..default() }, Transform::from_xyz(p.x, h + 3.5, p.y), FestThing, DespawnOnExit(AppState::Playing)));
    }
}

pub struct FestViewPlugin;

/// A game loaded on a festival day says so, as the morning would have.
fn greet(game: Res<Game>, mut toasts: MessageWriter<crate::ui::Toast>) {
    if let Some(f) = game.festival_today().filter(|_| game.hour() < crate::game::festival::TO && !game.joined_festival()) {
        let sub = if f == Festival::Lights { format!("{} Dein Wichtel: {}.", f.about(), game.wichtel().name()) } else { f.about().to_string() };
        toasts.write(crate::ui::Toast::banner(&format!("Heute: {}!", f.name()), &sub));
    }
}

impl Plugin for FestViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dressed>()
            .add_systems(OnEnter(AppState::Playing), (|mut d: ResMut<Dressed>| d.0 = None, greet))
            .add_systems(Update, dress_square.run_if(in_state(AppState::Playing)));
    }
}
