=======================================
Core Application Verification & Testing
=======================================

Component Test Plan for :need:`MOD__core` (``aquariumcontrol-core``). For the
system-wide verification pyramid and hazard verification matrix, see
:doc:`/system/test_plan`.

Scope & Test Levels
===================

``aquariumcontrol-core`` verifies 107 software requirements across 15
components using four complementary verification tiers:

#. **Unit Tests** (``src/``): Colocated with implementation modules; test single
   functions, state machines, parsers, and controllers in complete isolation
   without spawning external tasks, MariaDB connections, or hardware I/O.
#. **Integration Tests** (``tests/``): Eight Cargo integration test targets
   (``database``, ``food``, ``launch``, ``mineral``, ``sensors``, ``thermal``,
   ``watchmen``, ``water``) plus Linux POSIX MQ ``dispatch`` tests verifying
   multi-component collaboration over Tokio MPSC channels, MariaDB test
   databases, RAM-disk files, and PID lock files (gated behind
   ``--features test-utils``).
#. **System Simulation (HIL):** Running the full ``aquarium_control`` daemon
   against ``aquarium_test_server`` over :need:`INT__simulator_tcp` to validate
   startup/shutdown choreography, live telemetry writes, and memory stability.
#. **Coverage & Resource Profiling:** Line coverage measurement
   (:doc:`code_coverage`) and RAM/heap allocation profiling
   (:doc:`ram_usage_analysis`).

Test Methodologies & Tools
==========================

* **Isolated Unit Mocking & Fault Injection:** Trait-based hardware and database
  mocks under ``src/mocks/`` (``MockSqlInterface``, ``MockRelayManager``,
  ``MockI2cInterface``, ``MockDht``, ``MockPeristalticPump``, etc.) enable
  deterministic testing of error paths (DB outages, I2C/CRC errors, stuck float
  switches, negative OEM temperature bytes, out-of-range spikes, log-flood
  suppression).
* **Parallel Process-Isolated Execution:** `cargo-nextest <https://nexte.st/>`_
  is the recommended runner (per-test process isolation prevents global logger
  or static state interference and cuts full suite runtime from >8 min to ~3.5
  min).
* **Static Analysis & Formatting:** ``cargo fmt --all -- --check`` and
  ``cargo clippy --lib --bins -- -D warnings`` across default, ``test-utils``,
  and (on Linux) ``target_hw`` feature combinations, plus crate-wide
  ``#![deny(missing_docs)]``.
* **Traceability Annotation & JUnit Ingestion:** Tests are annotated with
  ``/// [utest->SW_REQ__...]`` and ``/// [itest->SW_REQ__...]`` and
  auto-extracted into :doc:`generated_traces`; JUnit XML from ``cargo nextest``
  can be ingested by ``aquariumcontrol-doc`` for live pass/fail status.
* **Coverage & Profiling Tools:** ``cargo-tarpaulin`` and
  ``cargo +nightly llvm-cov`` for line coverage (:doc:`code_coverage`);
  ``top``, ``htop``, and ``heaptrack`` for RAM/leak profiling
  (:doc:`ram_usage_analysis`); ``tokio-console`` for async task diagnostics
  (:doc:`async_runtime`).

Test Environment & Execution
============================

Full environment prerequisites (MariaDB test databases, RAM-disk paths, test
PID files, dummy watchdog file, and Linux ``/dev/mqueue`` setup on native
Linux, Lima VM, or macOS) are documented in
:doc:`/development/dev_environment`.

.. code-block:: bash

   cd aquariumcontrol-core

   # Fast pure unit tests (no MariaDB or /dev/mqueue required)
   cargo nextest run

   # Full unit + integration suite (recommended)
   cargo nextest run --features test-utils

   # Optional: rustdoc doctests (skipped by nextest)
   cargo test --doc --features test-utils

   # Standard Cargo fallback
   cargo test --features test-utils

To ingest live pass/fail results into ``aquariumcontrol-doc``:

.. code-block:: bash

   cd ../aquariumcontrol-doc
   make strict JUNIT_XML=../aquariumcontrol-core/target/nextest/default/junit.xml

Quality Gates & Known Limitations
=================================

* **Pre-commit gate:** ``.githooks/pre-commit`` enforces ``cargo fmt``,
  ``cargo clippy -D warnings`` across feature flags, and ``cargo test --lib``.
* **Release gate:** ``scripts/prepare_release.sh`` (Linux only; see
  :doc:`developer_guide`) blocks tagging unless all test preconditions, the full
  ``test-utils`` suite, ``tarpaulin``/``llvm-cov`` coverage runs, Sphinx-Needs
  ``make strict``, and ARM64 cross-compilation succeed.
* **Known limitations:**

  * On macOS, Linux-only ``posixmq`` / ``/dev/mqueue`` tests
    (``#[cfg(target_os = "linux")]``) are skipped — use a Lima Ubuntu VM for
    full Linux parity.
  * Physical hardware drivers (``rppal`` GPIO/I2C/SPI, ``/dev/watchdog``
    reboots, real USB serial Controllino) require target Raspberry Pi bench
    verification (:doc:`/operations/commissioning`).
  * Interactive/thin binaries (``src/bin/aquarium_commissioning.rs``,
    ``src/bin/aquarium_client.rs``, ``src/bin/aquarium_test_server.rs``) are
    verified via manual commissioning and simulator runs rather than unit line
    coverage.

Traceable Test Cases
====================

All auto-extracted Rust unit and integration tests are indexed in
:doc:`generated_traces`.

Summary Counts
--------------

* **Unit tests** (``TC__core_utest__*``): :need_count:`type == 'test_case' and repo == 'aquariumcontrol-core' and test_level == 'unit'`
* **Integration tests** (``TC__core_itest__*``): :need_count:`type == 'test_case' and repo == 'aquariumcontrol-core' and test_level == 'integration'`
* **Manual bench tests** (``TC__core_manual__*``): :need_count:`type == 'test_case' and repo == 'aquariumcontrol-core' and test_level == 'manual'`

Manual Hardware Bench Verification
----------------------------------

.. test_case:: Manual Bench Test — Commissioning TUI Sensor & Relay Verification
   :id: TC__core_manual__commissioning_tui
   :repo: aquariumcontrol-core
   :test_level: manual
   :framework: manual
   :name: manual_commissioning_tui
   :result: not_run
   :fully_verifies: SW_REQ__tools__commissioning_tui
   :tags: core_manual
   :version: 1

   With ``aquarium_control.service`` stopped and live pumps/heater disconnected
   or supervised on the bench, launch ``sudo aquarium_commissioning`` using the
   target TOML configuration (see :doc:`/operations/commissioning`). Verify
   live Atlas Scientific, DS18B20, DHT22, and float-switch readouts update in
   the TUI, toggle individual relays and confirm physical actuation and safe
   reset, then quit cleanly and confirm all relays return to their safe state.

Auto-Extracted Integration Test Cases
-------------------------------------

.. needtable::
   :filter: type == 'test_case' and repo == 'aquariumcontrol-core' and test_level == 'integration'
   :columns: id; title; file; result; fully_verifies
   :style: table
