==========================================
Fresh Water Refill Controller Requirements
==========================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__water`.

.. sw_req:: Read Pre-Processed Level Switch Position
   :id: SW_REQ__water__read_level_switch
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__read_level_switch
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The refill controller shall use the pre-processed tank level switch signals (``tank_level_switch_position_stabilized`` and ``tank_level_switch_invalid``).

.. sw_req:: Connect to database
   :id: SW_REQ__water__connect_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__read_level_switch
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The software shall connect to the database and initialize the SQL interface for water refill parameters, verifying row count limits and recovering initial refill state.

.. sw_req:: Determine Refill Trigger
   :id: SW_REQ__water__determine_refill
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__determine_refill_trigger
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   The controller shall initiate a fresh water refill if the stabilized switch position is LOW, the sensor status is valid, and no active error states or schedule inhibitions are present.

.. sw_req:: Database Failure Inhibition
   :id: SW_REQ__water__db_failure_inhibition
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__recognize_error_states
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The refill controller shall inhibit and lock out further fresh water refill operations if a database communication failure occurs (such as failing to read historical statistics or failing to write logs).

.. sw_req:: Observe Operational Time Window
   :id: SW_REQ__water__observe_schedule
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__schedule__inhibit_refill
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 2

   The refill controller shall monitor the schedule check inhibition status and prevent or suspend refill pump operations if the current daytime is outside the configured allowed operational window.

.. sw_req:: Mutex Actuation Protection
   :id: SW_REQ__water__actuate_pump
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__actuate_refill_pump
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The refill controller shall use the shared mutex (``mutex_device_scheduler_refill``) to serialize relay state changes and avoid parallel actuation of conflicting device relays when starting or stopping the refill pump.

.. sw_req:: Hysteresis (Additional Refill Volume)
   :id: SW_REQ__water__hysteresis
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__actuate_refill_pump
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The refill controller shall implement a hysteresis functionality. Once the pre-processed level switch signals HIGH (sump full), the controller shall continue to actuate the pump for an additional duration corresponding to the calibrated ``additional_refill_volume`` before turning off the pump.

.. sw_req:: Log Refill Operation
   :id: SW_REQ__water__log_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__log_refill_database
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The control system shall log each refill sequence by creating a record in the
   database ``refill_log`` table, capturing timestamp, duration, calculated
   refill volume (based on duration and pump flow rate), system error code, and
   an ``aborted`` flag set to ``false`` when the refill completed without
   interruption and ``true`` otherwise (e.g., on system shutdown, invalid
   switch, or maximum-volume safety cutoff).

.. sw_req:: Detect Tank Level Switch Stuck-High Fault
   :id: SW_REQ__water__detect_switch_stuck_high
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__recognize_error_states
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The refill controller shall raise a Stuck-High fault if the tank level switch remains
   HIGH without indicating a low water level for longer than
   ``max_duration_since_last_refill``.

.. sw_req:: Detect Tank Level Switch Stuck-Low Fault
   :id: SW_REQ__water__detect_switch_stuck_low
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__recognize_error_states
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   During an active refill operation, the water injection controller shall abort pumping
   and raise a Stuck-Low fault if the cumulative pumped volume exceeds
   ``max_refill_volume`` before the tank level switch transitions to HIGH.

.. sw_req:: Enforce Hourly Refill Volume and Count Limits
   :id: SW_REQ__water__limit_refill_hourly
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__overfill_protection
   :mitigates: HAZ__water_overfill
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   The refill controller shall inhibit subsequent refill operations whenever the refill
   volume or refill count recorded within the last hour exceeds
   ``max_refill_volume_hour`` or ``max_refill_count_hour``.

.. sw_req:: Enforce 24-Hour Refill Volume and Count Limits
   :id: SW_REQ__water__limit_refill_24h
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__overfill_protection
   :mitigates: HAZ__water_overfill
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   The refill controller shall inhibit subsequent refill operations whenever the refill
   volume or refill count recorded within the last 24 hours exceeds
   ``max_refill_volume_24h`` or ``max_refill_count_24h``.

.. sw_req:: Enforce Minimum Interval Between Refills
   :id: SW_REQ__water__limit_min_refill_interval
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__overfill_protection
   :mitigates: HAZ__water_overfill
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   The refill controller shall inhibit subsequent refill operations if the elapsed time
   since the previous refill is shorter than ``min_interval_last_refill``, unless a
   one-shot operator ``ResetAllErrors`` command was received within the active reset
   grace window (``max(2 * check_interval, 60)`` seconds) and has not yet been consumed
   by a refill cycle.

.. sw_req:: Startup Data Recovery
   :id: SW_REQ__water__startup_data_recovery
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__recognize_error_states
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   Upon application startup, the controller shall read historical refill logs from the database to initialize the 1-hour and 24-hour volume and count statistics, preventing the unintentional reset of error states across system reboots.

.. sw_req:: Configure Physical Refill Pump Calibration Parameters
   :id: SW_REQ__water__pump_calibration_parameters
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__overfill_protection
   :mitigates: HAZ__water_overfill
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :version: 1

   The water injection controller shall accept physical pump flow rate
   (``refill_pump_flow``), hysteresis volume (``additional_refill_volume``), and maximum
   single refill volume (``max_refill_volume``) from the TOML configuration to compute
   per-cycle refill increments and single-refill limits.

.. sw_req:: Configure Overfill Safety Threshold Parameters
   :id: SW_REQ__water__safety_limit_parameters
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__overfill_protection
   :mitigates: HAZ__water_overfill
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :version: 1

   The refill controller shall load and apply user-configured overfill safety thresholds
   (``max_refill_volume_hour``, ``max_refill_volume_24h``, ``max_refill_count_hour``,
   ``max_refill_count_24h``, and ``min_interval_last_refill``) from the TOML configuration.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__water__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.

.. sw_req:: Handle Quit Shutdown Signal
   :id: SW_REQ__water__handle_quit_signal
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__stop_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   Upon receiving a ``Quit`` signal from the signal handler, the refill and water
   injection controllers shall immediately stop the refill pump if active, exit the level
   monitoring loop, acknowledge shutdown, and wait for termination.

.. sw_req:: Handle Terminate Shutdown Signal
   :id: SW_REQ__water__handle_terminate_signal
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__stop_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   Upon receiving a ``Terminate`` signal from the signal handler after shutdown
   acknowledgment, the refill controller shall exit its execution context cleanly.

.. sw_req:: Stop Fresh Water Refill Remotely
   :id: SW_REQ__water__remote_stop
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__stop_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   Upon receiving a remote ``Stop`` command from the messaging dispatcher, the refill
   controller shall inhibit automated fresh water refill cycles indefinitely.

.. sw_req:: Restart Fresh Water Refill Remotely
   :id: SW_REQ__water__remote_start
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__start_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   Upon receiving a remote ``Start`` command from the messaging dispatcher, the refill
   controller shall resume automated fresh water refill cycles.

.. sw_req:: Reset Refill Error States Remotely
   :id: SW_REQ__water__remote_reset_errors
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__reset_errors_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   Upon receiving a remote ``ResetAllErrors`` command from the messaging dispatcher, the
   refill controller shall clear latched refill error states, wake promptly from its
   cycle sleep interval, and arm a one-shot, grace-window-bounded waiver of
   ``min_interval_last_refill`` so the next manual recovery increment can execute
   immediately while all per-cycle, hourly, and 24-hour limits remain enforced.

.. sw_req:: Report Refill Diagnostic Status to Monitors
   :id: SW_REQ__water__monitor_reporting
   :reqtype: Interface
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__recognize_error_states
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The refill controller shall transmit diagnostic status snapshots
   (``RefillMonitorView``) to the monitoring subsystem over its MPSC channel whenever
   limit or error flags change.
