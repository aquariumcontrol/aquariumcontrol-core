===============================================
Sensor Acquisition & Preprocessing Requirements
===============================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__sensors`.

.. sw_req:: Read DS18B20 1-Wire Temperature Sensors
   :id: SW_REQ__sensors__read_ds18b20
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The DS18B20 driver shall read and parse water and ambient temperature measurements from
   configured 1-wire DS18B20 sensor files, rejecting malformed payloads and out-of-range
   readings.

.. sw_req:: Read DHT22 Ambient Temperature and Humidity Sensor
   :id: SW_REQ__sensors__read_dht22
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The DHT22 driver shall acquire ambient temperature and humidity measurements from GPIO
   pulse timings, verifying checksums and physical range bounds.

.. sw_req:: Read Atlas Scientific I2C Sensors
   :id: SW_REQ__sensors__read_atlas_scientific
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The Atlas Scientific driver and I2C interface shall communicate with EZO and OEM chips
   over I2C to acquire validated water temperature, pH, and conductivity measurements.

.. sw_req:: Read Tank Level Switch GPIO Input
   :id: SW_REQ__sensors__read_tank_level_gpio
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The GPIO handler shall validate the configured tank level switch GPIO pin assignment
   and read raw digital switch states from hardware.

.. sw_req:: Aggregate Sensor Signals in SensorManager
   :id: SW_REQ__sensors__aggregate_signals
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The ``SensorManager`` component shall validate sensor source selection and aggregate
   measurements from DS18B20, DHT22, Atlas Scientific, or the TCP simulator into unified
   sensor readings.

.. sw_req:: Debounce and Publish Stabilized Tank Level Switch Position
   :id: SW_REQ__sensors__tank_level_switch_debounce
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The tank level switch preprocessor shall apply an asymmetric stabilization filter
   counting consecutive LOW readings (``tank_level_switch_position_low_stabilization_count``)
   and publish the resulting ``tank_level_switch_position_stabilized`` boolean flag.

.. sw_req:: Detect and Publish Tank Level Switch Signal Invalidity
   :id: SW_REQ__sensors__tank_level_switch_invalid_flag
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__sensors
   :derived_from: SYS_REQ__sensors__read_aquarium_sensors
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The tank level switch preprocessor shall detect hardware or simulator interface read
   failures and publish the ``tank_level_switch_invalid`` status flag.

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
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
