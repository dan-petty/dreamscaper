//! Environmental resources, diurnal cycle clock, and the embedded terrain config.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Diurnal cycle clock managing day/night progression.
#[derive(Resource, Debug, Clone, Reflect)]
pub struct GameTimeOfDay {
    /// Elapsed in-game time in seconds within current cycle.
    pub current_time: f32,
    /// Full length of one complete 24-hour cycle in real-world seconds.
    pub day_length_seconds: f32,
    /// Normalized time of day (0.0 = dawn, 0.25 = noon, 0.5 = dusk, 0.75 = midnight).
    pub normalized_time: f32,
}

impl Default for GameTimeOfDay {
    fn default() -> Self {
        Self {
            current_time: 30.0, // Start at noon
            day_length_seconds: 120.0,
            normalized_time: 0.25,
        }
    }
}

impl GameTimeOfDay {
    /// Height of the sun in [-1.0, 1.0]: 0.0 at dawn, 1.0 at noon, 0.0 at dusk, -1.0 at midnight.
    pub fn sun_elevation(&self) -> f32 {
        (self.normalized_time * std::f32::consts::TAU).sin()
    }

    /// True exactly while the sun is above the horizon, that is from 0.0 to 0.5.
    pub fn is_daytime(&self) -> bool {
        self.sun_elevation() > 0.0
    }
}

/// Global environmental ambient settings.
#[derive(Resource, Debug, Clone)]
pub struct EnvironmentSettings {
    pub ambient_light: Vec3,
    pub base_moisture: f32,
    pub base_temperature: f32,
}

impl Default for EnvironmentSettings {
    fn default() -> Self {
        Self {
            ambient_light: Vec3::new(1.0, 1.0, 1.0),
            base_moisture: 0.5,
            base_temperature: 22.0,
        }
    }
}

use crate::engine::ecs::components::TileType;

/// Visual and ecological theme dictating landscape look and feel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TerrainTheme {
    #[default]
    Verdant,
    Celestial,
    Obsidian,
    Autumnal,
}

/// Comprehensive configurable parameters directing procedural scene generation.
///
/// Every value lives in `assets/data/terrain_config.json`, which is embedded at compile time,
/// so an edit to that file needs a rebuild.
#[derive(Resource, Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TerrainConfig {
    pub width: u32,
    pub height: u32,
    pub wave_expansion_speed: f32,
    pub elevation_scale: f32,
    pub frequency: f32,
    pub roughness: f32,
    pub water_threshold: f32,
    pub sand_threshold: f32,
    pub meadow_threshold: f32,
    pub forest_threshold: f32,
    pub feature_density: f32,
    pub theme: TerrainTheme,
}

/// Terrain parameters embedded at compile time, so the wasm target needs no filesystem.
const TERRAIN_CONFIG_JSON: &str = include_str!("../../../assets/data/terrain_config.json");

impl TerrainConfig {
    /// Parses the embedded `assets/data/terrain_config.json`.
    fn from_embedded_json() -> Self {
        serde_json::from_str(TERRAIN_CONFIG_JSON)
            .expect("assets/data/terrain_config.json must parse into TerrainConfig")
    }
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self::from_embedded_json()
    }
}

/// Deterministic 2D procedural landscape evaluation based on configurable parameters.
pub fn evaluate_terrain_sample(x: f32, y: f32, config: &TerrainConfig) -> (i32, TileType, f32) {
    let freq = config.frequency;
    // Multi-octave harmonic combination
    let oct1 = ((x * freq).sin() * (y * freq).cos() + 1.0) * 0.5;
    let oct2 = (((x * 2.3 * freq) + 1.3).cos() * ((y * 2.1 * freq) + 2.7).sin() + 1.0) * 0.5;
    let raw_val = oct1 * (1.0 - config.roughness) + oct2 * config.roughness;
    let clamped_val = raw_val.clamp(0.0, 1.0);

    let (elevation, tile_type) = if clamped_val < config.water_threshold {
        (0, TileType::Water)
    } else if clamped_val < config.sand_threshold {
        (0, TileType::Sand)
    } else if clamped_val < config.meadow_threshold {
        (1, TileType::Meadow)
    } else if clamped_val < config.forest_threshold {
        (1, TileType::Forest)
    } else {
        let max_elev = config.elevation_scale.round() as i32;
        let elev = 1
            + (((clamped_val - config.forest_threshold)
                / (1.0 - config.forest_threshold).max(0.01))
                * (max_elev.max(1) as f32))
                .round() as i32;
        (elev, TileType::Stone)
    };

    (elevation, tile_type, clamped_val)
}

/// Resource plugin registering environment clocks and the terrain config.
pub struct ResourcePlugin;

impl Plugin for ResourcePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameTimeOfDay>()
            .init_resource::<EnvironmentSettings>()
            .init_resource::<TerrainConfig>()
            .add_systems(Update, advance_time_of_day);
    }
}

/// Advances the diurnal clock and adjusts ambient lighting.
fn advance_time_of_day(
    time: Res<Time>,
    mut clock: ResMut<GameTimeOfDay>,
    mut env: ResMut<EnvironmentSettings>,
) {
    clock.current_time = (clock.current_time + time.delta_secs()) % clock.day_length_seconds;
    clock.normalized_time = clock.current_time / clock.day_length_seconds;

    // Modulate ambient lighting based on solar curve
    let sun_factor = clock.sun_elevation().max(0.1);
    env.ambient_light = Vec3::splat(0.2 + (sun_factor * 0.8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_night_ambient_light_holds_the_sun_floor() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(GameTimeOfDay {
                current_time: 90.0,
                day_length_seconds: 120.0,
                normalized_time: 0.75,
            })
            .insert_resource(EnvironmentSettings::default())
            .add_systems(Update, advance_time_of_day);

        // The first update of bevy_time has a zero delta, so the clock stays at midnight.
        app.update();

        let ambient = app.world().resource::<EnvironmentSettings>().ambient_light;
        assert!(
            (ambient - Vec3::splat(0.28)).length() < 1e-6,
            "the night floor 0.1 of the sun curve gives 0.28, got {ambient:?}"
        );
    }
}
