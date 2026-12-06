//! Unit tests for engine math, coordinates, resources, and terrain genesis.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use dreamscaper::engine::ecs::components::{
    DynamicTile, FeatureType, GridPosition, TerrainDevelopmentState, TileType,
};
use dreamscaper::engine::renderer::{
    grid_to_isometric, isometric_to_grid, DEFAULT_TILE_HEIGHT, DEFAULT_TILE_WIDTH,
};
use dreamscaper::engine::resources::{
    evaluate_terrain_sample, GameTimeOfDay, TerrainConfig, TerrainTheme,
};
use dreamscaper::game::map::{select_landscape_feature, tile_hash, update_tile_conditions};

#[test]
fn test_isometric_projection_roundtrip() {
    let original_x = 10.0;
    let original_y = 15.0;
    let elevation = 0.0;

    let screen_pos = grid_to_isometric(
        original_x,
        original_y,
        elevation,
        DEFAULT_TILE_WIDTH,
        DEFAULT_TILE_HEIGHT,
    );

    let recovered_grid = isometric_to_grid(
        screen_pos.x,
        screen_pos.y,
        DEFAULT_TILE_WIDTH,
        DEFAULT_TILE_HEIGHT,
    );

    assert!(
        (original_x - recovered_grid.x).abs() < 1e-4,
        "X coordinate should roundtrip"
    );
    assert!(
        (original_y - recovered_grid.y).abs() < 1e-4,
        "Y coordinate should roundtrip"
    );
}

#[test]
fn test_isometric_origin_maps_to_zero() {
    let screen_origin = grid_to_isometric(0.0, 0.0, 0.0, DEFAULT_TILE_WIDTH, DEFAULT_TILE_HEIGHT);
    assert_eq!(screen_origin, Vec2::ZERO);
}

#[test]
fn test_diurnal_cycle_day_night_transition() {
    let mut clock = GameTimeOfDay {
        current_time: 0.0,
        day_length_seconds: 100.0,
        normalized_time: 0.0,
    };

    // 0.0 = dawn, not yet day
    assert!(!clock.is_daytime());

    // 0.35 = afternoon / daytime
    clock.normalized_time = 0.35;
    assert!(clock.is_daytime());

    // 0.85 = between midnight and dawn / night
    clock.normalized_time = 0.85;
    assert!(!clock.is_daytime());
}

#[test]
fn test_is_daytime_follows_sun_elevation() {
    let mut clock = GameTimeOfDay {
        current_time: 0.0,
        day_length_seconds: 100.0,
        normalized_time: 0.0,
    };

    // 0.0 dawn, 0.1 early day, 0.25 noon, 0.45 late afternoon, 0.5 dusk, 0.55 after dusk,
    // 0.75 midnight.
    let cases = [
        (0.0, false),
        (0.1, true),
        (0.25, true),
        (0.45, true),
        (0.5, false),
        (0.55, false),
        (0.75, false),
    ];

    for (normalized_time, expected) in cases {
        clock.normalized_time = normalized_time;
        assert_eq!(
            clock.is_daytime(),
            expected,
            "normalized time {normalized_time} should be day = {expected}, sun elevation {}",
            clock.sun_elevation()
        );
    }
}

/// Builds an app that drifts one tile with the given frame delta, and returns its entity.
fn tile_drift_app(delta: Duration, clock: GameTimeOfDay, tile: DynamicTile) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(delta))
        .insert_resource(clock)
        .add_systems(Update, update_tile_conditions);
    let entity = app.world_mut().spawn(tile).id();
    (app, entity)
}

/// Runs `updates` frames of the given delta after one zero-delta warm-up frame.
fn run_drift(app: &mut App, updates: u32) {
    // The first update of bevy_time has a zero delta, so it drifts nothing.
    app.update();
    for _ in 0..updates {
        app.update();
    }
}

fn tile_of(app: &App, entity: Entity) -> DynamicTile {
    app.world()
        .get::<DynamicTile>(entity)
        .expect("the drifted tile")
        .clone()
}

