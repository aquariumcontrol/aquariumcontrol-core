===========================
Core Application Components
===========================

Software module (``sw_mod`` / ``MOD__``) and component inventory (``comp`` / ``COMP__``)
for the Rust ``aquariumcontrol-core`` repository. Each software requirement (``sw_req``)
is allocated to one of the subsystem components via ``:satisfied_by:``.

.. sw_mod:: AquariumControl Core Application
   :id: MOD__core
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: livestock
   :security: NO
   :consists_of: COMP__core__database, COMP__core__dispatch, COMP__core__food, COMP__core__mineral, COMP__core__recorder, COMP__core__relays, COMP__core__schedule, COMP__core__sensors, COMP__core__simulator, COMP__core__thermal, COMP__core__utilities, COMP__core__watchmen, COMP__core__water, COMP__core__commissioning, COMP__core__cli_client, COMP__core__user_admin
   :version: 1

   Top-level Rust async control daemon (``aquarium_control``) and supporting binaries
   running on the Raspberry Pi 4.

.. comp:: Database Interface
   :id: COMP__core__database
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__system_infrastructure
   :uses: INT__mariadb_schema
   :version: 1

   Shared MariaDB/MySQL connection pooling, startup schema checks, and typed SQL query helpers (``src/database/``).

.. comp:: IPC Message Dispatcher
   :id: COMP__core__dispatch
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__system_infrastructure
   :implements: INT__posix_mq
   :version: 1

   POSIX message queue reader and binary IPC encoder/decoder routing remote commands to internal Tokio channels (``src/dispatch/``).

.. comp:: Automated Feeding Controller
   :id: COMP__core__food
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: livestock
   :security: NO
   :belongs_to: FEAT__food_dosing
   :version: 1

   Scheduled and manual multi-phase feeding controller with skimmer/pump coordination and runtime safeguards capping total profile duration and cumulative feeder on-time (``src/food/``).

.. comp:: Balling Mineral Dosing Controller
   :id: COMP__core__mineral
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: livestock
   :security: NO
   :belongs_to: FEAT__mineral_dosing
   :version: 1

   Scheduled and manual peristaltic mineral dosing controller with calibration and daily log tracking (``src/mineral/``).

.. comp:: Data Recorder & IIR Filtering
   :id: COMP__core__recorder
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__sensor_recording
   :implements: INT__ramdisk_live_data
   :uses: INT__mariadb_schema
   :version: 1

   Periodic sensor aggregation, IIR low-pass filtering, and MariaDB measurement logging (``src/recorder/``).

.. comp:: Relay Manager & Actuator Drivers
   :id: COMP__core__relays
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: livestock
   :security: NO
   :belongs_to: FEAT__relay_actuation
   :uses: INT__controllino_serial, INT__relay_gpio
   :version: 1

   Thread-safe relay actuation manager targeting Controllino USB serial or Raspberry Pi GPIO (``src/relays/``).

.. comp:: Actuator Schedule Evaluator
   :id: COMP__core__schedule
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__actuator_scheduling
   :version: 1

   Per-actuator daily operational time-window loader and inhibition flag evaluator (``src/schedule/``).

.. comp:: Sensor Acquisition & Preprocessing
   :id: COMP__core__sensors
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__sensor_recording
   :uses: INT__sensors_atlas_i2c, INT__sensors_ds18b20_1wire, INT__sensors_dht_gpio, INT__sensors_tank_level_gpio
   :version: 1

   DS18B20, DHT22, Atlas Scientific I2C OEM/EZO drivers, and tank level switch debouncing (``src/sensors/``).

.. comp:: TCP Hardware Simulator Client
   :id: COMP__core__simulator
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__hardware_simulator
   :uses: INT__simulator_tcp
   :version: 1

   Virtual sensor and actuator TCP client connecting to ``aquarium_test_server`` for HIL/integration testing (``src/simulator/``).

.. comp:: Thermal Control (Heating & Ventilation)
   :id: COMP__core__thermal
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: livestock
   :security: NO
   :belongs_to: FEAT__thermal_control
   :version: 1

   Two-point water temperature controllers, low-water heater interlock, distinct window check, and gradient monitoring (``src/thermal/``).

.. comp:: Platform Utilities & Configuration
   :id: COMP__core__utilities
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__system_infrastructure
   :version: 1

   OS signal handler, TOML config loader, database version check, PID lock file, and logging helpers (``src/utilities/``).

.. comp:: Watchdog & Loop Self-Monitoring
   :id: COMP__core__watchmen
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: livestock
   :security: NO
   :belongs_to: FEAT__relay_actuation
   :version: 1

   Loop execution/mutex timing monitors and Raspberry Pi hardware watchdog petting/stall reboot (``src/watchmen/``).

.. comp:: Fresh Water Refill Controller
   :id: COMP__core__water
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: property
   :security: NO
   :belongs_to: FEAT__water_refill
   :version: 1

   Evaporation refill controller with hysteresis, stuck-sensor detection, hourly/24h volume/count limits, and startup recovery (``src/water/``).

.. comp:: Hardware Commissioning TUI
   :id: COMP__core__commissioning
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__local_admin_tools
   :version: 1

   Interactive terminal UI binary (``src/bin/aquarium_commissioning.rs``) for direct
   low-level sensor inspection and manual relay actuation during hardware bring-up.

.. comp:: Local Shell CLI Client
   :id: COMP__core__cli_client
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: NO
   :belongs_to: FEAT__local_admin_tools
   :uses: INT__posix_mq
   :version: 1

   Command-line utility binary (``src/bin/aquarium_client.rs``) for sending binary IPC
   control commands to the running ``aquarium_control`` daemon over POSIX message queues.

.. comp:: User Management CLI & TUI
   :id: COMP__core__user_admin
   :repo: aquariumcontrol-core
   :language: rust
   :status: valid
   :safety: none
   :security: YES
   :belongs_to: FEAT__local_admin_tools
   :uses: INT__mariadb_schema
   :version: 1

   Dual-mode CLI and ``ratatui`` TUI binary (``src/bin/aquarium_users.rs``) for managing
   REST API user accounts and salted bcrypt credentials in the MariaDB ``users`` table.
