//! Integration tests for the controls of the window: camera, selection and orders.

use bevy::camera::{NormalizedRenderTarget, Projection, RenderTargetInfo};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::{ButtonState, InputPlugin};
use bevy::picking::backend::HitData;
use bevy::picking::pointer::{Location, PointerId};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PrimaryWindow, WindowRef};
use dreamscaper::engine::ecs::components::{
    ContinuousPosition, Explorer, GridPosition, IsometricCoordinates, Selectable,
    TargetDestination, Unit, Velocity,
};
use dreamscaper::engine::renderer::{grid_to_isometric, tile_at, CameraFollow};
use dreamscaper::engine::EnginePlugin;
use dreamscaper::game::input::{is_drag, is_in_box, move_target, PlayerInputPlugin, PLAYER_TEAM};
use dreamscaper::game::GamePlugin;
use std::time::Duration;

const WINDOW_SIZE: Vec2 = Vec2::new(1280.0, 720.0);

/// The game with its controls, a window entity, and a camera that knows the size of the window.
struct Game {
    app: App,
    window: Entity,
    camera: Entity,
}

impl Game {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            TransformPlugin,
            InputPlugin,
            EnginePlugin,
            GamePlugin,
            PlayerInputPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 60.0,
        )));
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        app.update();

        let world = app.world_mut();
        let (camera, mut view, mut projection) = world
            .query_filtered::<(Entity, &mut Camera, &mut Projection), With<Camera2d>>()
            .single_mut(world)
            .expect("one camera");
        projection.update(WINDOW_SIZE.x, WINDOW_SIZE.y);
        view.computed.clip_from_view = projection.get_clip_from_view();
        view.computed.target_info = Some(RenderTargetInfo {
            physical_size: WINDOW_SIZE.as_uvec2(),
            scale_factor: 1.0,
        });
        Self {
            app,
            window,
            camera,
        }
    }

    fn update(&mut self, updates: usize) {
        for _ in 0..updates {
            self.app.update();
        }
    }

    fn key(&mut self, key_code: KeyCode, state: ButtonState) {
        let window = self.window;
        self.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
    }

    fn camera(&self) -> Transform {
        *self.app.world().get::<Transform>(self.camera).unwrap()
    }

    fn explorer(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        let explorer = world
            .query_filtered::<&IsometricCoordinates, With<Explorer>>()
            .single(world)
            .expect("one Explorer");
        Vec2::new(explorer.screen_x, explorer.screen_y)
    }

    fn follows(&self) -> bool {
        self.app.world().resource::<CameraFollow>().0
    }

    /// Spawns a standing unit in the cell (x, y) of the map.
    fn unit(&mut self, team: u32, x: i32, y: i32) -> Entity {
        let cell = GridPosition::new(x, y, 0);
        let unit = self
            .app
            .world_mut()
            .spawn((
                Unit { team, ..default() },
                Selectable::default(),
                cell,
                ContinuousPosition::from(cell),
                IsometricCoordinates::default(),
                Velocity::default(),
                TargetDestination::default(),
                Transform::default(),
            ))
            .id();
        self.app.update();
        unit
    }

    fn is_selected(&self, unit: Entity) -> bool {
        self.app.world().get::<Selectable>(unit).unwrap().selected
    }

    fn select(&mut self, unit: Entity) {
        *self.app.world_mut().get_mut::<Selectable>(unit).unwrap() = Selectable { selected: true };
    }

    fn target(&self, unit: Entity) -> Option<Vec2> {
        self.app
            .world()
            .get::<TargetDestination>(unit)
            .unwrap()
            .target
    }

    /// Returns the position in the window of a point in the world.
    fn on_screen(&self, point: Vec2) -> Vec2 {
        let world = self.app.world();
        let camera = world.get::<Camera>(self.camera).unwrap();
        let transform = world.get::<GlobalTransform>(self.camera).unwrap();
        camera
            .world_to_viewport(transform, point.extend(0.0))
            .expect("the camera has a size")
    }

    fn pointer(&self, position: Vec2) -> Pointer {
        let window = WindowRef::Primary.normalize(Some(self.window)).unwrap();
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::Window(window),
                position,
            },
        )
    }

    /// Releases a button over an entity, as the picking of Bevy reports it.
    fn release(&mut self, entity: Entity, button: PointerButton, position: Vec2) {
        let event = PointerRelease {
            entity,
            pointer: self.pointer(position),
            button,
            hit: HitData::new(self.camera, 0.0, None, None),
        };
        self.app.world_mut().trigger(event);
        self.app.world_mut().flush();
    }

    /// Ends a drag that started over the window.
    fn end_drag(&mut self, button: PointerButton, start: Vec2, end: Vec2) {
        let event = PointerDragEnd {
            entity: self.window,
            pointer: self.pointer(end),
            button,
            distance: end - start,
        };
        self.app.world_mut().trigger(event);
        self.app.world_mut().flush();
    }
}

