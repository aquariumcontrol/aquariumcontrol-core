================================
Core Application Developer Guide
================================

This guide covers the development workflow, test strategy, internal support
utilities, and automated release procedure of ``aquariumcontrol-core``.

For system features, component specifications, architecture views, and
environment setup, see:

* :doc:`/system/features` — system-level feature catalog (``feat``)
* :doc:`components` — module and component inventory (``comp``)
* :doc:`architecture` — Tokio task topology, startup sequence, refill state
  machine, and Atlas Scientific driver architecture (``comp_arc``)
* :doc:`async_runtime` — complete task/thread inventory and ``tokio-console``
  diagnostics
* :doc:`temperature_gradient` — sliding-window linear regression design
* :doc:`requirements/index` — software requirements (``sw_req``)
* :doc:`rustdoc` — bundled Rust API documentation (``cargo doc``)
* :doc:`/development/dev_environment` — local Linux/macOS/Lima setup and test
  execution
* :doc:`/operations/debian_linux` — Raspberry Pi production installation and
  local RAM-disk builds

Supporting Internal Components
------------------------------

Monitors
^^^^^^^^

The ``Monitors`` async task (``src/watchmen/monitors.rs``) aggregates and stores
bounded rolling histories of diagnostic snapshots received over MPSC channels:

* Receives ``RefillMonitorView`` snapshots from ``refill`` and
  ``AtlasScientificMonitorView`` snapshots from ``atlas_scientific``.
* Deduplicates consecutive identical samples and bounds history length to avoid
  unbounded memory growth.
* Responds to graceful shutdown signals from ``SignalHandler``.

Commissioning Binary
^^^^^^^^^^^^^^^^^^^^

For interactive hardware verification during initial setup, a separate binary is
provided at ``src/bin/aquarium_commissioning.rs`` — see
:doc:`/operations/commissioning` for operator usage instructions.

User Management Binary (``aquarium_users``)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

For managing REST API user accounts in MariaDB (salted bcrypt hashes in the
``users`` table), a dual-mode CLI/TUI binary is provided at
``src/bin/aquarium_users.rs`` — see :doc:`/operations/user_management` for the
full operator guide and TUI screenshots (reads ``[sql_interface]`` from
``/etc/aquarium_control/aquarium_control.toml`` by default, overridable via
``--config``):

.. code-block:: bash

   # Interactive ratatui TUI (default when run with no subcommand)
   aquarium_users
   aquarium_users --config config/aquarium_control.toml tui

   # Scriptable CLI subcommands (prompts securely without echo, or --password-stdin)
   aquarium_users list
   aquarium_users add alice
   aquarium_users passwd alice
   aquarium_users verify alice
   aquarium_users delete alice --yes

Development Workflow
--------------------

Pre-Commit Hooks
^^^^^^^^^^^^^^^^

Install the repository Git hooks once after cloning:

.. code-block:: bash

   git config core.hooksPath .githooks

The ``.githooks/pre-commit`` hook performs:

* ``git diff --cached --check`` — catches stray merge markers and broken
  whitespace on staged files.
* Smart skip — skips Cargo checks when no ``*.rs``, ``Cargo.toml``, or
  ``Cargo.lock`` files are staged.
* ``cargo fmt --all -- --check`` — checks formatting without modifying staged
  files.
* ``cargo clippy --lib --bins -- -D warnings`` — checks default features,
  ``--features test-utils``, and (on Linux) ``--features target_hw``.
* ``cargo test --lib --quiet`` — runs all pure unit tests (no MariaDB or
  ``/dev/mqueue`` required).

Bypass hooks only when intentionally needed using ``git commit --no-verify``.

Test Strategy & Verification
^^^^^^^^^^^^^^^^^^^^^^^^^^^^

The full Component Test Plan — covering unit/integration tiers, mocking and
fault-injection methodologies, ``cargo nextest`` / ``cargo test`` execution,
quality gates, and traceable test tables — lives in :doc:`verification` (with
environment prerequisites in :doc:`/development/dev_environment`).

For dedicated coverage and memory profiling guides, see:

* :doc:`code_coverage`
* :doc:`ram_usage_analysis`

Release Procedure
-----------------

Releases of ``aquariumcontrol-core`` are prepared in a **Linux** environment
(e.g., Lima Ubuntu VM) using ``scripts/prepare_release.sh``.

Preconditions
^^^^^^^^^^^^^

#. **Environment and toolchains:** Set up the Linux development environment and
   test preconditions (RAM-disk files in ``/var/local/aquarium-ctrl``, test PID
   files in ``/var/local``, log files in ``/var/log``, and POSIX message queues
   ``4UXp``–``9UXp`` in ``/dev/mqueue``) as described in
   :doc:`/development/dev_environment`.
