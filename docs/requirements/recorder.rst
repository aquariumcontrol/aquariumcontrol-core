==========================================
Data Recorder & IIR Filtering Requirements
==========================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__recorder`.

.. sw_req:: Store Measurement Signals
   :id: SW_REQ__recorder__store_measurements
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__recorder
   :derived_from: SYS_REQ__recorder__record_measurements
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~recorder_store_measurements~1
   :version: 1

   The data logger subsystem shall periodically compile system measurements (temperatures, pH, conductivity, humidity, actuator states) and commit them to the database log tables.

.. sw_req:: Apply IIR Filtering
   :id: SW_REQ__recorder__apply_iir_filter
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__recorder
   :derived_from: SYS_REQ__recorder__iir_filter_readings
   :verification_method: integration_test
   :tags: needs_impl, needs_utest, needs_itest
   :legacy_id: swreq~recorder_apply_iir_filter~1
   :version: 1

   The system shall filter raw sensor inputs using an Infinite Impulse Response (IIR) filter configured with smoothing coefficients to mitigate high-frequency sensor noise.

.. sw_req:: Connect to database
   :id: SW_REQ__recorder__connect_database
   :reqtype: Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__recorder
   :derived_from: SYS_REQ__recorder__record_measurements
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~recorder_connect_database~1
   :version: 1

   The software shall connect to the database and check if the number of rows exceeds the configured limit.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__recorder__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__recorder
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~recorder_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.
