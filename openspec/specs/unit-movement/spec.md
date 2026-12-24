# unit-movement Specification

## Purpose

How units move over the map: the steering to a target at the speed of each unit, the distance they keep from each other, their arrival, and the position that the renderer reads.

## Requirements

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

### Requirement: Units keep apart
For each other unit closer than `GpuSimConfig.avoidance_radius`, also one with no target, the steering system SHALL add `normalize(diff) / distance` of the continuous positions, weighted by 1.5, to the direction to the target. It SHALL clamp the velocity to the speed of the unit.

#### Scenario: Two moving units in one cell
- **WHEN** two units in one grid cell steer to one target and are closer than the avoidance radius
- **THEN** each velocity points away from the other unit, and its length is at most the speed of the unit

#### Scenario: A standing unit pushes a moving unit
- **WHEN** a moving unit is closer than the avoidance radius to a unit with no target
- **THEN** the velocity of the moving unit points away from the standing unit, and the standing unit does not move

#### Scenario: The radius turns separation off
- **WHEN** the avoidance radius is 0.0, or smaller than the gap between two units
- **THEN** both units steer straight to their target

#### Scenario: Sixty-four units with one target
- **WHEN** 64 units with speed 6.0, 0.2 tiles apart, move for 600 updates of 1/60 s to one target 10 tiles away
- **THEN** no two units are closer than 0.1 tiles and the mean distance to the target is less than 4 tiles, while with an avoidance radius of 0.0 two units are closer than 0.05 tiles

### Requirement: An order to a taken point ends beside it
When the avoidance radius of one standing unit covers the target of a unit, the steering system SHALL end the order without a move onto the target, where the unit is within 0.1 tiles or one step of the closest free distance to the target. Several standing units around the target can keep the unit farther away, and its order then stays open. An arrival SHALL count for the units that the steering system moves later in the same update.

#### Scenario: The target is the place of a standing unit
- **WHEN** a unit gets the position of a standing unit as its target
- **THEN** it stops within 0.1 tiles outside the avoidance radius of the standing unit and has no target

#### Scenario: Two units reach one target in one update
- **WHEN** two units are within one step of the same target, on opposite sides of it
- **THEN** only one of them moves onto the target, and they stay more than 1 tile apart

#### Scenario: The patrol passes the Scout
- **WHEN** a test runs the game for 11 seconds
- **THEN** the Explorer keeps more than 1 tile from the standing Scout and continues its patrol behind it