#. **Test, coverage & cross-compilation tools:** Install ``cargo-nextest``,
   ``cargo-tarpaulin``, ``cargo-llvm-cov``, and the ``nightly`` toolchain with
   ``llvm-tools-preview`` (see :doc:`code_coverage`), plus the Raspberry Pi
   target, ``cargo-zigbuild``, and the ``zig`` compiler itself (required on
   ``PATH`` by ``cargo-zigbuild`` to link against Raspberry Pi OS Bullseye's
   ``glibc 2.31``):

   .. code-block:: bash

      rustup target add aarch64-unknown-linux-gnu
      cargo install --locked cargo-nextest cargo-zigbuild
      sudo snap install zig --classic --beta
      zig version

   *(If ``snap`` is unavailable, download the matching ``zig`` archive from
   https://ziglang.org/download/ and place ``zig`` on ``PATH``.)*

#. **Version bump & clean Git state:** Update the package version in
   ``Cargo.toml`` (valid SemVer), refresh ``Cargo.lock``, commit the changes on
   a clean working tree, and ensure tag ``v<version>`` does not already exist.

Automated Steps (``scripts/prepare_release.sh``)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

The script runs with ``set -euo pipefail`` and aborts on the first failure.
After pre-flight checks (Linux OS, SemVer validation, toolchains, clean Git
tree, tag availability), it executes eight steps:

#. **Test preconditions check:** Verifies existence, permissions, and expected
   negative test contents of RAM-disk files (parsed from
   ``config/aquarium_control_test_generic.toml``), PID files, log files, and
   POSIX message queues.
#. **Full test suite (``cargo nextest``):** Runs
   ``cargo nextest run --features test-utils``, automatically exporting JUnit
   XML to ``target/nextest/default/junit.xml`` (configured in
   ``.config/nextest.toml``).
#. **Tarpaulin coverage:** Generates an HTML report at
   ``tests/reports/tarpaulin/<version>/<YYYYMMDD>_linux_tarpaulin-report.html``
   and extracts the line coverage percentage.
#. **LLVM coverage:** Runs ``cargo +nightly llvm-cov``, stores HTML and
   ``summary.txt`` reports under
   ``tests/reports/llvm-cov/<version>/<YYYYMMDD>_linux/``, and extracts the
   total line coverage percentage.
#. **Record version-linked test results:** Runs
   ``aquariumcontrol-doc/scripts/record_test_results.py --repo core --snapshot``
   with the JUnit XML and extracted Tarpaulin/LLVM coverage percentages,
   updating ``docs/test_results/latest.json`` and creating the versioned
   snapshot ``docs/test_results/v<version>.json``.
#. **Sphinx-Needs traceability validation:** Runs ``make strict`` in
   ``aquariumcontrol-doc`` (ingesting the freshly recorded ``v<version>`` test
   results) and archives the traceability report and ``needs.json`` under
   ``tests/reports/requirements/<version>/``.
#. **Raspberry Pi 4 release cross-compilation:** Builds the release binaries
   (including ``aquarium_control`` and ``aquarium_client``) for
   ``aarch64-unknown-linux-gnu.2.31`` (matching Debian 11 / Raspberry Pi OS
   Bullseye ``glibc 2.31`` and forward-compatible with Bookworm/Trixie) via
   ``cargo zigbuild`` with ``--features "target_hw controllino_hw"``.
#. **Commit test results & create annotated Git tag:** Commits
   ``docs/test_results/`` (if changed, leaving ``code_commit`` unchanged so
   recorded results remain fresh) and creates
   ``git tag -a v<version> -m "Release v<version>"``.

Usage
^^^^^

.. code-block:: bash

   # Dry-run: pre-flight and Step 1 checks only; prints planned Steps 2–8
   ./scripts/prepare_release.sh --dry-run

   # Standard release run (after committing the Cargo.toml version bump)
   ./scripts/prepare_release.sh

   # Override builder or target triple if needed
   ./scripts/prepare_release.sh --builder cross --target aarch64-unknown-linux-gnu

Script Options
^^^^^^^^^^^^^^

.. list-table::
   :header-rows: 1
   :widths: 28 24 48

   * - Option
     - Default
     - Description
   * - ``--target <triple>``
     - ``aarch64-unknown-linux-gnu.2.31``
     - Rust target triple and ``glibc`` suffix (defined via ``RPI_TARGET`` in
       ``scripts/prepare_release.sh``). The trailing ``.2.31`` pins linking to
       ``glibc 2.31`` (Debian 11 / Raspberry Pi OS Bullseye) via
       ``cargo-zigbuild``; override with ``--target`` to match a different
       target OS (check ``ldd --version`` and ``uname -m`` on the Pi, e.g.,
       ``.2.36`` for Bookworm or ``armv7-unknown-linux-gnueabihf.2.31`` for
       32-bit Bullseye).
   * - ``--builder <tool>``
     - ``zigbuild``
     - Build tool for Step 7: ``cargo``, ``cross``, or ``zigbuild``
   * - ``--release-features <list>``
     - ``target_hw controllino_hw``
     - Cargo features enabled for the Raspberry Pi 4 release build
   * - ``--tarpaulin-timeout <sec>``
     - ``6000``
     - Per-test timeout in seconds passed to ``cargo tarpaulin``
   * - ``--llvm-cov-toolchain <name>``
     - ``nightly``
     - Rustup toolchain used for ``cargo llvm-cov``
   * - ``--llvm-cov-ignore-regex <re>``
     - Boilerplate/mock regex
     - Filename regex excluded from ``llvm-cov`` reports
   * - ``--doc-dir <path>``
     - ``../aquariumcontrol-doc``
     - Path to ``aquariumcontrol-doc`` checkout for Steps 5–6
   * - ``--allow-dirty``
     - off
     - Allow uncommitted tracked changes before tagging
   * - ``--dry-run``
     - off
     - Run pre-flight and Step 1 checks only; print planned Steps 2–8
   * - ``-h``, ``--help``
     - —
     - Display usage information

Post-Release Steps
^^^^^^^^^^^^^^^^^^

#. Push the updated branch (including the committed ``docs/test_results/``
   records) and the annotated tag:

   .. code-block:: bash

      git push origin main
      git push origin v<version>

#. *(Optional)* Archive coverage/traceability reports under ``tests/reports/``
   if retained outside the default ``.gitignore`` rules.
#. Deploy the release binary (or build directly on the Raspberry Pi using a
   temporary RAM-disk as documented in :doc:`/operations/debian_linux`) and
   register the new binary version hash in MariaDB (see
   :doc:`/operations/sql_database`).
