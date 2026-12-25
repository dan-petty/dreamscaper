//! Integration tests for the drawn map: meshes and colours, the day and night tint, and the draw order.

use bevy::camera::primitives::MeshAabb;
use bevy::camera::Projection;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use dreamscaper::engine::ecs::components::{
    ContinuousPosition, DynamicTile, GridPosition, IsometricCoordinates, LandscapeFeature,
    Selectable, TerrainDevelopmentState, TileType, Unit,
};
use dreamscaper::engine::renderer::{tile_base_color, SelectionMarker, VisualsPlugin};
use dreamscaper::engine::resources::GameTimeOfDay;
use dreamscaper::engine::EnginePlugin;
use dreamscaper::game::GamePlugin;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// Updates that the terrain wave needs to finish each tile of the map on the clock of `drawn_app`.
const FULL_WAVE_UPDATES: usize = 120;

/// Builds the game with the visuals and the asset types that a window adds, on a clock that moves by
/// 0.1 s on each update.
fn drawn_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<ColorMaterial>()
        .add_plugins((EnginePlugin, GamePlugin, VisualsPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    app
}

/// Builds `drawn_app` and runs it until each tile is finished.
fn finished_app() -> App {
    let mut app = drawn_app();
    for _ in 0..FULL_WAVE_UPDATES {
        app.update();
    }
    let mut states = app.world_mut().query::<&TerrainDevelopmentState>();
    assert!(states.iter(app.world()).all(|state| state.is_detailed()));
    app
}

/// Counts the entities with component `T`, and those of them that have a mesh and a material.
fn count_drawn<T: Component>(app: &mut App) -> (usize, usize) {
    let world = app.world_mut();
    let all = world.query_filtered::<(), With<T>>().iter(world).count();
    let drawn = world
        .query_filtered::<(), (With<T>, With<Mesh2d>, With<MeshMaterial2d<ColorMaterial>>)>()
        .iter(world)
        .count();
    (all, drawn)
}

/// Returns the colour of the material of each tile type on the map.
fn tile_colors(app: &mut App) -> HashMap<TileType, LinearRgba> {
    let world = app.world_mut();
    let mut tiles = world.query::<(&DynamicTile, &MeshMaterial2d<ColorMaterial>)>();
    let materials = world.resource::<Assets<ColorMaterial>>();
    tiles
        .iter(world)
        .map(|(tile, material)| {
            let color = materials.get(&material.0).expect("material exists").color;
            (tile.tile_type, color.to_linear())
        })
        .collect()
}

/// Sets the day clock, runs one update and returns the tile colours.
fn tile_colors_at(app: &mut App, normalized_time: f32) -> HashMap<TileType, LinearRgba> {
    let mut clock = app.world_mut().resource_mut::<GameTimeOfDay>();
    clock.current_time = clock.day_length_seconds * normalized_time;
    // The tint can read the light of the update before.
    app.update();
    app.update();
    tile_colors(app)
}

/// Returns the grid position and the draw depth of each tile by its cell.
fn tiles_by_cell(app: &mut App) -> HashMap<(i32, i32), (i32, f32)> {
    let world = app.world_mut();
    world
        .query_filtered::<(&GridPosition, &Transform), With<DynamicTile>>()
        .iter(world)
        .map(|(cell, transform)| ((cell.x, cell.y), (cell.elevation, transform.translation.z)))
        .collect()
}

#[test]
fn test_each_tile_type_has_its_own_color() {
    let colors: HashSet<String> = [
        TileType::Meadow,
        TileType::Water,
        TileType::Sand,
        TileType::Stone,
        TileType::Forest,
        TileType::Road,
    ]
    .map(|tile_type| format!("{:?}", tile_base_color(tile_type)))
    .into_iter()
    .collect();
    assert_eq!(colors.len(), 6, "{colors:?}");
}

#[test]
fn test_tiles_units_and_features_are_drawn() {
    let mut app = finished_app();

    assert_eq!(count_drawn::<DynamicTile>(&mut app), (32 * 32, 32 * 32));
    assert_eq!(count_drawn::<Unit>(&mut app), (2, 2));
    let (features, drawn_features) = count_drawn::<LandscapeFeature>(&mut app);
    assert!(features > 0);
    assert_eq!(features, drawn_features);
}

#[test]
fn test_the_marker_shows_which_units_are_selected() {
    let mut app = drawn_app();
    app.update();
    app.update();
    for selected in [true, false, true] {
        let world = app.world_mut();
        for mut selectable in world.query::<&mut Selectable>().iter_mut(world) {
            selectable.selected = selected;
        }
        app.update();
        let world = app.world_mut();
        let visible: Vec<bool> = world
            .query_filtered::<(&ChildOf, &Visibility), With<SelectionMarker>>()
            .iter(world)
            .map(|(unit, visibility)| {
                assert!(world.get::<Unit>(unit.parent()).is_some());
                *visibility != Visibility::Hidden
            })
            .collect();
        assert_eq!(visible, [selected; 2]);
    }
}

#[test]
fn test_a_tile_mesh_covers_its_cell() {
    let mut app = drawn_app();
    app.update();
    let world = app.world_mut();
    let mesh = world
        .query_filtered::<&Mesh2d, With<DynamicTile>>()
        .iter(world)
        .next()
        .expect("a tile is drawn");
    let bounds = world
        .resource::<Assets<Mesh>>()
        .get(&mesh.0)
        .and_then(|mesh| mesh.get_aabb())
        .expect("the tile mesh has bounds");

    // The cell at the origin covers x from -32 to 32 and y from 0 to 32, with a gap of up to 1 pixel.
    let expected = (Vec2::new(-32.0, 0.0), Vec2::new(32.0, 32.0));
    let (min, max) = (bounds.min().truncate(), bounds.max().truncate());
    assert!(min.x >= expected.0.x && min.y >= expected.0.y, "{min}");
    assert!(max.x <= expected.1.x && max.y <= expected.1.y, "{max}");
    assert!((min - expected.0).max_element() <= 1.0, "{min}");
    assert!((expected.1 - max).max_element() <= 1.0, "{max}");
}

#[test]
fn test_the_tint_changes_no_material_while_the_light_is_constant() {
    let mut app = drawn_app();
    app.update();
    // The ambient light has a floor, which it keeps around midnight.
    tile_colors_at(&mut app, 0.75);
    app.world_mut()
        .resource_mut::<Messages<AssetEvent<ColorMaterial>>>()
        .clear();
    for _ in 0..5 {
        app.update();
    }
    let modified = app
        .world_mut()
        .resource_mut::<Messages<AssetEvent<ColorMaterial>>>()
        .drain()
        .filter(|event| matches!(event, AssetEvent::Modified { .. }))
        .count();
    assert_eq!(modified, 0);
}

#[test]
fn test_tiles_share_one_material_for_each_type() {
    let mut app = finished_app();
    let world = app.world_mut();
    let pairs: HashSet<(TileType, AssetId<ColorMaterial>)> = world
        .query::<(&DynamicTile, &MeshMaterial2d<ColorMaterial>)>()
        .iter(world)
        .map(|(tile, material)| (tile.tile_type, material.0.id()))
        .collect();
    let types: HashSet<TileType> = pairs.iter().map(|(tile_type, _)| *tile_type).collect();

    assert!(types.len() > 1, "the map has several tile types");
    assert_eq!(pairs.len(), types.len());
}

#[test]
fn test_tiles_darken_at_night_and_brighten_toward_noon() {
    let mut app = drawn_app();
    app.update();
    let noon = tile_colors_at(&mut app, 0.25);
    let evening = tile_colors_at(&mut app, 0.45);
    let midnight = tile_colors_at(&mut app, 0.75);

    assert!(!noon.is_empty());
    for (tile_type, bright) in &noon {
        for (dark, light) in [(&midnight, &evening), (&evening, &noon)] {
            let (dark, light) = (dark[tile_type], light[tile_type]);
            assert!(
                dark.red < light.red && dark.green < light.green && dark.blue < light.blue,
                "{tile_type:?}: {dark:?} is not darker than {light:?}"
            );
        }
        let base = tile_base_color(*tile_type).to_linear();
        assert!((bright.green - base.green).abs() < 0.02, "{tile_type:?}");
    }
}

#[test]
fn test_each_unit_stands_on_its_tile_while_the_terrain_rises() {
    let mut app = drawn_app();
    let mut elevations = HashSet::new();
    // The Explorer patrols over tiles of several elevations in this time.
    for update in 0..600 {
        app.update();
        let tiles = tiles_by_cell(&mut app);
        let world = app.world_mut();
        let mut units = world.query::<(&Unit, &GridPosition, &Transform)>();
        for (unit, cell, transform) in units.iter(world) {
            let (elevation, tile_z) = tiles[&(cell.x, cell.y)];
            assert_eq!(cell.elevation, elevation, "{} at {update}", unit.name);
            assert!(
                transform.translation.z > tile_z,
                "{} is under its tile at update {update}",
                unit.name
            );
            elevations.insert(elevation);
        }
    }
    assert!(elevations.len() > 1, "{elevations:?}");
}

#[test]
fn test_a_unit_is_drawn_in_front_of_a_feature_behind_it_only() {
    let mut app = finished_app();
    let tiles = tiles_by_cell(&mut app);
    let world = app.world_mut();
    let (cell, feature_z) = world
        .query_filtered::<(&ChildOf, &Transform), With<LandscapeFeature>>()
        .iter(world)
        .find_map(|(parent, transform)| {
            let cell = *world.get::<GridPosition>(parent.parent())?;
            let (elevation, _) = tiles.get(&(cell.x - 1, cell.y - 1))?;
            let (_, tile_z) = tiles[&(cell.x, cell.y)];
            (*elevation == cell.elevation).then_some((cell, tile_z + transform.translation.z))
        })
        .expect("a feature has a tile of its elevation in front of it");

    let mut unit_at = |offset: f32| {
        let position = ContinuousPosition {
            value: Vec2::new(cell.x as f32 + offset, cell.y as f32 + offset),
        };
        let corner = position.value.floor().as_ivec2();
        app.world_mut()
            .spawn((
                Unit::default(),
                position,
                GridPosition::new(corner.x, corner.y, 0),
                IsometricCoordinates::default(),
                Transform::default(),
            ))
            .id()
    };
    let (in_front, behind) = (unit_at(-0.1), unit_at(0.9));
    app.update();

    let z = |unit| app.world().get::<Transform>(unit).unwrap().translation.z;
    assert!(z(in_front) > feature_z, "{} {feature_z}", z(in_front));
    assert!(z(behind) < feature_z, "{} {feature_z}", z(behind));
}

#[test]
fn test_raised_ground_hides_a_unit_only_from_the_front() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), EnginePlugin));
    let mut spawn = |cell: GridPosition, position: Option<Vec2>| {
        let mut entity =
            app.world_mut()
                .spawn((cell, IsometricCoordinates::default(), Transform::default()));
        if let Some(value) = position {
            entity.insert(ContinuousPosition { value });
        }
        entity.id()
    };
    let raised_behind = spawn(GridPosition::new(6, 5, 1), None);
    let raised_in_front = spawn(GridPosition::new(4, 5, 1), None);
    let cell = GridPosition::new(5, 5, 0);
    let units = [5.0, 5.4, 5.9].map(|at| spawn(cell, Some(Vec2::splat(at))));
    app.update();

    let z = |entity| app.world().get::<Transform>(entity).unwrap().translation.z;
    for unit in units {
        assert!(
            z(raised_behind) < z(unit) && z(unit) < z(raised_in_front),
            "{} < {} < {}",
            z(raised_behind),
            z(unit),
            z(raised_in_front)
        );
    }
}

#[test]
fn test_the_camera_sees_the_depth_of_each_tile_and_unit() {
    let mut app = finished_app();
    let world = app.world_mut();
    let (camera, projection) = world
        .query_filtered::<(&Transform, &Projection), With<Camera2d>>()
        .single(world)
        .expect("one camera");
    let Projection::Orthographic(projection) = projection else {
        panic!("the 2D camera is orthographic");
    };
    // The camera looks along -z.
    let nearest = camera.translation.z - projection.near;
    let farthest = camera.translation.z - projection.far;

    let mut drawn = world.query_filtered::<&Transform, Or<(With<DynamicTile>, With<Unit>)>>();
    for transform in drawn.iter(world) {
        let z = transform.translation.z;
        assert!(
            farthest < z && z < nearest,
            "depth {z} is outside {farthest} to {nearest}"
        );
    }
}
