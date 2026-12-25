//! Controls of the window: camera, unit selection and move orders.

use crate::engine::ecs::components::{
    DynamicTile, Explorer, GridPosition, IsometricCoordinates, Selectable, TargetDestination, Unit,
};
use crate::engine::renderer::{
    camera_follow_explorer_system, tile_at, update_isometric_transforms, CameraFollow,
    IsometricCamera,
};
use bevy::camera_controller::pan_camera::{MousePanSettings, PanCamera, PanCameraPlugin};
use bevy::picking::mesh_picking::{MeshPickingCamera, MeshPickingSettings};
use bevy::prelude::*;

/// Team of the units that the player commands.
pub const PLAYER_TEAM: u32 = 1;

/// Length of the shortest drag in logical pixels. A shorter one is a click.
const MIN_DRAG_LENGTH: f32 = 4.0;

/// Key that puts the camera on the Explorer.
const KEY_FOLLOW: KeyCode = KeyCode::KeyC;

/// Lets the player move the camera, select units and give move orders.
///
/// Add it after `EnginePlugin`, and only to an app that has the `InputPlugin` of Bevy. The headless
/// mode has none. The clicks need the picking plugins of Bevy and `MeshPickingPlugin`.
pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PanCameraPlugin)
            // Only entities with `Pickable` can be under the pointer, so a tile or a tree never
            // takes a click from the window.
            .insert_resource(MeshPickingSettings {
                require_markers: true,
                ..default()
            })
            .add_systems(PostStartup, add_camera_controls)
            .add_systems(
                Update,
                camera_keys
                    .after(update_isometric_transforms)
                    .before(camera_follow_explorer_system),
            )
            .add_observer(make_unit_pickable)
            .add_observer(pan_with_middle_drag)
            .add_observer(press)
            .add_observer(select_in_box);
    }
}

fn add_camera_controls(
    mut commands: Commands,
    settings: Res<IsometricCamera>,
    camera: Single<Entity, With<Camera2d>>,
) {
    commands.entity(*camera).insert((
        MeshPickingCamera,
        PanCamera {
            zoom_factor: settings.zoom,
            // A turn of the camera does not turn the isometric projection.
            key_rotate_ccw: None,
            key_rotate_cw: None,
            // Bevy 0.20 zooms out with `key_zoom_in` and in with `key_zoom_out`.
            key_zoom_in: Some(KeyCode::Minus),
            key_zoom_out: Some(KeyCode::Equal),
            // The mouse pan of Bevy 0.20 stays at double speed after a drag of two buttons.
            mouse_pan_settings: MousePanSettings {
                enabled: false,
                button: PointerButton::Middle,
            },
            ..default()
        },
    ));
}

fn make_unit_pickable(unit: On<Add<Unit>>, mut commands: Commands) {
    commands.entity(unit.entity).insert(Pickable::default());
}

/// Stops the follow while a pan key is down, and starts it again on the follow key.
fn camera_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut follow: ResMut<CameraFollow>,
    camera: Single<(&mut Transform, &PanCamera)>,
    explorers: Query<&IsometricCoordinates, With<Explorer>>,
) {
    let (mut transform, controls) = camera.into_inner();
    if keys.just_pressed(KEY_FOLLOW) {
        follow.0 = true;
        if let Some(explorer) = explorers.iter().next() {
            transform.translation.x = explorer.screen_x;
            transform.translation.y = explorer.screen_y;
        }
    }
    let pan_keys = [
        controls.key_up,
        controls.key_down,
        controls.key_left,
        controls.key_right,
    ];
    if keys.any_pressed(pan_keys.into_iter().flatten()) {
        follow.0 = false;
    }
}

/// Moves the camera with a middle drag, so that the ground stays under the pointer.
fn pan_with_middle_drag(
    drag: On<PointerDrag>,
    windows: Query<(), With<Window>>,
    mut camera: Single<&mut Transform, With<PanCamera>>,
    mut follow: ResMut<CameraFollow>,
) {
    if !windows.contains(drag.entity) || drag.button != PointerButton::Middle {
        return;
    }
    follow.0 = false;
    let step = drag.delta * camera.scale.truncate();
    camera.translation.x -= step.x;
    camera.translation.y += step.y;
}

/// True for a drag that is long enough to draw a box.
pub fn is_drag(distance: Vec2) -> bool {
    distance.length() >= MIN_DRAG_LENGTH
}

/// True for a unit of the player at a position inside the box.
pub fn is_in_box(unit: &Unit, position: Vec2, area: Rect) -> bool {
    unit.team == PLAYER_TEAM && area.contains(position)
}

/// Returns the middle of the tile as the target of a selected unit of the player.
pub fn move_target(unit: &Unit, selectable: &Selectable, tile: GridPosition) -> Option<Vec2> {
    (selectable.selected && unit.team == PLAYER_TEAM)
        .then(|| Vec2::new(tile.x as f32 + 0.5, tile.y as f32 + 0.5))
}

/// Selects the unit under the pointer on a left click, and orders the selected units to the tile under
/// it on a right click.
///
/// It reads the press of the button, because a unit can move away from the pointer before the release.
fn press(
    press: On<PointerPress>,
    windows: Query<(), With<Window>>,
    camera: Single<(&Camera, &GlobalTransform), With<PanCamera>>,
    settings: Res<IsometricCamera>,
    tiles: Query<&GridPosition, With<DynamicTile>>,
    mut units: Query<(Entity, &Unit, &mut Selectable, &mut TargetDestination)>,
) {
    // The event goes from the entity under the pointer up to the window. Read it once, at the window.
    if !windows.contains(press.entity) {
        return;
    }
    match press.button {
        PointerButton::Primary => {
            let clicked = press.original_event_target();
            for (entity, _, mut selectable, _) in &mut units {
                selectable.set_if_neq(Selectable {
                    selected: entity == clicked,
                });
            }
        }
        PointerButton::Secondary => {
            let (camera, transform) = *camera;
            let tile = camera
                .viewport_to_world_2d(transform, press.pointer.position)
                .ok()
                .and_then(|point| {
                    tile_at(
                        point,
                        tiles.iter().copied(),
                        settings.tile_width,
                        settings.tile_height,
                    )
                });
            let Some(tile) = tile else {
                return;
            };
            for (_, unit, selectable, mut destination) in &mut units {
                if let Some(target) = move_target(unit, &selectable, tile) {
                    destination.target = Some(target);
                }
            }
        }
        PointerButton::Middle => {}
    }
}

/// Selects the units of the player inside the box of a left drag. The box replaces the selection of the
/// press that started the drag.
fn select_in_box(
    drag: On<PointerDragEnd>,
    windows: Query<(), With<Window>>,
    camera: Single<(&Camera, &GlobalTransform), With<PanCamera>>,
    mut units: Query<(&Unit, &Transform, &mut Selectable)>,
) {
    if !windows.contains(drag.entity)
        || drag.button != PointerButton::Primary
        || !is_drag(drag.distance)
    {
        return;
    }
    let (camera, transform) = *camera;
    let end = drag.pointer.position;
    let (Ok(first), Ok(second)) = (
        camera.viewport_to_world_2d(transform, end - drag.distance),
        camera.viewport_to_world_2d(transform, end),
    ) else {
        return;
    };
    let area = Rect::from_corners(first, second);
    for (unit, position, mut selectable) in &mut units {
        selectable.set_if_neq(Selectable {
            selected: is_in_box(unit, position.translation.truncate(), area),
        });
    }
}