#[test]
fn test_a_pan_key_moves_the_camera_and_stops_the_follow() {
    let mut game = Game::new();
    assert!(game.follows());
    let start = game.camera().translation;

    game.key(KeyCode::KeyW, ButtonState::Pressed);
    game.update(10);
    assert!(game.camera().translation.y > start.y + 50.0);
    assert!(!game.follows());

    game.key(KeyCode::KeyW, ButtonState::Released);
    game.update(1);
    let (camera, explorer) = (game.camera(), game.explorer());
    game.update(60);
    assert_ne!(game.explorer(), explorer, "the Explorer moves");
    assert_eq!(game.camera(), camera);
}

#[test]
fn test_the_wheel_zooms_and_keeps_the_follow() {
    let mut game = Game::new();
    let window = game.window;
    let start = game.camera().scale.x;

    game.app.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: 1.0,
        window,
        phase: bevy::input::touch::TouchPhase::Moved,
    });
    game.update(1);

    assert!(game.camera().scale.x < start, "{}", game.camera().scale.x);
    assert!(game.follows());
}

#[test]
fn test_q_and_e_do_not_turn_the_camera() {
    let mut game = Game::new();
    for key in [KeyCode::KeyQ, KeyCode::KeyE] {
        game.key(key, ButtonState::Pressed);
        game.update(5);
        assert_eq!(game.camera().rotation, Quat::IDENTITY);
        game.key(key, ButtonState::Released);
        game.update(1);
    }
}

#[test]
fn test_only_a_middle_drag_stops_the_follow() {
    let mut game = Game::new();
    for (button, follows) in [
        (PointerButton::Primary, true),
        (PointerButton::Secondary, true),
        (PointerButton::Middle, false),
    ] {
        let event = PointerDrag {
            entity: game.window,
            pointer: game.pointer(WINDOW_SIZE * 0.5),
            button,
            distance: Vec2::splat(10.0),
            delta: Vec2::splat(10.0),
        };
        game.app.world_mut().trigger(event);
        assert_eq!(game.follows(), follows, "{button:?}");
    }
}

#[test]
fn test_c_puts_the_camera_on_the_explorer_and_follows_again() {
    let mut game = Game::new();
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.update(30);
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.update(1);
    assert!(!game.follows());

    game.key(KeyCode::KeyC, ButtonState::Pressed);
    game.update(1);
    assert!(game.follows());
    let distance = game
        .camera()
        .translation
        .truncate()
        .distance(game.explorer());
    assert!(distance < 0.01, "{distance}");
}

#[test]
fn test_a_click_selects_one_unit_and_a_click_on_no_unit_selects_none() {
    let mut game = Game::new();
    let (first, second) = (game.unit(PLAYER_TEAM, 5, 5), game.unit(PLAYER_TEAM, 8, 8));
    game.select(second);

    game.release(first, PointerButton::Primary, Vec2::ZERO);
    assert!(game.is_selected(first));
    assert!(!game.is_selected(second));

    let window = game.window;
    game.release(window, PointerButton::Primary, Vec2::ZERO);
    assert!(!game.is_selected(first));
}

#[test]
fn test_a_drag_selects_the_units_of_the_player_in_the_box() {
    let mut game = Game::new();
    let inside = game.unit(PLAYER_TEAM, 5, 5);
    let outside = game.unit(PLAYER_TEAM, 12, 12);
    let other_team = game.unit(PLAYER_TEAM + 1, 5, 6);
    game.select(outside);
    game.app.update();

    let center = game
        .app
        .world()
        .get::<Transform>(inside)
        .unwrap()
        .translation
        .truncate();
    let corner = Vec2::new(40.0, -40.0);
    let (start, end) = (
        game.on_screen(center + corner),
        game.on_screen(center - corner),
    );
    game.end_drag(PointerButton::Primary, start, end);

    assert!(game.is_selected(inside));
    assert!(!game.is_selected(outside));
    assert!(!game.is_selected(other_team));
}

