===============================================
Sensor Acquisition & Preprocessing Requirements
===============================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__sensors`.

.. sw_req:: Read Sensor Data
   :id: SW_REQ__sensors__read_data
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~sensors_read_data~1
   :version: 1

   The control system shall read measurements from configured sensor hardware:

   - Water temperature and ambient parameters using 1-wire DS18B20 drivers.
   - Ambient temperature/humidity from DHT22 GPIO line pulses.
   - Water temperature, pH, and conductivity via I2C communications to Atlas Scientific EZO/OEM chips.
   - Tank level state from physical digital level switch inputs.

.. sw_req:: Tank Level Switch Signal Preprocessing
   :id: SW_REQ__sensors__tank_level_switch_preprocessing
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~sensors_tank_level_switch_preprocessing~1
   :version: 1

   The software shall perform preprocessing on the raw digital input from the tank level switch GPIO pin:

   - Apply a stabilization/debounce filter counting consecutive matching readings (configured via ``tank_level_switch_position_low_stabilization_count``).
   - Publish a pre-processed boolean flag ``tank_level_switch_position_stabilized`` representing the stabilized switch position.
   - Publish a pre-processed boolean flag ``tank_level_switch_invalid`` representing the signal invalidity status in case of signal interface failures.

.. sw_req:: Tank Level Switch Signal Invalid behavior
   :id: SW_REQ__sensors__tank_level_switch_invalid
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~sensors_tank_level_switch_invalid~1
   :version: 1

   The software shall set the processed tank level switch signal directly to high if an invalid input signal is detected.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__sensors__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~sensors_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
