//! Integration tests for Bevy App plugin registration, explorer spawning, terrain genesis, and unit movement.

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use dreamscaper::engine::ai::GpuSimConfig;
use dreamscaper::engine::ecs::components::{
    ContinuousPosition, Explorer, GridPosition, IsometricCoordinates, TargetDestination,
    TerrainDevelopmentState, Unit, Velocity,
};
use dreamscaper::engine::renderer::{isometric_to_grid, DEFAULT_TILE_HEIGHT, DEFAULT_TILE_WIDTH};
use dreamscaper::engine::resources::{GameTimeOfDay, TerrainConfig};
use dreamscaper::engine::EnginePlugin;
use dreamscaper::game::map::TerrainExpansionWave;
use dreamscaper::game::GamePlugin;
use std::collections::HashSet;
use std::time::Duration;

/// Builds the engine with a clock that moves by 1/60 s on each update, whatever the machine speed.
/// The first update has a zero delta.
fn engine_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), EnginePlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 60.0,
        )));
    app
}

/// Builds the whole game on the clock of `engine_app`.
fn game_app() -> App {
    let mut app = engine_app();
    app.add_plugins(GamePlugin);
    app
}

#[test]
fn test_app_minimal_plugin_build() {
    let app = engine_app();

    // Verify resources were initialized
    assert!(app.world().contains_resource::<GameTimeOfDay>());
    assert!(app.world().contains_resource::<TerrainConfig>());
}

#[test]
fn test_spawn_and_query_unit_entity() {
    let mut app = engine_app();

    let entity = app
        .world_mut()
        .spawn((
            Unit {
                name: "TestUnit".to_string(),
                speed: 5.0,
                team: 1,
                max_hp: 100.0,
                current_hp: 100.0,
            },
            GridPosition::new(5, 5, 0),
        ))
        .id();

    let unit = app
        .world()
        .get::<Unit>(entity)
        .expect("Unit component should exist");
    assert_eq!(unit.name, "TestUnit");
    assert_eq!(unit.team, 1);

    let pos = app
        .world()
        .get::<GridPosition>(entity)
        .expect("GridPosition should exist");
    assert_eq!(pos.x, 5);
    assert_eq!(pos.y, 5);
}

#[test]
fn test_explorer_spawned_at_map_center() {
    let mut app = game_app();

    app.update();

    let config = app
        .world()
        .get_resource::<TerrainConfig>()
        .expect("TerrainConfig must exist")
        .clone();
    let expected_center_x = (config.width / 2) as i32;
    let expected_center_y = (config.height / 2) as i32;

    let mut query = app
        .world_mut()
        .query_filtered::<(&GridPosition, &Explorer), With<Explorer>>();
    let mut explorer_found = false;

    for (pos, explorer) in query.iter(app.world()) {
        explorer_found = true;
        assert_eq!(pos.x, expected_center_x, "Explorer X should be centered");
        assert_eq!(pos.y, expected_center_y, "Explorer Y should be centered");
        assert!(explorer.active);
    }

    assert!(explorer_found, "Explorer character entity must be spawned");
}

#[test]
fn test_progressive_terrain_genesis_initial_and_expansion() {
    let mut app = game_app();

    // Initial startup execution
    app.update();

    let config = app
        .world()
        .get_resource::<TerrainConfig>()
        .expect("TerrainConfig must exist")
        .clone();
    let center_x = (config.width / 2) as i32;
    let center_y = (config.height / 2) as i32;

    // Center tile should immediately be Detailed; corners should start Latent
    let mut tile_query = app
        .world_mut()
        .query::<(&GridPosition, &TerrainDevelopmentState)>();
    let mut center_detailed = false;
    let mut has_latent = false;

    for (pos, state) in tile_query.iter(app.world()) {
        if pos.x == center_x && pos.y == center_y {
            if state.is_detailed() {
                center_detailed = true;
            }
        } else if *state == TerrainDevelopmentState::Latent {
            has_latent = true;
        }
    }

    assert!(
        center_detailed,
        "Center tile at ({}, {}) should start Detailed",
        center_x, center_y
    );
    assert!(
        has_latent,
        "Outer perimeter tiles should start in Latent state"
    );

    // Simulate multiple frame ticks to verify wave progression
    for _ in 0..10 {
        app.update();
    }

    // The wave starts at the cell of the Explorer, so the Explorer can carry it away from the center.
    let elapsed = app.world().resource::<TerrainExpansionWave>().elapsed_time;
    let explorer_speed = app
        .world_mut()
        .query_filtered::<&Unit, With<Explorer>>()
        .single(app.world())
        .expect("One Explorer must exist")
        .speed;
    let max_speed = app
        .world()
        .resource::<GpuSimConfig>()
        .max_speed
        .max(explorer_speed);
    let wave_limit = 1.0 + config.wave_expansion_speed * elapsed + max_speed * elapsed + 1.0;

    // The center starts Detailed, so only the other tiles show that the wave runs.
    let mut active_tiles = 0;
    let mut tiles_beyond_wave = 0;
    for (pos, state) in tile_query.iter(app.world()) {
        let (dx, dy) = (pos.x - center_x, pos.y - center_y);
        let distance = ((dx * dx + dy * dy) as f32).sqrt();
        if distance > wave_limit {
            tiles_beyond_wave += 1;
            assert_eq!(
                *state,
                TerrainDevelopmentState::Latent,
                "Tile ({}, {}) is beyond the wave",
                pos.x,
                pos.y
            );
        } else if distance > 0.0 && *state != TerrainDevelopmentState::Latent {
            active_tiles += 1;
        }
    }

    assert!(active_tiles >= 1, "The wave should reach other tiles");
    assert!(tiles_beyond_wave >= 1, "The map should outreach the wave");
}

