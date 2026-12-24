===================================
IPC Message Dispatcher Requirements
===================================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__dispatch`.

.. sw_req:: Process POSIX Queue Messages
   :id: SW_REQ__dispatch__process_posix_messages
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__dispatch
   :derived_from: SYS_REQ__dispatch__receive_posix_messages
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :legacy_id: swreq~dispatch_process_posix_messages~1
   :version: 1

   The messaging module shall read incoming POSIX messages from the operating system message queue and route commands to target subsystems (refill, heater, feeder) using internal channel dispatchers.

.. sw_req:: Log Flood Protection
   :id: SW_REQ__dispatch__log_flood_protection
   :reqtype: Non-Functional
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__dispatch
   :derived_from: SYS_REQ__general__avoid_log_flooding
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~dispatch_log_flood_protection~1
   :version: 1

   The controller shall use log suppression flags to record warnings and errors and inhibit repeated identical logging.

.. sw_req:: IPC Message Binary Encoding and Decoding
   :id: SW_REQ__dispatch__ipc_message_encoding
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__dispatch
   :derived_from: SYS_REQ__dispatch__receive_posix_messages
   :verification_method: unit_test
   :tags: needs_impl, needs_utest
   :legacy_id: swreq~dispatch_ipc_message_encoding~1
   :version: 1

   The messaging module shall provide binary serialization (``to_bytes``) and deserialization (``from_bytes``) routines for POSIX IPC message payloads, converting between structured ``Message`` fields and fixed-length byte buffers.
