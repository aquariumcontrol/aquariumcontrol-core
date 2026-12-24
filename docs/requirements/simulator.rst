==========================================
TCP Hardware Simulator Client Requirements
==========================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__simulator`.

.. sw_req:: Request Simulated Sensor Signals
   :id: SW_REQ__simulator__sensor_signals
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__simulator
   :derived_from: SYS_REQ__simulator__virtual_sensor_readings
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~simulator_sensor_signals~1
   :version: 1

   The TCP communication component shall connect to an external TCP simulator and request simulated sensor signal values (``WaterTemperature``, ``pH``, ``Conductivity``, ``AmbientTemperature``, ``AmbientHumidity``, ``TankLevelSwitchPosition``, ``TankLevelSwitchInvalid``) over TCP, returning parsed floating-point values to requesting sensor modules (``SensorManager``, ``TankLevelSwitch``).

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
   :legacy_id: swreq~simulator_relay_actuation~1
   :version: 1

   The TCP communication component shall transmit relay actuation commands (``SetRelay``, ``UnsetRelay``) to the external TCP simulator to switch simulated relays ON or OFF.
