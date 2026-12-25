//! Meshes and colours of the windowed client, and the day and night tint of the tiles.

use crate::engine::ecs::components::{
    DynamicTile, Explorer, FeatureType, LandscapeFeature, Selectable, TileType, Unit,
};
use crate::engine::renderer::IsometricCamera;
use crate::engine::resources::EnvironmentSettings;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Width of the gap between two tiles in pixels. The gap keeps each diamond visible next to tiles
/// of its own colour. The height of the gap is half of it, as in the projection.
const TILE_GAP: f32 = 2.0;

/// Draw depth of the selection marker below its unit. The marker stays above the tile of the unit.
const MARKER_DEPTH: f32 = 0.05;

/// Draws the tiles, the units and the landscape features.
///
/// Add it after `EnginePlugin`, and only to an app that has the assets `Mesh` and `ColorMaterial`.
/// `MinimalPlugins` has neither, so the headless mode runs without this plugin.
pub struct VisualsPlugin;

impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_visual_assets).add_systems(
            Update,
            (
                draw_tiles,
                draw_units,
                draw_features,
                tint_tiles,
                show_selection,
            ),
        );
    }
}

/// Ring at the feet of a unit, which shows that the unit is selected. It is a child of the unit.
#[derive(Component)]
pub struct SelectionMarker;

/// Meshes and materials that the drawn entities share.
#[derive(Resource)]
struct VisualAssets {
    tile_mesh: Handle<Mesh>,
    tile_materials: HashMap<TileType, Handle<ColorMaterial>>,
    unit_mesh: Handle<Mesh>,
    unit_material: Handle<ColorMaterial>,
    explorer_material: Handle<ColorMaterial>,
    marker_mesh: Handle<Mesh>,
    marker_material: Handle<ColorMaterial>,
    features: HashMap<FeatureType, (Handle<Mesh>, Handle<ColorMaterial>)>,
}

/// Colour of a tile type at noon.
pub fn tile_base_color(tile_type: TileType) -> Color {
    match tile_type {
        TileType::Meadow => Color::srgb(0.45, 0.68, 0.32),
        TileType::Water => Color::srgb(0.20, 0.47, 0.75),
        TileType::Sand => Color::srgb(0.88, 0.79, 0.53),
        TileType::Stone => Color::srgb(0.58, 0.58, 0.62),
        TileType::Forest => Color::srgb(0.17, 0.43, 0.23),
        TileType::Road => Color::srgb(0.52, 0.40, 0.28),
    }
}

/// Mesh of a feature type, with its lowest point at the origin, and its colour.
fn feature_visual(feature_type: FeatureType) -> (Mesh, Color) {
    match feature_type {
        FeatureType::Tree => (
            Triangle2d::new(
                Vec2::new(-9.0, 0.0),
                Vec2::new(9.0, 0.0),
                Vec2::new(0.0, 26.0),
            )
            .into(),
            Color::srgb(0.06, 0.28, 0.12),
        ),
        FeatureType::AncientStone => (
            standing(Rectangle::new(10.0, 18.0), 9.0),
            Color::srgb(0.36, 0.35, 0.40),
        ),
        FeatureType::CrystalCluster => (
            standing(Rhombus::new(12.0, 24.0), 12.0),
            Color::srgb(0.62, 0.88, 0.96),
        ),
        FeatureType::WildFlora => (
            standing(Circle::new(4.0), 4.0),
            Color::srgb(0.93, 0.50, 0.66),
        ),
        FeatureType::SpringWater => (
            standing(Ellipse::new(10.0, 5.0), 5.0),
            Color::srgb(0.62, 0.84, 0.95),
        ),
    }
}

/// Builds the mesh of a centered shape and lifts it by half its height, so that it stands on its
/// origin.
fn standing(shape: impl Into<Mesh>, half_height: f32) -> Mesh {
    let mesh: Mesh = shape.into();
    mesh.translated_by(Vec3::Y * half_height)
}

