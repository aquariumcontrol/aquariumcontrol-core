=========================================
Automated Feeding Controller Requirements
=========================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__food`.

.. sw_req:: Read Feed Schedules
   :id: SW_REQ__food__read_schedule
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__read_schedule
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~food_read_schedule~1
   :version: 1

   The control system shall query the ``feed_schedule`` database table at regular intervals to load active feeding times, repetition frequencies, and linked profile IDs.

.. sw_req:: Read Feed Profiles
   :id: SW_REQ__food__read_profiles
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__read_profiles
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~food_read_profiles~1
   :version: 1

   The control system shall query the ``feed_profile`` database table to load configured feeding sequences, each consisting of up to ten phases of pause and feed durations, specifying device ON/OFF states.

.. sw_req:: Execute Feed Schedule
   :id: SW_REQ__food__execute_schedule
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__execute_scheduled_profile
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~food_execute_schedule~1
   :version: 1

   The controller shall monitor local time against scheduled feeding entry times, and actuate the feeder and peripheral relays (such as turning off skimmer/pumps) according to the active profile phases.

.. sw_req:: Execute Remote Feed Request
   :id: SW_REQ__food__execute_remote
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__execute_remote_profile
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~food_execute_remote~1
   :version: 1

   The controller shall parse immediate manual feed requests received via the OS message queues and initiate feed profile execution immediately.

.. sw_req:: Remote Feed Stop
   :id: SW_REQ__food__stop_indefinitely
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__stop_indefinitely
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~food_stop_indefinitely~1
   :version: 1

   The controller shall abort any active feed operation and suspend scheduled feedings indefinitely upon receiving a ``Stop`` command.

.. sw_req:: Remote Feed Restart
   :id: SW_REQ__food__restart
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__restart_operations
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~food_restart~1
   :version: 1

   The controller shall resume scheduled feeding cycles upon receiving a ``Start`` command.

.. sw_req:: Log Feed Operation
   :id: SW_REQ__food__log_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__log_database
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~food_log_database~1
   :version: 1

   The controller shall log each feeding execution in the database log tables containing profile ID, time of execution, and status.

.. sw_req:: Connect to database
   :id: SW_REQ__food__connect_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__food__read_schedule
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~food_connect_database~1
   :version: 1

   The software shall connect to the database and initialize the SQL interface for feed schedules and profiles, checking table row count limits.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__food__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__food
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~food_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