/// Spawns a unit with `speed` at `start`, in the grid cell that contains it.
fn spawn_unit(app: &mut App, start: Vec2, speed: f32, target: Option<Vec2>) -> Entity {
    let cell = start.floor().as_ivec2();
    app.world_mut()
        .spawn((
            Unit { speed, ..default() },
            ContinuousPosition { value: start },
            GridPosition::new(cell.x, cell.y, 0),
            IsometricCoordinates::default(),
            Velocity::default(),
            TargetDestination { target },
            Transform::default(),
        ))
        .id()
}

fn position(app: &App, unit: Entity) -> Vec2 {
    app.world().get::<ContinuousPosition>(unit).unwrap().value
}

fn cell(app: &App, unit: Entity) -> (i32, i32) {
    let cell = app.world().get::<GridPosition>(unit).unwrap();
    (cell.x, cell.y)
}

fn velocity(app: &App, unit: Entity) -> Vec2 {
    app.world().get::<Velocity>(unit).unwrap().vec
}

fn target(app: &App, unit: Entity) -> Option<Vec2> {
    app.world().get::<TargetDestination>(unit).unwrap().target
}

fn named_unit(app: &mut App, name: &str) -> Entity {
    app.world_mut()
        .query::<(Entity, &Unit)>()
        .iter(app.world())
        .find(|(_, unit)| unit.name == name)
        .map(|(entity, _)| entity)
        .expect("The game must spawn the unit")
}

fn run_updates(app: &mut App, updates: usize) {
    for _ in 0..updates {
        app.update();
    }
}

#[test]
fn test_scout_reaches_its_target_cell() {
    let mut app = game_app();
    app.update();
    let scout = named_unit(&mut app, "Surveyor Scout");
    let config = app.world().resource::<TerrainConfig>();
    let center = ((config.width / 2) as i32, (config.height / 2) as i32);

    run_updates(&mut app, 120);

    assert_eq!(cell(&app, scout), (center.0 + 3, center.1 + 2));
    assert_eq!(target(&app, scout), None);
    assert_eq!(velocity(&app, scout), Vec2::ZERO);
}

#[test]
fn test_explorer_patrol_reaches_more_than_one_waypoint() {
    let mut app = game_app();
    app.update();
    let explorer = named_unit(&mut app, "Explorer");

    let mut waypoint = target(&app, explorer).expect("The patrol must set a waypoint");
    let mut reached: Vec<Vec2> = Vec::new();
    let mut cells = HashSet::from([cell(&app, explorer)]);
    for _ in 0..300 {
        app.update();
        cells.insert(cell(&app, explorer));
        match target(&app, explorer) {
            Some(next) => waypoint = next,
            // Waypoints closer than the arrival distance of 0.1 count as one.
            None if position(&app, explorer) == waypoint
                && reached.iter().all(|other| other.distance(waypoint) > 0.1) =>
            {
                reached.push(waypoint)
            }
            None => {}
        }
    }

    assert!(reached.len() >= 2, "Reached waypoints: {reached:?}");
    assert!(cells.len() >= 2, "Visited cells: {cells:?}");
}

#[test]
fn test_explorer_patrol_goes_round_the_standing_scout() {
    let mut app = game_app();
    app.update();
    let explorer = named_unit(&mut app, "Explorer");
    let scout = named_unit(&mut app, "Surveyor Scout");
    run_updates(&mut app, 60);
    assert_eq!(target(&app, scout), None, "The Scout must stand by now");

    let mut closest = f32::MAX;
    for _ in 0..600 {
        app.update();
        closest = closest.min(position(&app, explorer).distance(position(&app, scout)));
    }

    // The sweep of the patrol passes the Scout at less than 0.2 tiles.
    assert!(closest > 1.0, "The Explorer came within {closest} tiles");
    let center = app.world().resource::<TerrainConfig>().width as f32 * 0.5;
    assert!(
        position(&app, explorer).y > center + 4.0,
        "The patrol must continue behind the Scout, at {}",
        position(&app, explorer)
    );
}

