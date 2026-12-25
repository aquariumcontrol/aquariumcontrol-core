The main control application of Aquarium control implements the following features:

* [Data acquisition of water temperature, pH and conductivity](Data acquisition of water temperature, pH and conductivity)
* [Data acquisition of ambient temperature and humidity](Data acquisition of ambient temperature and humidity)
* [Refill control for fresh water](Fresh water refill control)
* Feed control
* Water temperature control using air ventilation and heater
* Balling mineral dosing

The control of the relays for operating the devices can use two different modes:
* [Using an Arduino-based relay actuation](Arduino-based relay actuation)
* Using the GPIO of the Raspberry Pi (requires additional hardware)

Additionally, the main control application implements the following supporting features:
* [Version comparison between database and application](Version comparison between database and application)
* Configuration using a Rust .toml configuration file
* Logging
* Command interface to receive instructions from outside the application via a POSIX message queue
* Storage of recorded data in SQL database
* File-based communication to RAM-disk
* Usage of simulator to run with simulated sensor data for development purposes
* Schedule checks to limit the hour of day of operating certain actuators
* [Communication with HW Watchdog](Communication%20with%20HW%20Watchdog)
* [Temperature gradient calculation](Temperature gradient calculation)

The application is written in Rust and is [automatically started using systemd](automatic start by using systemd).

