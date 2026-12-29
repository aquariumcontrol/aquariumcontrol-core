============================
Rust API Reference (rustdoc)
============================

Native `rustdoc` API documentation for ``aquariumcontrol-core`` is generated via
``cargo doc --no-deps --document-private-items`` and bundled into the Sphinx
HTML output by ``scripts/sync_rustdoc.py`` (preserving trait implementations,
source-code views, client-side symbol search, and ``aquamarine`` Mermaid
diagrams).

Bundled Crates & Binaries
=========================

.. list-table::
   :header-rows: 1
   :widths: 32 68

   * - Target
     - Description
   * - `aquarium_control <../../rustdoc/aquarium_control/index.html>`_
     - Main library crate and control daemon (``src/lib.rs``, ``src/main.rs``) —
       all subsystems, traits, Tokio tasks, and internal modules.
   * - `aquarium_client <../../rustdoc/aquarium_client/index.html>`_
     - Local CLI IPC client (``src/bin/aquarium_client.rs``) for sending POSIX
       message queue commands to the running daemon.
   * - `aquarium_commissioning <../../rustdoc/aquarium_commissioning/index.html>`_
     - Interactive terminal TUI (``src/bin/aquarium_commissioning.rs``) for
       low-level sensor inspection and manual relay checkout.
   * - `aquarium_users <../../rustdoc/aquarium_users/index.html>`_
     - Dual-mode CLI and ``ratatui`` TUI (``src/bin/aquarium_users.rs``) for
       managing REST API user accounts and bcrypt credentials in MariaDB.
   * - `aquarium_test_server <../../rustdoc/aquarium_test_server/index.html>`_
     - TCP hardware simulator server (``src/bin/aquarium_test_server.rs``) for
       virtual sensor injection and actuator verification.

Rebuilding Locally
==================

``make html`` and ``make strict`` in ``aquariumcontrol-doc`` build and bundle
rustdoc automatically when ``cargo`` is installed:

.. code-block:: bash

   cd aquariumcontrol-doc
   make rustdoc            # Rebuild & bundle rustdoc only
   make html BUILD_RUSTDOC=0   # Fast Sphinx rebuild reusing existing target/doc/
