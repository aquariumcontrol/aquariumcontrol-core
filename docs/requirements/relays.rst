=============================================
Relay Manager & Actuator Drivers Requirements
=============================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__relays`.

.. sw_req:: Control Actuators
   :id: SW_REQ__relays__control_actuators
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
   :legacy_id: swreq~relay_control_actuators~1
   :version: 1

   The RelayManager component shall receive state commands (``SwitchOn`` / ``SwitchOff``) from different subsystems and map them to physical Controllino relays or digital GPIO pins.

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
   :legacy_id: swreq~relays_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
