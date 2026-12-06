### [database] Low-Level SQL Communication Interface
`swreq~database_low_level_interface~1`

The `SqlInterface` component shall provide the shared low-level SQL database communication layer used across all control subsystems:
- Establish and manage a MySQL/MariaDB connection pool (`SqlInterface::new`, `get_connection`) with clear error reporting on pool or connection failures.
- Validate database preconditions on startup, including required table existence (`check_required_tables_existing`, `get_database`, `get_tables`) and minimum server `wait_timeout` configuration (`check_wait_timeout`).
- Support periodic connection health checks (`ping_database`) and table maintenance helpers.
- Provide reusable typed query and date/timestamp retrieval primitives (`get_single_string_from_database`, `get_string_array_from_database`, `get_multiple_strings_from_database`, `get_single_integer_from_database`, `get_single_float_from_database`, `get_timestamp`, `get_optional_timestamp`, `get_current_timestamp`, `get_date`, `get_current_date`, `get_tomorrow_date`, `get_duration_from_naive_timestamp_to_local_now`).

Covers:

* sysreq~database1~1
Needs: impl, itest
