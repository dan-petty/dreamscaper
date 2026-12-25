//! Isometric renderer plugin, projection math, and camera system.

use crate::engine::ai::dispatch_ai_compute;
use crate::engine::ecs::components::{
    ContinuousPosition, Explorer, GridPosition, IsometricCoordinates,
};
use crate::engine::resources::TerrainConfig;
use bevy::prelude::*;

/// Default tile dimensions in 2:1 isometric projection.
pub const DEFAULT_TILE_WIDTH: f32 = 64.0;
pub const DEFAULT_TILE_HEIGHT: f32 = 32.0;

/// Draw depth of a unit or a landscape feature above the ground at its position. It is almost the
/// depth of one elevation level (0.1) and one row (0.01). So a tile that is one level higher hides the
/// unit from the front, and almost never from behind.
pub const STANDING_DEPTH: f32 = 0.109;

/// Isometric camera configuration resource.
#[derive(Resource, Debug, Clone)]
pub struct IsometricCamera {
    pub size: Vec2,
    pub offset: Vec3,
    pub zoom: f32,
    pub tile_width: f32,
    pub tile_height: f32,
}

impl Default for IsometricCamera {
    fn default() -> Self {
        Self {
            size: Vec2::new(1280.0, 720.0),
            offset: Vec3::ZERO,
            zoom: 1.0,
            tile_width: DEFAULT_TILE_WIDTH,
            tile_height: DEFAULT_TILE_HEIGHT,
        }
    }
}

/// Convert discrete grid coordinate (x, y, elevation) to 2D isometric screen space.
#[inline]
pub fn grid_to_isometric(
    grid_x: f32,
    grid_y: f32,
    elevation: f32,
    tile_w: f32,
    tile_h: f32,
) -> Vec2 {
    let screen_x = (grid_x - grid_y) * (tile_w * 0.5);
    let screen_y = (grid_x + grid_y) * (tile_h * 0.5) + (elevation * tile_h * 0.5);
    Vec2::new(screen_x, screen_y)
}

/// Convert 2D isometric screen space back to continuous grid coordinates (x, y).
#[inline]
pub fn isometric_to_grid(screen_x: f32, screen_y: f32, tile_w: f32, tile_h: f32) -> Vec2 {
    let half_w = tile_w * 0.5;
    let half_h = tile_h * 0.5;
    let grid_x = (screen_x / half_w + screen_y / half_h) * 0.5;
    let grid_y = (screen_y / half_h - screen_x / half_w) * 0.5;
    Vec2::new(grid_x, grid_y)
}

/// Draw depth of the ground at a position in tiles. A row that is closer to the viewer has a lower
/// x + y and is on top, and a higher elevation is on top of the rows behind it.
#[inline]
pub fn ground_depth(position: Vec2, elevation: i32) -> f32 {
    -((position.x + position.y) * 0.01) + (elevation as f32 * 0.1)
}

/// Returns the tile that is drawn at a point of the world. Where a raised tile covers another one, it is
/// the tile in front.
pub fn tile_at(
    point: Vec2,
    tiles: impl IntoIterator<Item = GridPosition>,
    tile_w: f32,
    tile_h: f32,
) -> Option<GridPosition> {
    let depth =
        |tile: &GridPosition| ground_depth(Vec2::new(tile.x as f32, tile.y as f32), tile.elevation);
    tiles
        .into_iter()
        .filter(|tile| {
            let origin = grid_to_isometric(
                tile.x as f32,
                tile.y as f32,
                tile.elevation as f32,
                tile_w,
                tile_h,
            );
            let offset = point - origin;
            let inside = isometric_to_grid(offset.x, offset.y, tile_w, tile_h);
            (0.0..1.0).contains(&inside.x) && (0.0..1.0).contains(&inside.y)
        })
        .max_by(|a, b| depth(a).total_cmp(&depth(b)))
}

/// Whether the camera follows the Explorer. It does so at the start.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraFollow(pub bool);

impl Default for CameraFollow {
    fn default() -> Self {
        Self(true)
    }
}

/// Renderer plugin configuring isometric camera, coordinate conversion, and draw depth.
pub struct RendererPlugin;

impl Plugin for RendererPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<IsometricCamera>()
            .init_resource::<CameraFollow>()
            .add_systems(Startup, setup_camera)
            .add_systems(
                Update,
                (
                    update_isometric_transforms.after(dispatch_ai_compute),
                    camera_follow_explorer_system
                        .after(update_isometric_transforms)
                        .run_if(|follow: Res<CameraFollow>| follow.0),
                ),
            );
    }
}

/// Spawns 2D camera centered on map center or configured offset.
fn setup_camera(
    mut commands: Commands,
    camera_settings: Res<IsometricCamera>,
    config: Option<Res<TerrainConfig>>,
) {
    let (cx, cy) = config
        .map(|c| (c.width as f32 * 0.5, c.height as f32 * 0.5))
        .unwrap_or((16.0, 16.0));

    let center_iso = grid_to_isometric(
        cx,
        cy,
        0.0,
        camera_settings.tile_width,
        camera_settings.tile_height,
    );

    // The 2D projection of Bevy sees 1000 units to each side of the camera. The draw depth of most
    // tiles is below zero, so the camera is at depth zero.
    let initial_pos = center_iso.extend(0.0) + camera_settings.offset;

    commands.spawn((
        Camera2d,
        Transform::from_translation(initial_pos),
        Name::new("IsometricCamera"),
    ));
}

/// Smoothly pans camera to follow the Explorer character.
pub fn camera_follow_explorer_system(
    explorer_query: Query<&IsometricCoordinates, With<Explorer>>,
    mut camera_query: Query<&mut Transform, With<Camera2d>>,
) {
    if let Some(explorer_iso) = explorer_query.iter().next() {
        for mut camera_tf in camera_query.iter_mut() {
            let target = Vec3::new(
                explorer_iso.screen_x,
                explorer_iso.screen_y,
                camera_tf.translation.z,
            );
            camera_tf.translation = camera_tf.translation.lerp(target, 0.05);
        }
    }
}

type PositionChanged = Or<(Changed<GridPosition>, Changed<ContinuousPosition>)>;

/// Writes the position of each entity to its IsometricCoordinates and its Transform. An entity with
/// no ContinuousPosition is at the origin of its grid cell. An entity that has one stands on the ground.
pub fn update_isometric_transforms(
    camera_settings: Res<IsometricCamera>,
    mut query: Query<
        (
            &GridPosition,
            Option<&ContinuousPosition>,
            &mut IsometricCoordinates,
            &mut Transform,
        ),
        PositionChanged,
    >,
) {
    for (grid_pos, continuous_pos, mut iso_coords, mut transform) in query.iter_mut() {
        let position = continuous_pos
            .copied()
            .unwrap_or_else(|| ContinuousPosition::from(*grid_pos))
            .value;
        let iso_vec = grid_to_isometric(
            position.x,
            position.y,
            grid_pos.elevation as f32,
            camera_settings.tile_width,
            camera_settings.tile_height,
        );

        iso_coords.screen_x = iso_vec.x;
        iso_coords.screen_y = iso_vec.y;
        let standing = if continuous_pos.is_some() {
            STANDING_DEPTH
        } else {
            0.0
        };
        let depth = ground_depth(position, grid_pos.elevation) + standing;
        iso_coords.depth = depth;

        transform.translation.x = iso_vec.x;
        transform.translation.y = iso_vec.y;
        transform.translation.z = depth;
    }
}
