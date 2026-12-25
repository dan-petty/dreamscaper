//! Dreamscaper application entry point.

use bevy::app::{AppExit, ScheduleRunnerPlugin};
use bevy::prelude::*;
use clap::Parser;
use dreamscaper::engine::renderer::VisualsPlugin;
use dreamscaper::engine::EnginePlugin;
use dreamscaper::game::input::PlayerInputPlugin;
use dreamscaper::game::GamePlugin;
use std::time::Duration;

/// Headless simulation tick tracker and limit controller.
#[derive(Resource)]
struct HeadlessTickController {
    current_tick: u64,
    max_ticks: Option<u64>,
}

/// Checks if an active X11 or Wayland display server is available on Unix.
#[cfg(target_os = "linux")]
fn has_display_server() -> bool {
    std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

#[cfg(not(target_os = "linux"))]
fn has_display_server() -> bool {
    true
}

/// Cross-platform isometric RTS engine. Opens the windowed client by default.
#[derive(Debug, Parser)]
struct Cli {
    /// Run the simulation without a window
    #[arg(long)]
    headless: bool,
    /// Stop a headless run after N updates
    #[arg(long, value_name = "N")]
    ticks: Option<u64>,
}

/// Selects headless mode on request, and as the fallback when no display server is present.
fn resolve_headless(cli_headless: bool, has_display: bool) -> bool {
    cli_headless || !has_display
}

fn main() {
    let cli = Cli::parse();

    if resolve_headless(cli.headless, has_display_server()) {
        println!("============================================================");
        println!("  Dreamscaper RTS Engine — Headless Simulation Mode");
        println!("  Display server not detected or --headless specified.");
        println!("  Executing ECS, AI compute, and map updates via ScheduleRunner.");
        if let Some(ticks) = cli.ticks {
            println!("  Simulation bounded to {} ticks.", ticks);
        }
        println!("============================================================");

        App::new()
            .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(
                Duration::from_secs_f64(1.0 / 60.0),
            )))
            .add_plugins((
                bevy::log::LogPlugin::default(),
                bevy::asset::AssetPlugin::default(),
                bevy::transform::TransformPlugin,
            ))
            .insert_resource(HeadlessTickController {
                current_tick: 0,
                max_ticks: cli.ticks,
            })
            .add_systems(Update, headless_tick_system)
            .add_plugins((EnginePlugin, GamePlugin))
            .run();
    } else {
        println!("============================================================");
        println!("  Dreamscaper RTS Engine — Windowed Desktop Client");
        println!("  Display server detected. Initializing Bevy window & renderer.");
        println!("============================================================");

        App::new()
            .add_plugins(
                DefaultPlugins
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            title: "Dreamscaper — Isometric RTS Engine".into(),
                            resolution: (1280u32, 720u32).into(),
                            resizable: true,
                            ..default()
                        }),
                        ..default()
                    })
                    .set(ImagePlugin::default_nearest()),
            )
            .add_plugins((
                EnginePlugin,
                GamePlugin,
                VisualsPlugin,
                PlayerInputPlugin,
                MeshPickingPlugin,
            ))
            .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.11)))
            .run();
    }
}

/// System tracking headless simulation ticks, logging heartbeat, and terminating if bounded.
fn headless_tick_system(
    mut controller: ResMut<HeadlessTickController>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
) {
    controller.current_tick += 1;

    if controller.current_tick.is_multiple_of(60) {
        info!(
            "Tick: {} | In-Game Elapsed: {:.1}s | Delta: {:.4}s",
            controller.current_tick,
            time.elapsed_secs(),
            time.delta_secs()
        );
    }

    if let Some(max) = controller.max_ticks {
        if controller.current_tick >= max {
            println!(
                "Headless simulation reached target of {} ticks. Exiting cleanly.",
                max
            );
            exit.write(AppExit::Success);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;
    use clap::CommandFactory;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from([&["dreamscaper"], args].concat())
    }

    #[test]
    fn command_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn unknown_flag_is_a_usage_error() {
        let error = parse(&["--bogus"]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::UnknownArgument);
        assert_ne!(error.exit_code(), 0);
        assert!(error.to_string().contains("--bogus"), "{error}");
    }

    #[test]
    fn non_numeric_tick_count_is_a_usage_error() {
        let error = parse(&["--ticks", "abc"]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::ValueValidation);
        assert_ne!(error.exit_code(), 0);
        let message = error.to_string();
        assert!(
            message.contains("--ticks") && message.contains("abc"),
            "{message}"
        );
    }

    #[test]
    fn trailing_tick_flag_is_a_usage_error() {
        let error = parse(&["--headless", "--ticks"]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidValue);
        assert_ne!(error.exit_code(), 0);
        assert!(error.to_string().contains("--ticks"), "{error}");
    }

    #[test]
    fn headless_and_ticks_are_parsed() {
        let cli = parse(&["--headless", "--ticks", "120"]).unwrap();
        assert!(cli.headless);
        assert_eq!(cli.ticks, Some(120));
    }

    #[test]
    fn no_flag_means_no_headless_and_no_limit() {
        let cli = parse(&[]).unwrap();
        assert!(!cli.headless);
        assert_eq!(cli.ticks, None);
    }

    #[test]
    fn short_and_long_help_print_the_same_flag_list() {
        let [short, long] = ["-h", "--help"].map(|flag| parse(&[flag]).unwrap_err());
        assert_eq!(short.kind(), ErrorKind::DisplayHelp);
        assert_eq!(short.exit_code(), 0);
        assert_eq!(long.exit_code(), 0);
        let help = long.to_string();
        assert_eq!(short.to_string(), help);
        assert!(
            help.contains("--headless") && help.contains("--ticks"),
            "{help}"
        );
    }

    #[test]
    fn headless_mode_needs_the_flag_or_no_display() {
        assert!(resolve_headless(false, false));
        assert!(resolve_headless(true, true));
        assert!(!resolve_headless(false, true));
    }
}