fn load_visual_assets(
    mut commands: Commands,
    camera: Res<IsometricCamera>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // The origin of a cell is the bottom corner of its diamond.
    let tile = Rhombus::new(
        camera.tile_width - TILE_GAP,
        camera.tile_height - TILE_GAP * 0.5,
    );
    commands.insert_resource(VisualAssets {
        tile_mesh: meshes.add(standing(tile, camera.tile_height * 0.5)),
        tile_materials: HashMap::default(),
        unit_mesh: meshes.add(standing(Capsule2d::new(7.0, 14.0), 14.0)),
        unit_material: materials.add(Color::srgb(0.90, 0.93, 0.97)),
        explorer_material: materials.add(Color::srgb(0.98, 0.66, 0.13)),
        marker_mesh: meshes.add(Annulus::new(11.0, 14.0)),
        marker_material: materials.add(Color::WHITE),
        features: HashMap::default(),
    });
}

fn draw_tiles(
    mut commands: Commands,
    mut assets: ResMut<VisualAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    tiles: Query<(Entity, &DynamicTile), Without<Mesh2d>>,
) {
    for (entity, tile) in &tiles {
        let mesh = assets.tile_mesh.clone();
        let material = assets
            .tile_materials
            .entry(tile.tile_type)
            .or_insert_with(|| materials.add(tile_base_color(tile.tile_type)))
            .clone();
        commands
            .entity(entity)
            .insert((Mesh2d(mesh), MeshMaterial2d(material)));
    }
}

type UndrawnUnit = (With<Unit>, Without<Mesh2d>);

fn draw_units(
    mut commands: Commands,
    assets: Res<VisualAssets>,
    units: Query<(Entity, Has<Explorer>), UndrawnUnit>,
) {
    for (entity, is_explorer) in &units {
        let material = if is_explorer {
            &assets.explorer_material
        } else {
            &assets.unit_material
        };
        commands
            .entity(entity)
            .insert((
                Mesh2d(assets.unit_mesh.clone()),
                MeshMaterial2d(material.clone()),
            ))
            .with_child((
                SelectionMarker,
                Mesh2d(assets.marker_mesh.clone()),
                MeshMaterial2d(assets.marker_material.clone()),
                // The projection halves the height of a circle on the ground.
                Transform::from_xyz(0.0, 0.0, -MARKER_DEPTH).with_scale(Vec3::new(1.0, 0.5, 1.0)),
                Visibility::Hidden,
            ));
    }
}

fn show_selection(
    units: Query<&Selectable>,
    mut markers: Query<(&ChildOf, &mut Visibility), With<SelectionMarker>>,
) {
    for (unit, mut visibility) in &mut markers {
        let is_selected = units
            .get(unit.parent())
            .is_ok_and(|selectable| selectable.selected);
        visibility.set_if_neq(if is_selected {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn draw_features(
    mut commands: Commands,
    mut assets: ResMut<VisualAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    features: Query<(Entity, &LandscapeFeature), Without<Mesh2d>>,
) {
    for (entity, feature) in &features {
        let (mesh, material) = assets
            .features
            .entry(feature.feature_type)
            .or_insert_with(|| {
                let (mesh, color) = feature_visual(feature.feature_type);
                (meshes.add(mesh), materials.add(color))
            })
            .clone();
        commands
            .entity(entity)
            .insert((Mesh2d(mesh), MeshMaterial2d(material)));
    }
}

/// Multiplies the colour of each tile type by the ambient light.
fn tint_tiles(
    environment: Res<EnvironmentSettings>,
    assets: Res<VisualAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let light = environment.ambient_light;
    for (tile_type, handle) in &assets.tile_materials {
        if let Some(mut material) = materials.get_mut(handle) {
            let base = tile_base_color(*tile_type).to_linear();
            let tinted = Color::linear_rgb(
                base.red * light.x,
                base.green * light.y,
                base.blue * light.z,
            );
            // A write makes Bevy prepare each tile of this type again.
            if material.color != tinted {
                material.color = tinted;
            }
        }
    }
}
