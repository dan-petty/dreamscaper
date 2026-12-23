# cli-arguments Specification

## Purpose

The command-line interface of the `dreamscaper` binary: the flags it accepts, the help and usage errors it prints, the mode it selects, the bound it puts on a headless run, and the platforms and documents that describe it.

## Requirements

### Requirement: Reject an unknown flag
The binary SHALL exit with a non-zero status and print a usage error when it receives a flag it does not declare.

#### Scenario: Unknown flag
- **WHEN** a unit test parses the arguments `["dreamscaper", "--bogus"]`
- **THEN** the parse returns an error, and the rendered error names `--bogus` as an unexpected argument

### Requirement: Reject a tick count that is not a number
The binary SHALL exit with a non-zero status and print a usage error that names `--ticks` when the value of `--ticks` does not parse as an unsigned 64-bit integer.

#### Scenario: Non-numeric tick count
- **WHEN** a unit test parses the arguments `["dreamscaper", "--ticks", "abc"]`
- **THEN** the parse returns an error, and the rendered error names `--ticks` and the value `abc`

### Requirement: Reject a tick flag with no value
The binary SHALL exit with a non-zero status and print a usage error that names `--ticks` when `--ticks` is the last argument and holds no value.

#### Scenario: Trailing tick flag
- **WHEN** a unit test parses the arguments `["dreamscaper", "--headless", "--ticks"]`
- **THEN** the parse returns an error, and the rendered error names `--ticks`

### Requirement: Parse the headless flag and the tick limit
The binary SHALL take headless mode from `--headless` and the tick limit from `--ticks <N>`, and a run without `--ticks` SHALL have no tick limit.

#### Scenario: Headless flag with a tick limit
- **WHEN** a unit test parses the arguments `["dreamscaper", "--headless", "--ticks", "120"]`
- **THEN** the parsed value has headless mode set and a tick limit of 120

#### Scenario: No flag
- **WHEN** a unit test parses the arguments `["dreamscaper"]`
- **THEN** the parsed value has headless mode unset and no tick limit

### Requirement: Print the same help for -h and --help
The binary SHALL print its help text and exit 0 for `-h` and for `--help`, and that text SHALL list `--headless` and `--ticks`.

#### Scenario: Rendered help lists the flags
- **WHEN** a unit test renders the help text of the command
- **THEN** the text contains `--headless` and `--ticks`

#### Scenario: -h and --help print the same text
- **WHEN** a unit test parses the arguments `["dreamscaper", "-h"]` and `["dreamscaper", "--help"]`
- **THEN** both parses return the help message with exit status 0 and the same text

#### Scenario: The command definition is well formed
- **WHEN** a unit test asserts the definition of the command
- **THEN** the assertion does not panic

### Requirement: Select headless mode without a display server
The binary SHALL select headless mode when `--headless` is given, and when it runs on Linux with neither `DISPLAY` nor `WAYLAND_DISPLAY` set. It SHALL select the windowed client in every other case.

#### Scenario: No display server and no flag
- **WHEN** a unit test resolves the mode with no `--headless` flag and no display server
- **THEN** it selects headless mode

#### Scenario: Display server and no flag
- **WHEN** a unit test resolves the mode with no `--headless` flag and a display server
- **THEN** it selects the windowed client

#### Scenario: Headless flag with a display server
- **WHEN** a unit test resolves the mode with the `--headless` flag and a display server
- **THEN** it selects headless mode

### Requirement: Exit zero after the tick limit
The binary SHALL exit with status 0 after a headless run reaches the tick limit of `--ticks <N>`, and SHALL print the line that names the limit.

#### Scenario: Run for 120 ticks
- **WHEN** an integration test runs `env!("CARGO_BIN_EXE_dreamscaper")` with `--headless --ticks 120` and polls the child for at most 60 s
- **THEN** the child exits with status 0 and its standard output holds `Headless simulation reached target of 120 ticks`

### Requirement: Compile for the wasm target
The crate SHALL compile for the target `wasm32-unknown-unknown` with the feature `wasm`.

#### Scenario: wasm build
- **WHEN** `cargo build --target wasm32-unknown-unknown --features wasm` runs in a checkout of the repository
- **THEN** the command exits 0

### Requirement: Document headless mode in the README
`README.md` SHALL hold a headless mode section that names `--headless`, `--ticks <N>`, `scripts/run.sh headless` and `scripts/run.sh ticks <N>`.

#### Scenario: The headless section is present
- **WHEN** `grep -n -i headless README.md` runs in a checkout of the repository
- **THEN** the output holds the section heading and the names `--headless`, `--ticks`, `scripts/run.sh headless` and `scripts/run.sh ticks`
