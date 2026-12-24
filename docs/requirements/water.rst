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
   :legacy_id: swreq~water_read_level_switch~1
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
   :legacy_id: swreq~water_connect_database~1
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
   :legacy_id: swreq~water_determine_refill~1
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
   :legacy_id: swreq~water_db_failure_inhibition~1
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
   :legacy_id: swreq~water_observe_schedule~2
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
   :legacy_id: swreq~water_actuate_pump~1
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
   :legacy_id: swreq~water_hysteresis~1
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
   :legacy_id: swreq~water_log_database~1
   :version: 1

   The control system shall log each refill sequence by creating a record in the database ``refill`` table, capturing start/stop timestamps, duration, calculated refill volume (based on duration and pump flow rate), and the system error code.

.. sw_req:: Error Detection (Stuck-High and Stuck-Low)
   :id: SW_REQ__water__error_detection
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__recognize_error_states
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~water_error_detection~1
   :version: 1

   The controller shall identify and raise errors for:

   - **Stuck-High**: The level switch has not indicated a low level (remains HIGH) for an extended period of time exceeding ``max_duration_since_last_refill``.
   - **Stuck-Low**: The level switch fails to indicate a high level (remains LOW) during an active refill operation within a maximum pump runtime timeout based on a target maximum water volume for the refill operation.

.. sw_req:: Faulty Sensor Protection (Volume & Count Limits)
   :id: SW_REQ__water__faulty_switch_protection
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
   :legacy_id: swreq~water_faulty_switch_protection~1
   :version: 1

   The controller shall protect against overfilling by monitoring and enforcing the following limits:

   - Maximum permitted refill volume and maximum refill count within the last 24 hours (``max_refill_volume_24h`` and ``max_refill_count_24h``).
   - Maximum permitted refill volume and maximum refill count within the last hour (``max_refill_volume_hour`` and ``max_refill_count_hour``).

   If any of these limits are exceeded, subsequent refill operations shall be inhibited.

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
   :legacy_id: swreq~water_startup_data_recovery~1
   :version: 1

   Upon application startup, the controller shall read historical refill logs from the database to initialize the 1-hour and 24-hour volume and count statistics, preventing the unintentional reset of error states across system reboots.

.. sw_req:: Calibration Parameters
   :id: SW_REQ__water__calibration_parameters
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
   :legacy_id: swreq~water_calibration_parameters~1
   :version: 1

   The system shall allow the user to define physical pump flow and volume limits in the configuration TOML file:

   - Refill pump flow rate (``refill_pump_flow`` in liters per second).
   - Maximum allowed single refill volume (``max_refill_volume`` in Liters).
   - Safety limit thresholds (``max_refill_volume_hour``, ``max_refill_volume_24h``, ``max_refill_count_hour``, ``max_refill_count_24h``).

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
   :legacy_id: swreq~water_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.

.. sw_req:: Shutdown Sequence
   :id: SW_REQ__water__shutdown_sequence
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__stop_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~water_shutdown_sequence~1
   :version: 1

   The controller shall handle OS shutdown requests received via the message channel from the signal handler:

   - Upon receiving a ``Quit`` signal, it shall immediately stop the refill pump if it is active and exit the inner loop for monitoring the tank level switch and poll for further signals.
   - Upon receiving a ``Terminate`` signal, it shall exit the thread context cleanly.

.. sw_req:: Channel Communication
   :id: SW_REQ__water__channel_communication
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__water
   :derived_from: SYS_REQ__water__reset_errors_remotely, SYS_REQ__water__start_remotely, SYS_REQ__water__stop_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~water_channel_communication~1
   :version: 1

   The refill controller shall communicate with other threads using MPSC queues:

   - **relay_manager**: to send pump relay commands and receive state feedback.
   - **signal_handler**: to receive ``Quit``/``Terminate`` signals and return completion acknowledgments.
   - **schedule_check**: to query allowed operational time windows.
   - **messaging**: to receive remote user control overrides (``Start``, ``Stop``, ``ResetAllErrors``).
   - **monitors**: to send diagnostic status views (``RefillMonitorView``).
