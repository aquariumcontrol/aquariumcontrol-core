===============================
Database Interface Requirements
===============================

Level-2 software requirements (``sw_req``) for ``aquariumcontrol-core`` subsystem
:need:`COMP__core__database`.

.. sw_req:: Manage SQL Connection Pool
   :id: SW_REQ__database__connection_pool
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__database
   :derived_from: SYS_REQ__database__low_level_interface
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The ``SqlInterface`` component shall establish and manage a MySQL/MariaDB connection
   pool (``SqlInterface::new``, ``get_connection``) and report structured errors when pool
   creation or connection acquisition fails.

.. sw_req:: Validate Database Startup Preconditions
   :id: SW_REQ__database__startup_preconditions
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__database
   :derived_from: SYS_REQ__database__low_level_interface
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   Upon startup, ``SqlInterface`` shall validate database preconditions by verifying the
   active database schema, confirming all required tables exist
   (``check_required_tables_existing``, ``get_database``, ``get_tables``), and checking
   that the server ``wait_timeout`` meets the configured minimum (``check_wait_timeout``).

.. sw_req:: Perform Periodic Database Health Check
   :id: SW_REQ__database__health_check
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__database
   :derived_from: SYS_REQ__database__low_level_interface
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The ``SqlInterface`` component shall support connection liveness verification via
   ``ping_database`` and return a structured error if the connection is lost.

.. sw_req:: Provide Typed SQL Query and Timestamp Helpers
   :id: SW_REQ__database__typed_queries
   :reqtype: Interface
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__database
   :derived_from: SYS_REQ__database__low_level_interface
   :verification_method: integration_test
   :tags: needs_impl, needs_itest
   :version: 1

   The ``SqlInterface`` component shall provide reusable typed query primitives for
   strings, integers, floats, dates, timestamps, and elapsed local durations across all
   subsystems.
