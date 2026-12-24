=============================================
Relay Manager & Actuator Drivers Requirements
=============================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__relays`.

.. sw_req:: Dispatch Relay Commands and Retry Failed Actuations
   :id: SW_REQ__relays__manager_dispatch_and_retry
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__relays
   :derived_from: SYS_REQ__relays__control_actuators
   :mitigates: HAZ__controller_hang_relay_stuck
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The ``RelayManager`` component shall receive actuation commands (``SwitchOn``,
   ``SwitchOff``, ``Pulse``) from subsystem channels, forward them to the configured
   actuator backend, retry failed actuations up to the configured retry count, and flush
   communication buffers on checksum errors.

.. sw_req:: Actuate Physical Relays via Controllino Serial Protocol
   :id: SW_REQ__relays__actuate_controllino
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__relays
   :derived_from: SYS_REQ__relays__control_actuators
   :mitigates: HAZ__controller_hang_relay_stuck
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The ``ActuateControllino`` driver and ``ControllinoMessage`` codec shall validate
   relay ID configuration, encode checksummed serial frames for ``SwitchOn``,
   ``SwitchOff``, and ``Pulse`` commands, and transmit them over the Controllino serial
   port.

.. sw_req:: Actuate Physical Relays via Raspberry Pi GPIO
   :id: SW_REQ__relays__actuate_gpio
   :reqtype: Functional
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__relays
   :derived_from: SYS_REQ__relays__control_actuators
   :mitigates: HAZ__controller_hang_relay_stuck
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :version: 1

   The ``ActuateGpio`` driver and ``device_relay_logic`` mapper shall translate device
   ``SwitchOn`` and ``SwitchOff`` commands into HIGH/LOW GPIO pin states according to
   each device's Normally-Open or Normally-Closed relay wiring, rejecting unsupported
   commands.

.. sw_req:: Send Periodic Controllino Heartbeat
   :id: SW_REQ__relays__controllino_heartbeat
   :reqtype: Operational
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__relays
   :derived_from: SYS_REQ__relays__controllino_heartbeat
   :mitigates: HAZ__controller_hang_relay_stuck
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   The ``RelayManager`` and ``ActuateControllino`` components shall periodically build
   and transmit a checksummed Controllino heartbeat message (command ``'H'``) at the
   configured ``heartbeat_interval_seconds`` interval, logging any serial transmission
   failure so that a stalled controller or lost connection allows the Controllino
   silence watchdog to return relays to their safe default states.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__relays__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__relays
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
