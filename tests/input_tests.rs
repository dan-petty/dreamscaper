//! Integration tests for the controls of the window: camera, selection and orders.

use bevy::app::PluginsState;
use bevy::audio::AudioPlugin;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::input::{ButtonState, InputPlugin};
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::settings::WgpuSettings;
use bevy::render::RenderPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent};
use bevy::winit::WinitPlugin;
use dreamscaper::engine::ecs::components::{
    ContinuousPosition, Explorer, GridPosition, IsometricCoordinates, Selectable,
    TargetDestination, Unit, Velocity,
};
use dreamscaper::engine::renderer::{grid_to_isometric, tile_at, CameraFollow, VisualsPlugin};
use dreamscaper::engine::EnginePlugin;
use dreamscaper::game::input::{is_drag, is_in_box, move_target, PlayerInputPlugin, PLAYER_TEAM};
use dreamscaper::game::GamePlugin;
use std::time::Duration;

const WINDOW_SIZE: Vec2 = Vec2::new(1280.0, 720.0);

/// The game with its controls, and the entities of its window and camera.
struct Game {
    app: App,
    window: Entity,
    camera: Entity,
}

impl Game {
    /// The game with no picking, for the keys and the wheel.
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
        ));
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        Self::start(app)
    }

    /// The game of the windowed client with no display and no GPU. The camera does not follow the
    /// Explorer. The pointer events come from Bevy.
    fn with_pointer() -> Self {
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .build()
                .disable::<WinitPlugin>()
                .disable::<LogPlugin>()
                .disable::<AudioPlugin>()
                .set(RenderPlugin {
                    render_creation: WgpuSettings {
                        backends: None,
                        ..default()
                    }
                    .into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WINDOW_SIZE.as_uvec2().into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            EnginePlugin,
            GamePlugin,
            VisualsPlugin,
            PlayerInputPlugin,
            MeshPickingPlugin,
        ));
        while app.plugins_state() == PluginsState::Adding {
            std::thread::yield_now();
        }
        app.finish();
        app.cleanup();
        let mut game = Self::start(app);
        game.app.world_mut().resource_mut::<CameraFollow>().0 = false;
        game
    }

    fn start(mut app: App) -> Self {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 60.0,
        )));
        app.update();
        let world = app.world_mut();
        let window = world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .expect("one window");
        let camera = world
            .query_filtered::<Entity, With<Camera2d>>()
            .single(world)
            .expect("one camera");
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
        self.update(3);
        unit
    }

    /// Returns the middle of the body of a unit in the world.
    fn body(&self, unit: Entity) -> Vec2 {
        let feet = self.app.world().get::<Transform>(unit).unwrap().translation;
        feet.truncate() + Vec2::Y * 14.0
    }

    /// Moves the camera, so that a point of the world is at a position in the window.
    fn show(&mut self, point: Vec2, position: Vec2) {
        let offset = (position - WINDOW_SIZE * 0.5) * Vec2::new(1.0, -1.0);
        let mut camera = self
            .app
            .world_mut()
            .get_mut::<Transform>(self.camera)
            .unwrap();
        camera.translation = (point - offset).extend(camera.translation.z);
        self.update(2);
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

    fn move_pointer(&mut self, position: Vec2) {
        let window = self.window;
        self.app
            .world_mut()
            .write_message(WindowEvent::CursorMoved(CursorMoved {
                window,
                position,
                delta: None,
            }));
        self.update(1);
    }

    fn mouse_button(&mut self, button: MouseButton, state: ButtonState) {
        let window = self.window;
        self.app
            .world_mut()
            .write_message(WindowEvent::MouseButtonInput(MouseButtonInput {
                button,
                state,
                window,
            }));
        self.update(1);
    }

    /// Presses and releases a button 100 ms later, while the pointer stands still.
    fn click(&mut self, button: MouseButton, position: Vec2) {
        self.move_pointer(position);
        self.mouse_button(button, ButtonState::Pressed);
        self.update(5);
        self.mouse_button(button, ButtonState::Released);
    }

    fn drag(&mut self, button: MouseButton, start: Vec2, end: Vec2) {
        self.move_pointer(start);
        self.mouse_button(button, ButtonState::Pressed);
        self.move_pointer(start.midpoint(end));
        self.move_pointer(end);
        self.mouse_button(button, ButtonState::Released);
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
fn test_the_equal_key_zooms_in_and_the_minus_key_zooms_out() {
    let mut game = Game::new();
    let start = game.camera().scale.x;
    for (key, zooms_in) in [(KeyCode::Equal, true), (KeyCode::Minus, false)] {
        let before = game.camera().scale.x;
        game.key(key, ButtonState::Pressed);
        game.update(2);
        game.key(key, ButtonState::Released);
        game.update(1);
        assert_eq!(game.camera().scale.x < before, zooms_in, "{key:?}");
    }
    assert!((game.camera().scale.x - start).abs() < 0.001);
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
fn test_only_a_middle_drag_pans_and_stops_the_follow() {
    let mut game = Game::with_pointer();
    let start = WINDOW_SIZE * 0.5;
    for (button, pans) in [
        (MouseButton::Left, false),
        (MouseButton::Right, false),
        (MouseButton::Middle, true),
    ] {
        let camera = game.camera().translation;
        game.drag(button, start, start + Vec2::new(100.0, 60.0));
        let moved = game.camera().translation - camera;
        let expected = if pans {
            Vec2::new(-100.0, 60.0)
        } else {
            Vec2::ZERO
        };
        assert!(
            moved.truncate().distance(expected) < 0.1,
            "{button:?} {moved}"
        );
    }

    game.app.world_mut().resource_mut::<CameraFollow>().0 = true;
    game.drag(MouseButton::Left, start, start + Vec2::splat(10.0));
    assert!(game.follows());
    game.drag(MouseButton::Middle, start, start + Vec2::splat(10.0));
    assert!(!game.follows());
}

#[test]
fn test_a_middle_drag_keeps_its_speed_after_a_drag_of_two_buttons() {
    let mut game = Game::with_pointer();
    let start = WINDOW_SIZE * 0.5;
    game.move_pointer(start);
    game.mouse_button(MouseButton::Middle, ButtonState::Pressed);
    game.move_pointer(start + Vec2::X * 10.0);
    game.mouse_button(MouseButton::Right, ButtonState::Pressed);
    game.move_pointer(start + Vec2::X * 11.0);
    game.mouse_button(MouseButton::Right, ButtonState::Released);
    game.mouse_button(MouseButton::Middle, ButtonState::Released);

    let camera = game.camera().translation.x;
    game.drag(MouseButton::Middle, start, start + Vec2::X * 100.0);
    let moved = camera - game.camera().translation.x;
    assert!((moved - 100.0).abs() < 0.1, "{moved}");
}

#[test]
fn test_a_middle_drag_keeps_the_ground_under_the_pointer_after_a_zoom() {
    let mut game = Game::with_pointer();
    game.key(KeyCode::Equal, ButtonState::Pressed);
    game.update(3);
    game.key(KeyCode::Equal, ButtonState::Released);
    game.update(1);
    let ground = Vec2::new(0.0, 400.0);
    let start = Vec2::new(500.0, 300.0);
    game.show(ground, start);
    let start = game.on_screen(ground);

    let end = start + Vec2::new(100.0, 60.0);
    game.drag(MouseButton::Middle, start, end);
    game.update(1);
    assert!(game.on_screen(ground).distance(end) < 0.1);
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
    let mut game = Game::with_pointer();
    let (first, second) = (game.unit(PLAYER_TEAM, 5, 5), game.unit(PLAYER_TEAM, 8, 8));
    game.select(second);
    game.show(game.body(first), WINDOW_SIZE * 0.5);

    game.click(MouseButton::Left, WINDOW_SIZE * 0.5);
    assert!(game.is_selected(first));
    assert!(!game.is_selected(second));

    game.click(MouseButton::Left, WINDOW_SIZE * 0.5 + Vec2::X * 60.0);
    assert!(!game.is_selected(first));
}

#[test]
fn test_a_click_selects_a_unit_that_moves_away_before_the_release() {
    let mut game = Game::with_pointer();
    let unit = game.unit(PLAYER_TEAM, 5, 5);
    {
        let world = game.app.world_mut();
        world.get_mut::<Unit>(unit).unwrap().speed = 6.0;
        world.get_mut::<TargetDestination>(unit).unwrap().target = Some(Vec2::new(25.0, 5.0));
    }
    game.update(5);
    game.show(game.body(unit), WINDOW_SIZE * 0.5);

    let position = game.on_screen(game.body(unit));
    game.click(MouseButton::Left, position);
    assert!(
        game.on_screen(game.body(unit)).distance(position) > 14.0,
        "the unit has left the pointer"
    );
    assert!(game.is_selected(unit));
}

#[test]
fn test_a_click_goes_through_the_text_status() {
    let mut game = Game::with_pointer();
    let unit = game.unit(PLAYER_TEAM, 5, 5);
    let position = Vec2::new(60.0, 30.0);
    game.show(game.body(unit), position);

    game.click(MouseButton::Left, position);
    assert!(game.is_selected(unit));
}

#[test]
fn test_a_drag_selects_the_units_of_the_player_in_the_box() {
    let mut game = Game::with_pointer();
    let inside = game.unit(PLAYER_TEAM, 5, 5);
    let outside = game.unit(PLAYER_TEAM, 12, 12);
    let other_team = game.unit(PLAYER_TEAM + 1, 5, 6);
    game.select(outside);
    game.show(game.body(inside), WINDOW_SIZE * 0.5);

    let corner = Vec2::new(50.0, 50.0);
    game.drag(
        MouseButton::Left,
        WINDOW_SIZE * 0.5 - corner,
        WINDOW_SIZE * 0.5 + corner,
    );

    assert!(game.is_selected(inside));
    assert!(!game.is_selected(outside));
    assert!(!game.is_selected(other_team));
}

#[test]
fn test_a_short_drag_is_a_click_and_a_drag_of_another_button_keeps_the_selection() {
    let mut game = Game::with_pointer();
    let unit = game.unit(PLAYER_TEAM, 5, 5);
    let center = WINDOW_SIZE * 0.5;
    game.show(game.body(unit), center);

    game.drag(MouseButton::Left, center, center + Vec2::X * 2.0);
    assert!(game.is_selected(unit));
    game.drag(MouseButton::Middle, center, center + Vec2::splat(50.0));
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
    let mut game = Game::with_pointer();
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
    let position = Vec2::new(400.0, 300.0);
    game.show(middle, position);

    // No unit is selected.
    game.click(MouseButton::Left, WINDOW_SIZE - 10.0);
    game.click(MouseButton::Right, position);
    assert_eq!(game.target(first), None);

    game.select(first);
    game.click(MouseButton::Right, position);
    assert_eq!(
        game.target(first),
        Some(Vec2::new(raised.x as f32 + 0.5, raised.y as f32 + 0.5))
    );
    assert_eq!(game.target(second), None);
    assert!(game.is_selected(first), "an order keeps the selection");

    // A click outside the map gives no order.
    let order = game.target(first);
    game.show(Vec2::new(0.0, -500.0), position);
    game.click(MouseButton::Right, position);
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
