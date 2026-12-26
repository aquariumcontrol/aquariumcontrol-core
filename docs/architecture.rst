=================================
aquariumcontrol-core Architecture
=================================

Component-level architecture views (``comp_arc`` / ``COMP_ARC__``) detailing
the internal concurrency topology and safety-critical state machines of
:need:`MOD__core`.

.. comp_arc:: Tokio Async Task & OS Thread Topology
   :id: COMP_ARC__core__tokio_task_topology
   :view_type: static
   :status: valid
   :belongs_to: MOD__core
   :uses: INT__controllino_serial, INT__posix_mq, INT__ramdisk_live_data, INT__mariadb_schema, INT__sensors_atlas_i2c, INT__sensors_ds18b20_1wire, INT__sensors_dht_gpio, INT__sensors_tank_level_gpio, INT__simulator_tcp
   :fulfils: SW_REQ__relays__manager_dispatch_and_retry, SW_REQ__dispatch__process_posix_messages, SW_REQ__utilities__process_signals
   :version: 1

   Static concurrency architecture of ``aquarium_control`` (orchestrated in
   ``src/launch/run.rs``). Cooperative controllers, managers, and monitors run
   inside a bounded Tokio runtime (1 worker thread, up to 4 blocking threads),
   while microsecond-timing or blocking drivers (``Dht`` and
   ``TcpCommunication``) execute on dedicated OS threads. For the complete task
   and thread inventory and ``tokio-console`` diagnostics, see
   :doc:`async_runtime`.

   .. uml:: diagrams/tokio_task_topology.puml
      :align: center

   * **Command & coordination paths (Tokio MPSC):** ``Messaging`` dispatches
     external commands to subsystems, controllers request schedule permissions
     from ``ScheduleCheck`` and serialized hardware actuations from
     ``RelayManager``, and ``SignalHandler`` broadcasts ``Quit`` during
     shutdown.
   * **Telemetry sharing** (``Arc<Mutex<...>>``): Sensor producers publish the
     latest validated readings into mutex-guarded snapshots consumed without
     blocking by controllers and ``DataLogger`` (monitored for lock contention
     via ``CheckMutexAccessDurationTrait``).

.. comp_arc:: Fresh Water Refill Controller State Machine
   :id: COMP_ARC__water__refill_state_machine
   :view_type: state_machine
   :status: valid
   :belongs_to: COMP__core__water
   :uses: INT__sensors_tank_level_gpio, INT__mariadb_schema, INT__posix_mq, INT__ramdisk_live_data
   :fulfils: SW_REQ__water__determine_refill, SW_REQ__water__hysteresis, SW_REQ__water__detect_switch_stuck_high, SW_REQ__water__detect_switch_stuck_low, SW_REQ__water__limit_refill_hourly, SW_REQ__water__limit_refill_24h, SW_REQ__water__limit_min_refill_interval, SW_REQ__water__startup_data_recovery, SW_REQ__water__db_failure_inhibition, SW_REQ__water__remote_stop, SW_REQ__water__remote_start, SW_REQ__water__remote_reset_errors
   :version: 1

   State machine of ``Refill`` (``src/water/refill.rs``,
   ``refill_status.rs``, ``refill_error_states.rs``) showing startup history
   recovery across reboots, normal evaporation refill with hysteresis, latched
   overfill/sensor/DB fault inhibition, and operator remote control transitions:

   .. uml:: diagrams/refill_state_machine.puml
      :align: center

   * **Precedence of external states** (``RefillStatus::description()``,
     published to ``/var/local/aquarium-ctrl/refillctrl``): ``STOPPED`` takes
     precedence over ``ERROR``, which takes precedence over ``ACTIVE``.
   * **Reboot safety:** Reloading 1-hour and 24-hour ``refill_log`` statistics
     on startup prevents a reboot from clearing overfill limits.

.. comp_arc:: Application Startup Sequence
   :id: COMP_ARC__core__startup_sequence
   :view_type: dynamic
   :status: valid
   :belongs_to: MOD__core
   :uses: INT__mariadb_schema, INT__posix_mq, INT__ramdisk_live_data
   :fulfils: SW_REQ__utilities__validate_cli_arguments, SW_REQ__utilities__parse_toml_config, SW_REQ__utilities__initialize_file_logger, SW_REQ__utilities__write_pid_file, SW_REQ__utilities__check_version_compatibility, SW_REQ__database__connection_pool, SW_REQ__database__startup_preconditions
   :version: 1

   Two-layer initialization sequence of ``aquarium_control`` (``main()`` error
   wrapper delegating to ``run()`` in ``src/launch/run.rs``) executing six
   sequential phases before entering steady-state execution:

   .. uml:: diagrams/startup_sequence.puml
      :align: center

   * **Decoupled activation:** ``ExecutionConfig`` carries only module boolean
     flags rather than the full TOML configuration, avoiding shared ownership
     across spawned tasks.
   * **Sensor warmup delay:** Phase 6 enforces a 3-second startup delay so
     sensor tasks populate initial valid readings before control loops begin
     actuating relays.

.. comp_arc:: Atlas Scientific Sensor Driver Strategy & Factory Architecture
   :id: COMP_ARC__sensors__atlas_driver_pattern
   :view_type: static
   :status: valid
   :belongs_to: COMP__core__sensors
   :uses: INT__sensors_atlas_i2c
   :fulfils: SW_REQ__sensors__read_atlas_scientific
   :version: 1

   Internal Strategy and Factory architecture decoupling Atlas Scientific probe
   protocol handling (``src/sensors/atlas_scientific_driver.rs``) from physical
   I2C bus arbitration (``src/sensors/i2c_interface.rs``). See
   :need:`INT__sensors_atlas_i2c` for wire-level OEM register addresses, EZO
   framing, and byte decoding rules.

   .. uml:: diagrams/atlas_driver_pattern.puml
      :align: center

   * **Configuration-driven factory:** ``AtlasScientific::create_drivers`` reads
     ``aquarium_control.toml`` (e.g. ``sensor_type_ph = "oem"`` or ``"ezo"``)
     and populates a ``HashMap<AquariumSignal, Box<dyn AtlasScientificDriver>>``,
     allowing OEM and EZO probes to be mixed freely per signal.
   * **Bus & validation separation:** Drivers produce ``I2cRequest`` structs
     sent over MPSC channels to the serialized ``i2c_interface`` task; returned
     bytes are parsed by the active driver, validated against plausible physical
     bounds in ``AtlasScientific`` before updating shared mutexes, and reported
     to ``monitors`` via ``AtlasScientificMonitorView`` on out-of-range states.
