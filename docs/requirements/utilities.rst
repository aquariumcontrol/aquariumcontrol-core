===============================================
Platform Utilities & Configuration Requirements
===============================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__utilities`.

.. sw_req:: Process OS Shutdown Signals
   :id: SW_REQ__utilities__process_signals
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__utilities
   :derived_from: SYS_REQ__utilities__process_os_signals
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~utilities_process_signals~1
   :version: 1

   The signal handler shall capture operating system terminal signals (like SIGINT, SIGTERM, SIGABRT) and coordinate clean, sequential shutdown sequences across all running loops.

.. sw_req:: Parse TOML Configuration
   :id: SW_REQ__utilities__parse_toml_config
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__utilities
   :derived_from: SYS_REQ__utilities__read_configuration
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~utilities_parse_toml_config~1
   :version: 1

   The application shall parse configuration parameters from a local TOML configuration file on startup to initialize device parameters and pins.

.. sw_req:: Check Database Version Compatibility
   :id: SW_REQ__utilities__check_version_compatibility
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__utilities
   :derived_from: SYS_REQ__utilities__verify_version_compatibility
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~utilities_check_version_compatibility~1
   :version: 1

   The application shall compare its compiled version information and hash against the database logging table schema on boot to prevent schema mismatches.

.. sw_req:: Write PID File
   :id: SW_REQ__utilities__write_pid_file
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__utilities
   :derived_from: SYS_REQ__utilities__publish_pid_file
   :verification_method: integration_test
   :tags: needs_impl, needs_itest, needs_utest
   :legacy_id: swreq~utilities_write_pid_file~1
   :version: 1

   The application shall write its active process ID (PID) to a local file on startup, preventing duplicate instances from initiating.
   Before writing the PID, the application shall check if the file contains only a zero as content.
   Otherwise, the application shall abort the startup.
