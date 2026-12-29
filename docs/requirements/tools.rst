=============================================
Local Admin & Commissioning Tool Requirements
=============================================

Level-2 software requirements (``sw_req``) for the on-demand operator binaries in
``aquariumcontrol-core`` (:need:`COMP__core__commissioning`,
:need:`COMP__core__cli_client`, and :need:`COMP__core__user_admin`).

.. sw_req:: Interactive Hardware Commissioning TUI
   :id: SW_REQ__tools__commissioning_tui
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__commissioning
   :derived_from: SYS_REQ__tools__hardware_commissioning
   :verification_method: demonstration
   :tags: needs_impl
   :version: 1

   The ``aquarium_commissioning`` binary shall load the TOML configuration, initialize
   sensor readers and the configured actuator backend (Controllino, GPIO, or simulator),
   and present an interactive terminal UI displaying live sensor values and allowing
   manual relay switching with periodic Controllino heartbeats.

.. sw_req:: Local POSIX IPC Shell Client
   :id: SW_REQ__tools__cli_client
   :reqtype: Operational
   :safety: none
   :security: NO
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__cli_client
   :derived_from: SYS_REQ__tools__shell_client
   :verification_method: demonstration
   :tags: needs_impl
   :version: 1

   The ``aquarium_client`` binary shall parse operator command-line arguments, encode
   them using the shared binary IPC message format, and transmit them to the running
   ``aquarium_control`` daemon via the configured POSIX message queue.

.. sw_req:: MariaDB User Credential Storage and Bcrypt Operations
   :id: SW_REQ__tools__user_management_db
   :reqtype: Functional
   :safety: none
   :security: YES
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__database
   :derived_from: SYS_REQ__tools__user_management
   :verification_method: test
   :tags: needs_impl, needs_utest, needs_itest
   :version: 1

   The ``SqlInterfaceUsers`` library module shall validate usernames and passwords, hash
   passwords using salted bcrypt compatible with PHP ``password_verify``, verify stored
   credentials, and perform list, create (rejecting duplicate usernames), password-update,
   and delete operations on the MariaDB ``users`` table.

.. sw_req:: User Management CLI and Interactive TUI
   :id: SW_REQ__tools__user_management_cli_tui
   :reqtype: Operational
   :safety: none
   :security: YES
   :status: valid
   :repo: aquariumcontrol-core
   :satisfied_by: COMP__core__user_admin
   :derived_from: SYS_REQ__tools__user_management
   :verification_method: test
   :tags: needs_impl, needs_utest
   :version: 1

   The ``aquarium_users`` binary shall load MariaDB connection settings from the TOML
   configuration file (defaulting to the system-wide ``aquarium_control.toml`` path) and
   support both scriptable CLI subcommands (``list``, ``add``, ``passwd``, ``delete``,
   ``verify`` with non-echoing password input) and an interactive ``ratatui`` TUI
   (launched when invoked with no subcommand or ``tui``).
