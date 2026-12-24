==========================================
TCP Hardware Simulator Client Requirements
==========================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__simulator`.

.. sw_req:: Request Simulated Sensor Signals over TCP
   :id: SW_REQ__simulator__tcp_sensor_client
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__simulator
   :derived_from: SYS_REQ__simulator__virtual_sensor_readings
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The TCP communication client shall connect to the external test server, request
   simulated sensor signal values (``WaterTemperature``, ``pH``, ``Conductivity``,
   ``AmbientTemperature``, ``AmbientHumidity``, ``TankLevelSwitchPosition``,
   ``TankLevelSwitchInvalid``), and return parsed values to requesting sensor modules.

.. sw_req:: Simulate Virtual Aquarium Environment Models
   :id: SW_REQ__simulator__environment_model
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__simulator
   :derived_from: SYS_REQ__simulator__virtual_sensor_readings
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The ``aquarium_test_server`` simulation models shall compute virtual aquarium physical
   state over time, including tank/sump water volume and level, evaporation, heat flows,
   water and ambient temperatures, light intensity, pH, and conductivity.

.. sw_req:: Set Simulated Relay Actuator States
   :id: SW_REQ__simulator__relay_actuation
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__simulator
   :derived_from: SYS_REQ__simulator__virtual_actuator_commands
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The TCP communication component shall transmit relay actuation commands (``SetRelay``, ``UnsetRelay``) to the external TCP simulator to switch simulated relays ON or OFF.
