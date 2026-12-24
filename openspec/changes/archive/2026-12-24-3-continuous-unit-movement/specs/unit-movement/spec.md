# Spec Delta

## Purpose

How units move over the map: the steering to a target at the speed of each unit, the distance they keep from each other, their arrival, and the position that the renderer reads.

## ADDED Requirements

### Requirement: Units have a position inside their cell
The steering system SHALL keep the position of a moving entity as a continuous `Vec2` in tiles, and SHALL write `GridPosition` only when the floor of that position changes.

#### Scenario: The Scout reaches its target cell
- **WHEN** a test runs the game for 120 updates of 1/60 s
- **THEN** the Surveyor Scout stands in the cell at the map center plus (3, 2)

#### Scenario: The grid cell changes only across a cell boundary
- **WHEN** a unit with speed 6.0 moves along +x from the origin of a cell at 1/60 s
- **THEN** it is in its start cell after 9 updates, and in the next cell, 1.1 tiles from the start, after 11 updates

### Requirement: Each unit moves at its own speed
The steering system SHALL move a unit at `Unit.speed`, and an entity with no `Unit` at `GpuSimConfig.max_speed`.

#### Scenario: Half the speed takes twice the time
- **WHEN** a unit with speed 3.0 and a unit with speed 6.0 cover the same distance
- **THEN** the slower unit needs between 1.5 and 2.5 times as many updates

#### Scenario: An entity with no unit attributes
- **WHEN** an entity with no `Unit` moves for 10 updates of 1/60 s and `GpuSimConfig.max_speed` is 3.0
- **THEN** it has moved 0.5 tiles

### Requirement: Arrival ends the order
When a unit is within 0.1 tiles or one step of its target, the steering system SHALL put it on the target, set its velocity to zero and clear `TargetDestination.target`.

#### Scenario: The Explorer continues its patrol
- **WHEN** a test runs the game for 300 updates of 1/60 s
- **THEN** the Explorer has reached at least two waypoints that are more than 0.1 tiles apart

#### Scenario: A long step does not pass the target
- **WHEN** a unit with speed 6.0 moves to a target 5 tiles away at 4 updates per second
- **THEN** it stands on the target after 4 updates

### Requirement: The screen position follows the continuous position
`update_isometric_transforms` SHALL read the continuous position of an entity that has one, after the steering of the same update.

#### Scenario: The transform moves by a part of a tile
- **WHEN** a unit with speed 6.0 moves for one update of 1/60 s
- **THEN** its `Transform` has moved by 0.1 tiles on the screen
