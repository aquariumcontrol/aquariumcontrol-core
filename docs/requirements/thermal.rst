====================================================
Thermal Control (Heating & Ventilation) Requirements
====================================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__thermal`.

.. sw_req:: Ventilation Cooling Control
   :id: SW_REQ__thermal__ventilation_cooling
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__ventilation_cooling
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_ventilation_cooling~1
   :version: 1

   The ventilation controller shall actuate ventilation cooling fans using a two-point control loop depending on the actual water temperature setpoint thresholds.

.. sw_req:: Read Ventilation Limits
   :id: SW_REQ__thermal__read_ventilation_limits
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__read_ventilation_window
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~thermal_read_ventilation_limits~1
   :version: 1

   The controller shall repeatedly read ventilation temperature setpoint windows and hysteresis from the database.

.. sw_req:: Stop Ventilation Control Remotely
   :id: SW_REQ__thermal__remote_ventilation_stop
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__stop_ventilation_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_remote_ventilation_stop~1
   :version: 1

   The controller shall immediately turn off ventilation fan relays and suspend automated cooling loops upon receiving a remote ``Stop`` command.

.. sw_req:: Restart Ventilation Control Remotely
   :id: SW_REQ__thermal__remote_ventilation_start
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__restart_ventilation_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_remote_ventilation_start~1
   :version: 1

   The controller shall resume automated temperature cooling loops upon receiving a remote ``Start`` command.

.. sw_req:: Heater Heating Control
   :id: SW_REQ__thermal__heater_heating
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__heater_heating
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_heater_heating~1
   :version: 1

   The heating controller shall actuate the heater relay using a two-point control loop depending on the actual water temperature setpoint thresholds.

.. sw_req:: Read Heating Limits
   :id: SW_REQ__thermal__read_heating_limits
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__read_heating_window
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~thermal_read_heating_limits~1
   :version: 1

   The controller shall repeatedly read heating temperature setpoint windows and hysteresis from the database.

.. sw_req:: Stop Heating Control Remotely
   :id: SW_REQ__thermal__remote_heating_stop
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__stop_heating_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_remote_heating_stop~1
   :version: 1

   The controller shall immediately turn off the heater relay and suspend automated heating loops upon receiving a remote ``Stop`` command.

.. sw_req:: Restart Heating Control Remotely
   :id: SW_REQ__thermal__remote_heating_start
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__restart_heating_remotely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_remote_heating_start~1
   :version: 1

   The controller shall resume automated temperature heating loops upon receiving a remote ``Start`` command.

.. sw_req:: Inhibit Heater on Low Sump Water Level
   :id: SW_REQ__thermal__inhibit_heating_low_water
   :reqtype: Functional
   :safety: property
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__heater_safety_interlock
   :mitigates: HAZ__thermal_runaway_heater
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_inhibit_heating_low_water~1
   :version: 1

   The heating controller shall monitor the tank level switch and immediately disable the heater relay if a low water level is detected in the sump, preventing heater burnout.

.. sw_req:: Check Distinct Target Temperature Windows
   :id: SW_REQ__thermal__distinct_interval_check
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__distinct_temperature_windows
   :mitigates: HAZ__excessive_evaporation
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~thermal_distinct_interval_check~1
   :version: 1

   Upon startup, the control system shall verify that the target temperature windows for heating and ventilation do not overlap, aborting startup if an overlap is detected.

.. sw_req:: Connect to Database for Heating Statistics
   :id: SW_REQ__thermal__connect_heating_stats
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__heater_heating
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_connect_heating_stats~1
   :version: 1

   The software shall connect to the database and initialize the SQL interface for recording daily heating energy statistics, verifying table row count limits.

.. sw_req:: Connect to Database for Midnight Calculation
   :id: SW_REQ__thermal__midnight_calculator
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__heater_heating
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_midnight_calculator~1
   :version: 1

   The software shall connect to the database and initialize the midnight calculator interface to determine duration until midnight for daily statistics calculation.

.. sw_req:: Observe Operational Time Window for heater
   :id: SW_REQ__thermal__observe_schedule_heater
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__schedule__inhibit_heating
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_observe_schedule_heater~1
   :version: 1

   The controller shall monitor the schedule check inhibition status and suspend heater actuation if the current daytime is outside the configured allowed operational window.

.. sw_req:: Observe Operational Time Window for ventilation
   :id: SW_REQ__thermal__observe_schedule_ventilation
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__schedule__inhibit_ventilation
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~thermal_observe_schedule_ventilation~1
   :version: 1

   The controller shall monitor the schedule check inhibition status and suspend ventilation actuation if the current daytime is outside the configured allowed operational window.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__thermal__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~thermal_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.

.. sw_req:: Temperature gradient
   :id: SW_REQ__thermal__temperature_gradient
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__temperature_gradient
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~thermal_temperature_gradient~1
   :version: 1

   The controller shall calculate the time-based gradient of the water temperature signal.

.. sw_req:: Temperature gradient monitoring
   :id: SW_REQ__thermal__temperature_gradient_monitor
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__thermal
   :derived_from: SYS_REQ__thermal__temperature_gradient
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~thermal_temperature_gradient_monitor~1
   :version: 1

   The controller shall use the temperature gradient signal to detect a potential malfunction of either heater or ventilation.