#[test]
fn test_unit_speed_sets_the_travel_time() {
    let updates_to_arrive = |speed: f32| {
        let mut app = engine_app();
        let unit = spawn_unit(&mut app, Vec2::ZERO, speed, Some(Vec2::new(6.0, 3.0)));
        app.update();
        (1..=1000)
            .find(|_| {
                app.update();
                target(&app, unit).is_none()
            })
            .expect("The unit must arrive") as f32
    };

    let ratio = updates_to_arrive(3.0) / updates_to_arrive(6.0);
    assert!((1.5..=2.5).contains(&ratio), "Ratio: {ratio}");
}

#[test]
fn test_entity_without_unit_moves_at_the_configured_speed() {
    let mut app = engine_app();
    app.world_mut().resource_mut::<GpuSimConfig>().max_speed = 3.0;
    let agent = spawn_unit(&mut app, Vec2::ZERO, 6.0, Some(Vec2::new(5.0, 0.0)));
    app.world_mut().entity_mut(agent).remove::<Unit>();

    run_updates(&mut app, 1 + 10);

    assert!((position(&app, agent).x - 0.5).abs() < 1e-3);
}

#[test]
fn test_grid_cell_changes_only_across_a_cell_boundary() {
    let mut app = engine_app();
    let start = Vec2::new(4.0, 7.0);
    let unit = spawn_unit(&mut app, start, 6.0, Some(start + Vec2::new(5.0, 0.0)));

    run_updates(&mut app, 1 + 9);
    assert_eq!(cell(&app, unit), (4, 7));

    run_updates(&mut app, 2);
    assert_eq!(cell(&app, unit), (5, 7));
    let travelled = position(&app, unit) - start;
    assert!(travelled.distance(Vec2::new(1.1, 0.0)) < 1e-3);
}

#[test]
fn test_unit_stops_on_its_target_after_a_long_step() {
    let mut app = engine_app();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        250,
    )));
    let goal = Vec2::new(5.0, 0.0);
    let unit = spawn_unit(&mut app, Vec2::ZERO, 6.0, Some(goal));

    // Steps of 1.5 tiles: three steps, then the rest of the way.
    run_updates(&mut app, 1 + 4);

    assert_eq!(position(&app, unit), goal);
    assert_eq!(target(&app, unit), None);
}

#[test]
fn test_transform_follows_the_continuous_position() {
    let mut app = engine_app();
    let unit = spawn_unit(&mut app, Vec2::ZERO, 6.0, Some(Vec2::new(5.0, 0.0)));
    run_updates(&mut app, 1 + 1);
    let before = app.world().get::<Transform>(unit).unwrap().translation;

    app.update();

    let after = app.world().get::<Transform>(unit).unwrap().translation;
    let moved = isometric_to_grid(
        after.x - before.x,
        after.y - before.y,
        DEFAULT_TILE_WIDTH,
        DEFAULT_TILE_HEIGHT,
    );
    assert!(moved.distance(Vec2::new(0.1, 0.0)) < 1e-3, "Moved: {moved}");
}

#[test]
fn test_order_to_a_taken_point_ends_beside_it() {
    let mut app = engine_app();
    let taken = Vec2::new(5.0, 0.0);
    let standing = spawn_unit(&mut app, taken, 6.0, None);
    let unit = spawn_unit(&mut app, Vec2::ZERO, 6.0, Some(taken));

    run_updates(&mut app, 120);

    assert_eq!(target(&app, unit), None);
    assert_eq!(velocity(&app, unit), Vec2::ZERO);
    assert_eq!(position(&app, standing), taken);
    let gap = position(&app, unit).distance(taken);
    let radius = app.world().resource::<GpuSimConfig>().avoidance_radius;
    // The arrival distance is 0.1.
    assert!(gap >= radius && gap < radius + 0.101, "Gap: {gap}");
}

#[test]
fn test_two_units_do_not_arrive_on_one_point_in_one_update() {
    let mut app = engine_app();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        250,
    )));
    let left = spawn_unit(&mut app, Vec2::new(-1.4, 0.0), 6.0, Some(Vec2::ZERO));
    let right = spawn_unit(&mut app, Vec2::new(1.4, 0.0), 6.0, Some(Vec2::ZERO));

    run_updates(&mut app, 1 + 1);

    let gap = position(&app, left).distance(position(&app, right));
    assert!(gap > 1.0, "Gap: {gap}");
}