#[test]
fn test_tile_conditions_ignore_frame_rate() {
    let clock = GameTimeOfDay {
        current_time: 30.0,
        day_length_seconds: 120.0,
        normalized_time: 0.25,
    };
    let tile = DynamicTile {
        moisture: 0.5,
        temperature: 20.0,
        ..default()
    };

    // 30 updates of 1/30 s and 120 updates of 1/120 s both cover 1 s.
    let (mut fast, fast_entity) = tile_drift_app(
        Duration::from_secs_f32(1.0 / 30.0),
        clock.clone(),
        tile.clone(),
    );
    run_drift(&mut fast, 30);
    let fast_tile = tile_of(&fast, fast_entity);

    let (mut slow, slow_entity) = tile_drift_app(
        Duration::from_secs_f32(1.0 / 120.0),
        clock.clone(),
        tile.clone(),
    );
    run_drift(&mut slow, 120);
    let slow_tile = tile_of(&slow, slow_entity);

    for (label, drifted) in [("30 Hz", fast_tile), ("120 Hz", slow_tile)] {
        assert!(
            (drifted.moisture - 0.44).abs() < 1e-3,
            "{label} run should end at moisture 0.44, got {}",
            drifted.moisture
        );
        assert!(
            (drifted.temperature - 20.6).abs() < 1e-3,
            "{label} run should end at temperature 20.6, got {}",
            drifted.temperature
        );
    }
}

#[test]
fn test_tile_conditions_keep_clamps() {
    let clock = GameTimeOfDay {
        current_time: 90.0,
        day_length_seconds: 120.0,
        normalized_time: 0.75,
    };
    let tile = DynamicTile {
        moisture: 0.999,
        temperature: 5.0,
        ..default()
    };

    let (mut app, entity) = tile_drift_app(Duration::from_secs_f32(1.0 / 30.0), clock, tile);
    run_drift(&mut app, 30);
    let drifted = tile_of(&app, entity);

    assert_eq!(drifted.moisture, 1.0, "moisture clamps at 1.0");
    assert_eq!(drifted.temperature, 5.0, "temperature clamps at 5.0");
}

#[test]
fn test_grid_position_creation() {
    let pos = GridPosition::new(12, 34, 2);
    assert_eq!(pos.x, 12);
    assert_eq!(pos.y, 34);
    assert_eq!(pos.elevation, 2);
}

#[test]
fn terrain_config_default_parses_embedded_json() {
    let shipped: TerrainConfig =
        serde_json::from_str(include_str!("../assets/data/terrain_config.json"))
            .expect("assets/data/terrain_config.json must parse into TerrainConfig");

    assert_eq!(TerrainConfig::default(), shipped);
}

#[test]
fn terrain_config_rejects_unknown_key() {
    let mut json: serde_json::Value =
        serde_json::from_str(include_str!("../assets/data/terrain_config.json"))
            .expect("assets/data/terrain_config.json must be valid JSON");
    json["obsolete_key"] = serde_json::Value::from(1.0);

    assert!(
        serde_json::from_value::<TerrainConfig>(json).is_err(),
        "a key that TerrainConfig does not declare must fail the parse"
    );
}

#[test]
fn test_terrain_config_defaults_and_evaluation() {
    let config = TerrainConfig::default();
    assert!(config.width > 0);
    assert!(config.height > 0);
    assert!(config.wave_expansion_speed > 0.0);

    let (elevation, tile_type, raw_val) = evaluate_terrain_sample(16.0, 16.0, &config);
    assert!(elevation >= 0);
    assert!((0.0..=1.0).contains(&raw_val));
    assert!(matches!(
        tile_type,
        TileType::Water | TileType::Sand | TileType::Meadow | TileType::Forest | TileType::Stone
    ));
}

#[test]
fn test_terrain_development_state_lifecycle() {
    let latent = TerrainDevelopmentState::Latent;
    assert!(!latent.is_detailed());
    assert!(!latent.is_forming());
    assert_eq!(latent.progress(), 0.0);

    let forming = TerrainDevelopmentState::Forming(0.5);
    assert!(!forming.is_detailed());
    assert!(forming.is_forming());
    assert_eq!(forming.progress(), 0.5);

    let detailed = TerrainDevelopmentState::Detailed;
    assert!(detailed.is_detailed());
    assert!(!detailed.is_forming());
    assert_eq!(detailed.progress(), 1.0);
}

#[test]
fn test_tile_hash_distribution_and_landscape_features() {
    let hash1 = tile_hash(5, 5);
    let hash2 = tile_hash(5, 6);
    assert!((0.0..=1.0).contains(&hash1));
    assert!((0.0..=1.0).contains(&hash2));
    assert_ne!(hash1, hash2);

    let feature_tree = select_landscape_feature(TerrainTheme::Verdant, TileType::Forest, 0.2);
    assert_eq!(feature_tree, Some(FeatureType::Tree));

    let feature_crystal = select_landscape_feature(TerrainTheme::Celestial, TileType::Stone, 0.4);
    assert_eq!(feature_crystal, Some(FeatureType::CrystalCluster));
}