The documentation of the software is available [here](http://vps2483992.servdiscount-customer.com/aquarium_control_doc/aquarium_control/).

Development for the main control application requires the [setup of the development environment](setup of the development environment).

There is a [release procedure](Release procedure) automated by `scripts/prepare_release.sh` (Linux) which is highly recommended to be followed also by anyone developing the SW further.

# Architecture
## Startup of the application
The startup uses a two-layer approach:
1. `main()` - Simple error handler wrapper that calls `run()` and exits with code 1 on errors
2. `run()` - The actual initialization orchestrator that performs the major steps

### Phase 1: Command Line & Configuration
* Parses command line arguments ("help", "version", config file)
* Sets the default config file: `/etc/aquarium_control/aquarium_control.toml`
* Loads configuration and creates `ExecutionConfig` (boolean flags determining which modules to run)

### Phase 2: System Setup
* Initializes the logging system
* Logs version information and executable hash
* Verifies root privileges (required for hardware access)
* Publishes process ID to file for client communication

### Phase 3: Database & Hardware
* Connects to database (MariaDB) via `SqlInterface`
* Creates component-specific SQL interfaces (`Schedule`, `Balling`, `Refill`, `MidnightCalculator`, `HeatingStats`, `HeatingSetVals`, `VentilationSetVals`, `Feed`, `Data`)
* Validates database schema and version compatibility
* Initializes hardware components if configured:
  * RGB LEDs
  * GPIO handlers
  * Tank level switch
  * I2C interface
  * Atlas Scientific sensors
  * DHT temperature/humidity sensors
  * Relay actuator (Controllino)

### Phase 4: Communication Channels
* Creates the `Channels` struct containing ~30+ inter-thread communication channels
* Uses custom `AquaSender`/`AquaReceiver` wrappers for MPSC channels
* Establishes bidirectional and unidirectional message paths between all modules

### Phase 5: Component Initialization
Instantiates all high-level control components:
* data logger
* sensor manager
* relay manager
* food injection
* mineral dosing (balling)
* water injection/refill
* heating control
* ventilation control
* monitors
* watchdog
* schedule checker
* temperature gradient calculation
* IPC messaging system

### Phase 6: Task & Thread Spawning
* Uses a multi-threaded **Tokio runtime** (`spawn_tokio_task!`) for async subsystem tasks, plus dedicated OS threads (`std::thread::Builder::new().spawn`) for `TcpCommunication` (simulator mode) and `Dht`
* Spawns tasks and threads conditionally based on `ExecutionConfig` flags
* Critical: A 3-second startup delay allows sensors to acquire first data before control loops activate

### Architecture of task/thread configuration
* The `Channels` module (`src/launch/channels.rs`) acts as a central wiring diagram, with the Signal Handler serving as the main event coordinator.
* The `ExecutionConfig` decouples configuration from execution - tasks/threads only receive flags about which modules are active, not the full config - this also avoids ownership issues.

## Tasks and Threads
The application spawns the following Tokio async tasks and OS threads (PID publishing runs synchronously during Phase 2 startup):

| Name                 | Runtime       | Purpose                                                                                             |
|----------------------|---------------|-----------------------------------------------------------------------------------------------------|
| TcpCommunication     | OS thread     | TCP communication with simulator / test server (only when `use_simulator = true`)                   |
| Dht                  | OS thread     | Recording ambient temperature and humidity from DHT sensor                                          |
| signal_handler       | Tokio task    | Receiving signals from the operating system and coordinating graceful shutdown                      |
| schedule_check       | Tokio task    | Polling the database to capture changes of the actuator schedules and informing other tasks         |
| sensor_manager       | Tokio task    | Data acquisition and sensor aggregation                                                             |
| relay_manager        | Tokio task    | Actuation of relays (Controllino, GPIO, or simulator)                                               |
| data_logger          | Tokio task    | Recording measurement data to SQL database and RAM-disk files                                       |
| tank_level_switch    | Tokio task    | Postprocessing of tank level switch position signal                                                 |
| refill               | Tokio task    | Fresh water refill control                                                                          |
| heating              | Tokio task    | Heating control                                                                                     |
| ventilation          | Tokio task    | Ventilation control                                                                                 |
| balling              | Tokio task    | Balling mineral dosing control                                                                      |
| watchdog             | Tokio task    | Sending alive heartbeat signal to Raspberry Pi hardware watchdog                                    |
| monitors             | Tokio task    | Diagnostics and rolling-window state history (`RefillMonitorView`, `AtlasScientificMonitorView`)    |
| messaging            | Tokio task    | Receiving external commands via POSIX message queue (Linux)                                         |
| ds18b20              | Tokio task    | Recording temperature data from DS18B20 1-wire sensors                                              |
| feed                 | Tokio task    | Feed control                                                                                        |
| i2c_interface        | Tokio task    | Communication via I2C                                                                               |
| atlas_scientific     | Tokio task    | Recording water temperature, pH, and conductivity from Atlas Scientific sensors                     |
| temperature_gradient | Tokio task    | Temperature gradient calculation                                                                    |

# Measurement using Atlas Scientific circuits
The core Abstraction (`AtlasScientificDriver` Trait) is defined in `src/sensors/atlas_scientific_driver.rs`, this trait serves as the common interface for all sensor types. It enforces three key behaviors:
* `send_request_to_i2c_interface`: Encapsulates how to trigger a measurement (e.g., constructing specific I2C commands).
* `receive_response_from_i2c_interface`: Handles parsing the raw byte response from the I2C bus into a normalized floating-point value.
* `device_init`: Performs hardware-specific setup (crucial for OEM type sensor circuit).

Circuit-type-specific implementations
* OEM Driver (`AtlasScientificOem`):
  * Protocol: Uses a binary, register-based protocol.
  * Initialization: Requires an explicit "Wake Up" command (writing to `REG_WAKEUP`) and verifies the hardware by reading the `REG_DEVICE_TYPE`.
  * Read Cycle: Writes a register address (e.g., `REG_DATA_MSB_PH`), waits for a short processing time, and reads 4 bytes.
  * Parsing: Decodes the 4-byte response as a Big Endian unsigned integer and divides it by a specific scale factor (e.g., 1000.0) to get the float value.
* EZO Driver (`AtlasScientificEzo`):
  * Protocol: Uses a text-based (ASCII) command protocol.
  * Initialization: Minimal or no-op (these devices are typically always ready or auto-on).
  * Read Cycle: Sends the ASCII character 'R', waits for a longer processing time, and reads a fixed 8-byte response.
  * Parsing: Validates "magic" start/end bytes (1 and 0), converts the inner ASCII string (e.g., "23.50") to a float.

Context and factory (`AtlasScientific` struct)
* The main `AtlasScientific` struct acts as the context. It holds a `HashMap<AquariumSignal`, `Box<dyn AtlasScientificDriver>>`.
* Factory Logic: The `create_drivers` method functions as a factory. It reads the `aquarium_control.toml` configuration (specifically fields like `sensor_type_ph = "oem"` or `"ezo"`) and
instantiates the correct driver implementation for each sensor (temperature, pH, conductivity).
* Execution: The main thread loop calls `driver.send_request...` and `driver.receive_response...` on the active driver, unaware of whether it is communicating via binary registers or ASCII commands.

Communication Flow

The architecture decouples protocol logic from bus I/O:
1. Driver creates an abstraction-specific `I2cRequest` (containing address, write buffer, read length, delay).
2. `AtlasScientific` thread sends this request via a channel to the `I2cInterface` thread.
3. `I2cInterface` thread performs the physical I2C transaction.
4. `AtlasScientific` thread receives the raw bytes and passes them back to the driver for parsing.
5. Additionally, `AtlasScientific` performs measurement value checks informing deviations to `Monitors`.

This design enables the system to mix and match sensor types (e.g., an OEM type pH sensor circuit with an EZO type temperature sensor circuit) purely through configuration changes.

# Monitors
The Monitors module (`src/watchmen/monitors.rs`) is a dedicated Tokio task that aggregates and stores historical system state information.
It interacts with the following modules:
* Refill
* Atlas Scientific
* Signal handler

The Monitors task receives data from the other modules by polling channels.

The data is transferred in specific structs ("Views"), namely `RefillMonitorView` and `AtlasScientificMonitorView`.

`Monitors` contains deduplication logic: data is only stored when it differs from the previous sample.

The number of samples is also limited (rolling window) to avoid unbounded memory growth.

# Binaries
The crate builds the following binaries:
* `aquarium_control` (`src/main.rs`) – Main aquarium control daemon.
* `aquarium_client` (`src/bin/aquarium_client.rs`) – Terminal client for sending commands via POSIX message queue.
* `aquarium_commissioning` (`src/bin/aquarium_commissioning.rs`) – Interactive TUI for commissioning the aquarium control hardware.
* `aquarium_test_server` (`src/bin/aquarium_test_server.rs`) – Simulator / test server providing virtual sensor signals and relay emulation over TCP.

# Building, Testing, and Release

## Cargo Features
* `test-utils`: Required to compile and run the integration test suites (`database`, `food`, `launch`, `mineral`, `sensors`, `thermal`, `watchmen`, `water`).
* `target_hw` (Linux only): Enables optional Raspberry Pi hardware dependencies (`rppal`, `ws2818-rgb-led-spi-driver`) for GPIO, I2C, and WS2812B SPI LEDs.
* `controllino_hw`: Enables Controllino hardware-in-the-loop relay tests.

Common commands:
```bash
# Fast unit tests (no MariaDB or /dev/mqueue required)
cargo test --lib

# Full unit + integration test suite
cargo test --features test-utils

# Release build for Raspberry Pi 4 (64-bit ARM, Linux, glibc 2.31-compatible via cargo-zigbuild)
cargo zigbuild --release --target aarch64-unknown-linux-gnu.2.31 --features "target_hw controllino_hw"
```

## Pre-commit Hooks
The repository ships a versioned Git pre-commit hook in `.githooks/pre-commit`. Enable it per clone (macOS or Linux/Lima) with:
```bash
git config core.hooksPath .githooks
```
When Rust or Cargo files are staged, the hook checks staged diff whitespace/conflict markers, `cargo fmt --all -- --check`, `cargo clippy` (default, `--features test-utils`, and on Linux `--features target_hw`), and `cargo test --lib`.

## Requirements Traceability
Component definitions (`COMP__core*`) and Level-2 software requirements (`SW_REQ__*`) are maintained as Sphinx-Needs RST under `docs/` (`docs/components.rst` and `docs/requirements/*.rst`) and traced against `[impl->SW_REQ__...]`, `[utest->SW_REQ__...]`, and `[itest->SW_REQ__...]` annotations in `src/` and `tests/`.

Build and validate end-to-end traceability from the sibling `aquariumcontrol-doc` repository:
```bash
make -C ../aquariumcontrol-doc strict CORE_DIR="$PWD"
```

To check that every Rust test case in `src/` and `tests/` has a requirement tag:
```bash
python3 scripts/check_test_case_req_links.py --summary-only
```

## Release Preparation
On Linux, `scripts/prepare_release.sh` automates the release procedure (after bumping and committing the version in `Cargo.toml`):
1. Verifies required test files and permissions (`/var/local/aquarium-ctrl`, `/var/local/*.pid`, `/var/log/aquarium.log`, `/var/log/watchdog.log`, `/dev/mqueue/aquarium_control.*`).
2. Executes all tests (`cargo test --features test-utils`).
3. Generates code coverage reports with `cargo-tarpaulin` (`tests/reports/tarpaulin/<version>/`).
4. Generates code coverage reports with `cargo +nightly llvm-cov` (`tests/reports/llvm-cov/<version>/`, excluding boilerplate/mock files via `--ignore-filename-regex`).
5. Builds and validates Sphinx-Needs requirements traceability via `aquariumcontrol-doc` and archives `traceability.html` + `needs.json` under `tests/reports/requirements/<version>/`.
6. Cross-compiles release binaries for Raspberry Pi 4 (`cargo zigbuild`, default target `aarch64-unknown-linux-gnu.2.31`, `--features "target_hw controllino_hw"`).
7. Creates an annotated SemVer Git tag (`v<version>`).

Run `./scripts/prepare_release.sh --help` or `./scripts/prepare_release.sh --dry-run` for options and pre-flight validation.