/// Steers two units of one grid cell, 0.5 tiles apart in y, for one step toward a target far along
/// x and halfway between them in y. Gives the velocity of the lower and of the upper unit.
fn steer_pair(avoidance_radius: f32, upper_moves: bool) -> [Vec2; 2] {
    let mut app = engine_app();
    app.world_mut()
        .resource_mut::<GpuSimConfig>()
        .avoidance_radius = avoidance_radius;
    let goal = Some(Vec2::new(10.0, 0.45));
    let lower = spawn_unit(&mut app, Vec2::new(0.2, 0.2), 6.0, goal);
    let upper_goal = goal.filter(|_| upper_moves);
    let upper = spawn_unit(&mut app, Vec2::new(0.2, 0.7), 6.0, upper_goal);
    assert_eq!(cell(&app, lower), cell(&app, upper));

    app.update();

    [velocity(&app, lower), velocity(&app, upper)]
}

#[test]
fn test_separation_two_units() {
    let [lower, upper] = steer_pair(1.0, true);
    assert!(lower.y < 0.0 && upper.y > 0.0, "{lower} {upper}");
    assert!(lower.x > 0.0 && upper.x > 0.0, "{lower} {upper}");
}

#[test]
fn test_separation_standing_neighbor() {
    let [lower, upper] = steer_pair(1.0, false);
    assert!(lower.y < 0.0, "{lower}");
    assert_eq!(upper, Vec2::ZERO);
}

#[test]
fn test_separation_speed_clamp() {
    // The push of 1.5 / 0.5 alone is three times the pull of the target.
    for velocity in steer_pair(1.0, true) {
        assert!((velocity.length() - 6.0).abs() < 1e-3, "{velocity}");
    }
}

#[test]
fn test_separation_radius() {
    // Without separation both units steer to the target, which lies between them.
    for radius in [0.0, 0.4] {
        let [lower, upper] = steer_pair(radius, true);
        assert!(lower.y > 0.0 && upper.y < 0.0, "{lower} {upper}");
    }
    let [lower, upper] = steer_pair(0.6, true);
    assert!(lower.y < 0.0 && upper.y > 0.0, "{lower} {upper}");
}

/// Sends an 8 x 8 block of units, 0.2 tiles apart, to a target 10 tiles away for 600 updates. Gives
/// the smallest distance between two units and the mean distance to the target.
fn send_64_units(avoidance_radius: f32) -> (f32, f32) {
    let mut app = engine_app();
    app.world_mut()
        .resource_mut::<GpuSimConfig>()
        .avoidance_radius = avoidance_radius;
    let goal = Vec2::new(10.0, 0.0);
    let units: Vec<Entity> = (0..64)
        .map(|i| {
            let start = (Vec2::new((i % 8) as f32, (i / 8) as f32) - 3.5) * 0.2;
            spawn_unit(&mut app, start, 6.0, Some(goal))
        })
        .collect();

    run_updates(&mut app, 600);

    let positions: Vec<Vec2> = units.iter().map(|unit| position(&app, *unit)).collect();
    let closest = positions
        .iter()
        .enumerate()
        .flat_map(|(i, a)| positions[..i].iter().map(move |b| a.distance(*b)))
        .fold(f32::MAX, f32::min);
    let mean = positions.iter().map(|p| p.distance(goal)).sum::<f32>() / 64.0;
    (closest, mean)
}

#[test]
fn test_separation_64() {
    for radius in [1.0, GpuSimConfig::default().avoidance_radius] {
        let (closest, mean) = send_64_units(radius);
        assert!(closest >= 0.1, "Closest: {closest} at radius {radius}");
        assert!(mean < 4.0, "Mean: {mean} at radius {radius}");
    }

    let (closest, _) = send_64_units(0.0);
    assert!(closest < 0.05, "Closest without separation: {closest}");
}

#[test]
fn test_text_status_uses_ascii_characters() {
    let mut app = game_app();
    // Startup spawns the text status, and Update refreshes its text.
    run_updates(&mut app, 2);

    let mut query = app.world_mut().query::<&Text>();
    let texts: Vec<String> = query.iter(app.world()).map(|text| text.0.clone()).collect();
    assert_eq!(texts.len(), 1, "Expected one text status, found: {texts:?}");
    let status = &texts[0];

    let non_ascii: Vec<char> = status
        .chars()
        .filter(|c| !(*c == '\n' || c.is_ascii()))
        .collect();
    assert!(
        non_ascii.is_empty(),
        "Text status has non-ASCII characters {non_ascii:?}: {status:?}"
    );
    assert!(
        status.starts_with("Dreamscaper RTS - Genesis Explorer"),
        "Unexpected title: {status:?}"
    );
}
