# text-status Specification

## Purpose

The text status in the window must be readable with Bevy's built-in ASCII-only font, including its title line and separator.

## Requirements

### Requirement: Text status uses ASCII characters
The text status SHALL contain only ASCII characters and line breaks.

#### Scenario: Integration test reads the text status
- **WHEN** an integration test in `tests/integration_tests.rs` runs the user interface and reads the text status text
- **THEN** each character of the text status is an ASCII character or a line break, and the title contains `Dreamscaper RTS - Genesis Explorer`
