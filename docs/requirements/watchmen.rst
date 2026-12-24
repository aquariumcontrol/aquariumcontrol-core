============================================
Watchdog & Loop Self-Monitoring Requirements
============================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__watchmen`.

.. sw_req:: Monitor Subsystem Loop Health and Diagnostic Views
   :id: SW_REQ__watchmen__monitor_loop_health
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__watchmen
   :derived_from: SYS_REQ__watchmen__self_monitoring
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   The ``Monitors`` subsystem shall collect and bound diagnostic status views from
   control loops and sensor tasks, validating monitor/watchdog configuration and raising
   stall or error flags when subsystems degrade.

.. sw_req:: Track Mutex Locking Delay Durations
   :id: SW_REQ__watchmen__mutex_access_duration
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__watchmen
   :derived_from: SYS_REQ__watchmen__self_monitoring
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :version: 1

   The ``check_mutex_access_duration`` utility shall measure elapsed mutex wait durations
   against configurable thresholds and raise or clear warning flags with log-flood
   suppression when lock contention occurs.

.. sw_req:: Pet Watchdog
   :id: SW_REQ__watchmen__pet_watchdog
   :reqtype: Operational
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__watchmen
   :derived_from: SYS_REQ__watchmen__pet_hardware_watchdog
   :mitigates: HAZ__controller_hang_relay_stuck
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :version: 1

   The watchdog loop shall write the heartbeat signal to the configured watchdog file path at regular intervals.

.. sw_req:: Trigger Reboot on Stall
   :id: SW_REQ__watchmen__reboot_on_stall
   :reqtype: Operational
   :safety: livestock
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__watchmen
   :derived_from: SYS_REQ__watchmen__reboot_on_stall
   :mitigates: HAZ__controller_hang_relay_stuck
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The watchdog loop shall stop petting the watchdog and execute clean component shutdowns if critical errors or execution stalls are detected, triggering a safe system reboot.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__watchmen__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__watchmen
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
