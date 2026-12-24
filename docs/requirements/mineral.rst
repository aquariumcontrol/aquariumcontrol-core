==============================================
Balling Mineral Dosing Controller Requirements
==============================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__mineral`.

.. sw_req:: Read Balling Profiles
   :id: SW_REQ__mineral__read_profiles
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__read_profiles
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~mineral_read_profiles~1
   :version: 1

   The control system shall query the database at check intervals to retrieve dosing pump configuration limits, calibration parameters, and daily dosing quantities.

.. sw_req:: Compute Next Mineral Injection Due Time
   :id: SW_REQ__mineral__compute_due
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__compute_next_due_time
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~mineral_compute_due~1
   :version: 1

   The controller shall read the historic dosing logs and determine when the next dosing pump injection is due based on the daily target dose and dosing frequency.

.. sw_req:: Calculate Dosing Injection Duration
   :id: SW_REQ__mineral__calc_duration
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__calculate_injection_duration
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~mineral_calc_duration~1
   :version: 1

   The controller shall convert target dosing volumes to active relay runtime seconds using each pump's calibrated flow rate constants.

.. sw_req:: Log Mineral Dosing Operation
   :id: SW_REQ__mineral__log_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__log_database
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~mineral_log_database~1
   :version: 1

   The control system shall write records to the database dosing log table containing pump ID, volume dosed, execution time, and status.

.. sw_req:: Execute Manual Dosing
   :id: SW_REQ__mineral__manual_dosing
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__execute_manual_dosing
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~mineral_manual_dosing~1
   :version: 1

   The controller shall parse manual dosing requests targeting specific pumps and actuate them for the requested duration immediately.

.. sw_req:: Stop Mineral Dosing Indefinitely
   :id: SW_REQ__mineral__stop_indefinitely
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__stop_indefinitely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~mineral_stop_indefinitely~1
   :version: 1

   The controller shall cancel active dosing pump operations and suspend automatic dosing cycles upon receiving a ``Stop`` command.

.. sw_req:: Connect to database
   :id: SW_REQ__mineral__connect_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__read_profiles
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~mineral_connect_database~1
   :version: 1

   The software shall connect to the database and initialize the SQL interface for mineral dosing parameters, verifying row count limits.

.. sw_req:: Restart Mineral Dosing
   :id: SW_REQ__mineral__restart
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__mineral__restart_operations
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~mineral_restart~1
   :version: 1

   The controller shall resume automatic mineral dosing cycles upon receiving a ``Start`` command.

.. sw_req:: Observe Operational Time Window
   :id: SW_REQ__mineral__observe_schedule
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__schedule__inhibit_mineral
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~mineral_observe_schedule~1
   :version: 1

   The controller shall monitor the schedule check inhibition status and prevent or suspend mineral dosing operations if the current daytime is outside the configured allowed operational window.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__mineral__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__mineral
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~mineral_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
