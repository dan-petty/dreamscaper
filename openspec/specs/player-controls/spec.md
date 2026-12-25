# player-controls Specification

## Purpose

How the player uses the window: moving and zooming the camera, following the Explorer, selecting units and sending them to a tile.

## Requirements

### Requirement: The player moves the camera
The window SHALL pan the camera with WASD and with a middle-mouse drag, and zoom it with the wheel and with `=` and `-`. No key SHALL turn the camera.

#### Scenario: Hold W
- **WHEN** a test holds `W` for 10 updates of 1/60 s
- **THEN** the camera has moved up

#### Scenario: Turn the wheel
- **WHEN** a test sends one `MouseWheel` message
- **THEN** the scale of the camera `Transform` changes, and the camera still follows the Explorer

#### Scenario: Press Q and E
- **WHEN** a test holds `Q`, and then `E`
- **THEN** the rotation of the camera does not change

### Requirement: A pan stops the follow
The camera SHALL follow the Explorer from the start until the player pans it. `C` SHALL put the camera on the Explorer and start the follow again.

#### Scenario: The Explorer moves after a pan
- **WHEN** a test presses and releases a pan key, and the Explorer then moves for 60 updates
- **THEN** the camera does not move

#### Scenario: A middle-mouse drag
- **WHEN** a test drags with each mouse button
- **THEN** only the drag with the middle button stops the follow

#### Scenario: Press C
- **WHEN** a test pans the camera and then presses `C`
- **THEN** the camera is on the Explorer and follows it

### Requirement: A left click selects one unit
A left click on a unit SHALL select that unit only, and a left click on no unit SHALL clear the selection.

#### Scenario: Click on a unit and on the ground
- **WHEN** a test clicks on the first of two units, and then on no unit
- **THEN** only the first unit is selected, and after the second click no unit is

### Requirement: A left drag selects the units in a box
A left drag of 4 logical pixels or more SHALL select the units of the player inside the box, and no other unit. A shorter drag SHALL count as a click.

#### Scenario: The box holds one of two units of the player
- **WHEN** a test drags a box over one unit of the player and one unit of another team, with a second unit of the player outside
- **THEN** only the unit of the player inside the box is selected

#### Scenario: A drag of 2 pixels
- **WHEN** a test ends a drag of 2 logical pixels
- **THEN** the selection does not change

### Requirement: A right click orders a move
A right click on a tile SHALL set the target of each selected unit of the player to the middle of that tile. A right click outside the map SHALL change no target.

#### Scenario: An order to a raised tile
- **WHEN** a test selects one of two units and right-clicks the middle of a tile that is one level high
- **THEN** the selected unit has the middle of that tile as its target, and the other unit has no target

#### Scenario: No unit is selected
- **WHEN** a test right-clicks a tile with no selected unit
- **THEN** no unit gets a target

#### Scenario: A raised tile covers another tile
- **WHEN** a test asks for the tile at a point where a raised tile covers the tile behind it
- **THEN** it gets the raised tile

### Requirement: A marker shows the selection
Each unit SHALL have a marker that is visible while the unit is selected and hidden while it is not.

#### Scenario: Select and clear
- **WHEN** a test selects the units, clears the selection and selects them again
- **THEN** the markers are visible, hidden and visible

### Requirement: The headless mode needs no input
The headless mode SHALL run without `PlayerInputPlugin`.

#### Scenario: A bounded headless run
- **WHEN** a test runs the binary with `--headless --ticks 120`
- **THEN** it exits with status 0
