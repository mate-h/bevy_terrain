//! The smallest terrain that runs in the browser (WebGPU): a heightfield generated in code, the debug material, a
//! free camera. No atmosphere, no big_space.
//!
//! Desktop: `cargo run --example web --no-default-features`
//! Browser: `cargo build --release --example web --target wasm32-unknown-unknown --no-default-features --features webgpu`,
//! then `wasm-bindgen --target web` and open web/index.html (see web/README.md).

use bevy::{
    camera_controller::free_camera::{FreeCamera, FreeCameraPlugin},
    prelude::*,
};
use bevy_terrain::prelude::*;

const SIDE: f64 = 4096.0;
const RESOLUTION: u32 = 1024;
const MAX_HEIGHT: f32 = 600.0;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#bevy".into()),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            }),
            FreeCameraPlugin,
            TerrainPlugin,
            TerrainMaterialPlugin::<DebugTerrainMaterial>::default(),
        ))
        .insert_resource(TerrainSettings::default())
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, mut configs: ResMut<Assets<TerrainConfig>>) {
    let heights = (0..RESOLUTION * RESOLUTION)
        .map(|i| {
            let (x, y) = ((i % RESOLUTION) as f32 / RESOLUTION as f32, (i / RESOLUTION) as f32 / RESOLUTION as f32);
            let r = ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt();
            MAX_HEIGHT * (0.5 + 0.25 * (x * 17.0).sin() * (y * 13.0).cos() + 0.25 * (1.0 - 2.0 * r).max(0.0))
        })
        .collect();
    let config = configs.add(TerrainConfig::from_heightfield(
        &Heightfield::new(RESOLUTION, RESOLUTION, heights),
        &HeightfieldSettings::new(SIDE),
    ));
    commands.spawn((DirectionalLight::default(), Transform::from_xyz(1.0, 1.0, 0.3).looking_at(Vec3::ZERO, Vec3::Y)));
    let view = commands
        .spawn((
            Camera3d::default(),
            Transform::from_xyz(0.0, 1200.0, SIDE as f32 * 0.6).looking_at(Vec3::ZERO, Vec3::Y),
            FreeCamera { walk_speed: 200.0, run_speed: 1000.0, ..default() },
        ))
        .id();
    commands.spawn_terrain(config, TerrainViewConfig::default(), DebugTerrainMaterial::default(), view);
}
