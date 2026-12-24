# Design

## Decisions

- **The limit of the wave includes the way of the Explorer.** The wave starts at the cell of the Explorer, which moves (#3). The limit is `1 + wave_expansion_speed * elapsed`, plus the distance that the fastest unit covers in that time, plus 1 cell.
- **The test also checks that the map has tiles beyond the limit.** Without them, the check of the latent tiles would pass with no tile to check.

## Rejected alternatives

- **Check that every tile inside the radius is active.** It fails when the Explorer leaves the center.
- **Take 10/60 s as the elapsed time.** The first update has a zero delta.
- **Move the wave to `FixedUpdate`.** It changes the game for a test.
