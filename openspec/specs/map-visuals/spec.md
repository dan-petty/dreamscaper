# map-visuals Specification

## Purpose

What the window draws for each tile, unit and landscape feature: its mesh and color, the day and night tint of the tiles, and which one of two entities is in front.

## Requirements

### Requirement: Each tile, unit and feature is drawn
`VisualsPlugin` SHALL give each tile, unit and landscape feature a `Mesh2d` and a `MeshMaterial2d<ColorMaterial>`, also when the entity appears after the start.

#### Scenario: The terrain wave has finished the map
- **WHEN** a test runs the game with the plugin until each tile is detailed
- **THEN** 1,024 tiles, 2 units and each landscape feature have a mesh and a material

#### Scenario: The tile mesh fits its cell
- **WHEN** a test reads the bounds of the tile mesh
- **THEN** they cover the cell at the origin of the grid with a gap of at most 1 pixel on each side

### Requirement: Each tile type has one color
Each `TileType` SHALL have its own color, and all tiles of one type SHALL share one material.

#### Scenario: Colors of the tile types
- **WHEN** a test reads the base color of each of the six tile types
- **THEN** no two colors are equal

#### Scenario: Shared materials
- **WHEN** a test reads the material of each tile of the finished map
- **THEN** there are as many materials as tile types on the map

### Requirement: The tiles follow the daylight
`VisualsPlugin` SHALL multiply the color of each tile type by `EnvironmentSettings.ambient_light`, and SHALL write a material only when its color changes.

#### Scenario: Noon, evening and midnight
- **WHEN** a test sets the day clock to noon, to the evening and to midnight
- **THEN** each color channel of each tile type is lower in the evening than at noon, and lower at midnight than in the evening

#### Scenario: The light is constant
- **WHEN** a test runs five updates near midnight
- **THEN** no material changes

### Requirement: A unit stands on the ground
A unit SHALL have the elevation of the tile in its cell, and a draw depth above the depth of that tile.

#### Scenario: The terrain rises under moving units
- **WHEN** a test runs the game for 600 updates of 0.1 s
- **THEN** after each update, each unit has the elevation of its tile and is above it

### Requirement: The closer entity is in front
Of a unit and a landscape feature on ground of one elevation, the one with the lower sum of x and y SHALL have the higher draw depth.

#### Scenario: A unit in front of a feature and a unit behind it
- **WHEN** a test puts one unit in front of a landscape feature and one behind it
- **THEN** the draw depth of the feature is between the depths of the two units

#### Scenario: Ground one level higher next to a unit
- **WHEN** a test puts a unit between two tiles that are one elevation level higher
- **THEN** the draw depth of the unit is above the tile behind it and below the tile in front of it

### Requirement: The camera sees the whole depth of the map
The camera SHALL have the draw depth of each tile and unit inside its near and far limits.

#### Scenario: Depth limits of the camera
- **WHEN** a test compares the depth of each tile and unit of the finished map with the projection of the camera
- **THEN** each depth is inside the limits

### Requirement: The headless mode needs no render resources
The headless mode SHALL run without `VisualsPlugin`.

#### Scenario: A bounded headless run
- **WHEN** a test runs the binary with `--headless --ticks 120` on a machine with no GPU
- **THEN** it exits with status 0
