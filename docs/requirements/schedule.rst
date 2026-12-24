========================================
Actuator Schedule Evaluator Requirements
========================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__schedule`.

.. sw_req:: Read Schedule Entries
   :id: SW_REQ__schedule__read_entries
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__schedule
   :derived_from: SYS_REQ__schedule__read_entries
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~schedule_read_entries~1
   :version: 1

   The control system shall query the ``schedule`` database table at regular intervals to load allowed operational windows (start time of day, stop time of day) for each actuator category.

.. sw_req:: Inhibit Refill Operations
   :id: SW_REQ__schedule__inhibit_refill
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__schedule
   :derived_from: SYS_REQ__schedule__inhibit_refill
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~schedule_inhibit_refill~1
   :version: 1

   The schedule check controller shall evaluate the current local time of day against the refill operational window, raising an inhibition flag to the refill subsystem if the current time is outside the allowed window.

.. sw_req:: Inhibit Balling Dosing Operations
   :id: SW_REQ__schedule__inhibit_mineral
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__schedule
   :derived_from: SYS_REQ__schedule__inhibit_mineral
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~schedule_inhibit_mineral~1
   :version: 1

   The schedule check controller shall evaluate local time against the mineral dosing window, raising an inhibition flag to the dosing loop if the current time is outside the allowed window.

.. sw_req:: Inhibit Heating Operations
   :id: SW_REQ__schedule__inhibit_heating
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__schedule
   :derived_from: SYS_REQ__schedule__inhibit_heating
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~schedule_inhibit_heating~1
   :version: 1

   The schedule check controller shall evaluate local time against the heating operational window, raising an inhibition flag to the heating loop if the current time is outside the allowed window.

.. sw_req:: Inhibit Ventilation Operations
   :id: SW_REQ__schedule__inhibit_ventilation
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__schedule
   :derived_from: SYS_REQ__schedule__inhibit_ventilation
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~schedule_inhibit_ventilation~1
   :version: 1

   The schedule check controller shall evaluate local time against the ventilation operational window, raising an inhibition flag to the ventilation loop if the current time is outside the allowed window.

.. sw_req:: Connect to database
   :id: SW_REQ__schedule__connect_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__schedule
   :derived_from: SYS_REQ__schedule__read_entries
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~schedule_connect_database~1
   :version: 1

   The software shall connect to the database and initialize the SQL interface for reading schedule entries.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__schedule__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__schedule
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~schedule_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
