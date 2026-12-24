//! AI plugin that steers units on the CPU, and the memory layout for steering on the GPU.

use crate::engine::ecs::components::{
    ContinuousPosition, GridPosition, TargetDestination, Unit, Velocity,
};
use bevy::prelude::*;
use bytemuck::{Pod, Zeroable};

/// Distance in tiles at which a unit has arrived.
const ARRIVAL_DISTANCE: f32 = 0.1;

/// Weight of the separation against the direction to the target, as in `ai_compute.wgsl`.
const SEPARATION_WEIGHT: f32 = 1.5;

/// Memory layout of agent data sent to GPU compute shaders.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct GpuAgent {
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub target: [f32; 2],
    pub state: u32,
    pub morale: f32,
    pub _pad: [f32; 2],
}

/// Steering parameters.
#[derive(Resource, Debug, Clone)]
pub struct GpuSimConfig {
    /// Speed in tiles per second of an entity that has no `Unit`.
    pub max_speed: f32,
    /// Distance in tiles that units keep from each other. 0 turns the separation off.
    pub avoidance_radius: f32,
    pub agent_count: u32,
    pub enabled: bool,
}

impl Default for GpuSimConfig {
    fn default() -> Self {
        Self {
            max_speed: 6.0,
            avoidance_radius: 1.5,
            agent_count: 0,
            enabled: true,
        }
    }
}

/// Plugin registering the steering parameters and the steering system.
pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GpuSimConfig>()
            .add_systems(Update, dispatch_ai_compute);
    }
}

/// Moves each unit toward its target and away from the units inside the avoidance radius.
pub fn dispatch_ai_compute(
    time: Res<Time>,
    config: Res<GpuSimConfig>,
    mut units: Query<(
        &mut ContinuousPosition,
        &mut GridPosition,
        &mut Velocity,
        &mut TargetDestination,
        Option<&Unit>,
    )>,
) {
    let delta = time.delta_secs();
    let radius = config.avoidance_radius;

    // The position of each unit at the start of the update, and whether the unit stands still.
    let mut neighbors: Vec<(Vec2, bool)> = units
        .iter()
        .map(|(position, _, _, destination, _)| (position.value, destination.target.is_none()))
        .collect();

    for (index, (mut position, mut grid_position, mut velocity, mut destination, unit)) in
        units.iter_mut().enumerate()
    {
        let Some(target) = destination.target else {
            continue;
        };
        let speed = unit.map_or(config.max_speed, |unit| unit.speed);
        let start = position.value;
        let distance = start.distance(target);

        // Units keep out of the avoidance radius of a standing unit. Where the radius of one such unit
        // covers the target, the closest free point is this far from the target. Several such units
        // can keep a unit farther away, and its order then stays open.
        let blocked = neighbors
            .iter()
            .filter(|(_, stands)| *stands)
            .map(|(other, _)| radius - other.distance(target))
            .fold(0.0, f32::max);

        if distance <= blocked + ARRIVAL_DISTANCE.max(speed * delta) {
            if blocked <= 0.0 {
                position.value = target;
            }
            velocity.vec = Vec2::ZERO;
            destination.target = None;
            // The next unit of this update must not arrive on the same point.
            neighbors[index] = (position.value, true);
        } else {
            let separation: Vec2 = neighbors
                .iter()
                .map(|(other, _)| (start - other, start.distance(*other)))
                .filter(|(_, gap)| *gap > 0.0001 && *gap < radius)
                .map(|(away, gap)| away / (gap * gap))
                .sum();
            let direction = (target - start).normalize();
            let steering = direction + separation * SEPARATION_WEIGHT;
            velocity.vec = (steering * speed).clamp_length_max(speed);
            position.value += velocity.vec * delta;
        }

        let cell = position.value.floor().as_ivec2();
        let elevation = grid_position.elevation;
        grid_position.set_if_neq(GridPosition::new(cell.x, cell.y, elevation));
    }
}