#[test]
fn test_a_short_drag_and_a_drag_of_another_button_keep_the_selection() {
    let mut game = Game::new();
    let unit = game.unit(PLAYER_TEAM, 5, 5);
    game.select(unit);

    let start = Vec2::new(10.0, 10.0);
    game.end_drag(PointerButton::Primary, start, start + Vec2::new(2.0, 0.0));
    assert!(game.is_selected(unit));
    game.end_drag(PointerButton::Middle, start, start + Vec2::splat(50.0));
    assert!(game.is_selected(unit));
}

#[test]
fn test_a_drag_is_four_pixels_or_longer() {
    assert!(!is_drag(Vec2::ZERO));
    assert!(!is_drag(Vec2::new(2.0, 0.0)));
    assert!(!is_drag(Vec2::new(0.0, -3.9)));
    assert!(is_drag(Vec2::new(-4.0, 0.0)));
}

#[test]
fn test_the_box_holds_units_of_the_player_only() {
    let area = Rect::from_corners(Vec2::ZERO, Vec2::splat(10.0));
    let unit = |team| Unit { team, ..default() };
    assert!(is_in_box(&unit(PLAYER_TEAM), Vec2::splat(5.0), area));
    assert!(!is_in_box(&unit(PLAYER_TEAM), Vec2::splat(11.0), area));
    assert!(!is_in_box(&unit(PLAYER_TEAM + 1), Vec2::splat(5.0), area));
}

#[test]
fn test_only_a_selected_unit_of_the_player_gets_the_middle_of_the_tile() {
    let tile = GridPosition::new(3, 4, 1);
    let own = Unit {
        team: PLAYER_TEAM,
        ..default()
    };
    let other = Unit {
        team: PLAYER_TEAM + 1,
        ..default()
    };
    let (selected, not_selected) = (Selectable { selected: true }, Selectable::default());

    assert_eq!(
        move_target(&own, &selected, tile),
        Some(Vec2::new(3.5, 4.5))
    );
    assert_eq!(move_target(&own, &not_selected, tile), None);
    assert_eq!(move_target(&other, &selected, tile), None);
}

#[test]
fn test_a_right_click_sends_the_selected_units_to_the_tile() {
    let mut game = Game::new();
    // The whole map is finished, so the tiles keep their elevation.
    game.update(600);
    let (first, second) = (game.unit(PLAYER_TEAM, 5, 5), game.unit(PLAYER_TEAM, 8, 8));
    let raised = {
        let world = game.app.world_mut();
        *world
            .query_filtered::<&GridPosition, Without<Unit>>()
            .iter(world)
            .find(|tile| tile.elevation == 1 && tile.x < 4)
            .expect("the map has a raised tile")
    };
    let middle = grid_to_isometric(
        raised.x as f32 + 0.5,
        raised.y as f32 + 0.5,
        raised.elevation as f32,
        64.0,
        32.0,
    );
    let (position, window) = (game.on_screen(middle), game.window);

    // No unit is selected.
    game.release(window, PointerButton::Primary, Vec2::ZERO);
    game.release(window, PointerButton::Secondary, position);
    assert_eq!(game.target(first), None);

    game.select(first);
    game.release(window, PointerButton::Secondary, position);
    assert_eq!(
        game.target(first),
        Some(Vec2::new(raised.x as f32 + 0.5, raised.y as f32 + 0.5))
    );
    assert_eq!(game.target(second), None);
    assert!(game.is_selected(first), "an order keeps the selection");

    // A click outside the map gives no order.
    let order = game.target(first);
    let outside = game.on_screen(Vec2::new(0.0, -500.0));
    game.release(window, PointerButton::Secondary, outside);
    assert_eq!(game.target(first), order);
}

#[test]
fn test_the_tile_in_front_is_the_tile_at_a_point() {
    // The tile (0, 0) is two levels high, so it covers the tile (1, 1) on the ground.
    let (front, covered) = (GridPosition::new(0, 0, 2), GridPosition::new(1, 1, 0));
    let middle = grid_to_isometric(1.5, 1.5, 0.0, 64.0, 32.0);

    assert_eq!(tile_at(middle, [covered, front], 64.0, 32.0), Some(front));
    assert_eq!(tile_at(middle, [covered], 64.0, 32.0), Some(covered));
    assert_eq!(
        tile_at(middle - Vec2::Y * 40.0, [covered], 64.0, 32.0),
        None
    );
}
