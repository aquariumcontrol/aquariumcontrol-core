=============================================
Local Admin & Commissioning Tool Requirements
=============================================

Level-2 software requirements (``sw_req``) for the on-demand operator binaries in
``aquariumcontrol-core`` (:need:`COMP__core__commissioning` and
:need:`COMP__core__cli_client`). Both tools reuse verified core library modules and are
verified at the binary level by manual ``demonstration`` rather than automated UI/CLI
tests.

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
