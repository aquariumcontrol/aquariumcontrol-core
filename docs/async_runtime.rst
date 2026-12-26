=========================================
Asynchronous Runtime Architecture (Tokio)
=========================================

.. note::
   For the structured component-level task topology diagram and interface
   architecture, see :need:`COMP_ARC__core__tokio_task_topology` in
   :doc:`architecture`.

Overview
--------

The Aquarium Control application uses a hybrid execution model to balance
responsiveness, low latency, and hardware constraints. It uses the Tokio
asynchronous runtime for coordinating sensor logging, network communication,
safety interlocks, and scheduling. Concurrently, it spawns dedicated native
operating system threads for operations requiring strict timing or blocking I/O
(such as direct GPIO sensor reading).

Task and Thread Inventory
-------------------------

The table below lists all tasks and threads running in the application:

.. list-table::
   :header-rows: 1
   :widths: 22 48 16 14

   * - Name
     - Description
     - Type
     - Uses ``block_on``
   * - Main Thread
     - Bootstraps the application, reads configuration, establishes database pools, builds the Tokio runtime, and blocks on the execution of all tasks.
     - OS Thread
     - Yes (``rt.block_on``)
   * - ``TcpCommunication``
     - Mock simulator thread that handles TCP connections and commands from the GUI simulator. Runs only when ``use_simulator`` is active.
     - OS Thread
     - No
   * - ``Dht``
     - Direct driver reader thread for the DHT22 ambient temperature and humidity sensor. Handled as an OS thread to prevent blocking the async runtime.
     - OS Thread
     - No
   * - ``i2c_interface``
     - Serializes I2C bus write/read transactions for Atlas Scientific probes. Spawned only when ``use_simulator`` is ``false``.
     - Async Task
     - No
   * - ``signal_handler``
     - Captures shutdown signals (``SIGINT``, ``SIGTERM``) and coordinates the graceful, phase-based shutdown of all sub-components.
     - Async Task
     - No
   * - ``schedule_check``
     - Performs regular database checks against the active schedule table to ensure operations are authorized based on the current time.
     - Async Task
     - No
   * - ``sensor_manager``
     - Coordinates, aggregates, and caches values read from individual sensor tasks (DS18B20, DHT22, Atlas Scientific).
     - Async Task
     - No
   * - ``atlas_scientific``
     - Acquires and range-validates water temperature, pH, and conductivity readings via OEM or EZO drivers, and reports out-of-range states to ``monitors``. Spawned only when ``use_simulator`` is ``false``.
     - Async Task
     - No
   * - ``relay_manager``
     - Central actuator gateway that dispatches ``SwitchOn``/``SwitchOff`` commands to the Controllino (USB serial), direct Raspberry Pi GPIO, or the TCP simulator, and sends periodic Controllino heartbeats.
     - Async Task
     - No
   * - ``data_logger``
     - Periodically logs sensor measurements, IIR-filtered values, tank-level switch state, temperature gradient, and thermal/refill controller statuses to MariaDB and the telemetry RAM-disk.
     - Async Task
     - No
   * - ``temperature_gradient``
     - Computes the rolling water-temperature rate of change and publishes it to a shared mutex consumed by ``heating`` and ``ventilation`` for actuator-effectiveness monitoring.
     - Async Task
     - No
   * - ``heating``
     - Orchestrates the heating loop, using hysteresis and sawtooth PWM controls to actuate the aquarium heater.
     - Async Task
     - No
   * - ``ventilation``
     - Controls the surface cooling fan loop, maintaining temperature thresholds.
     - Async Task
     - No
   * - ``monitors``
     - Collects, deduplicates, and stores bounded rolling histories of state snapshots (``RefillMonitorView``, ``AtlasScientificMonitorView``) received from ``refill`` and ``atlas_scientific``.
     - Async Task
     - No
   * - ``refill``
     - Drives the fresh water top-off system, managing level switch states and pump runs with safety timers.
     - Async Task
     - No
   * - ``feed``
     - Monitors the feeding schedule and actuates the automatic feeder.
     - Async Task
     - No
   * - ``balling``
     - Oversees peristaltic mineral pumps to dose minerals into the aquarium according to schedule.
     - Async Task
     - No
   * - ``tank_level_switch``
     - Periodically reads the state of physical water level floats or simulator ports.
     - Async Task
     - No
   * - ``watchdog``
     - Writes periodic heartbeats (``1``) to the Linux hardware watchdog (``/dev/watchdog``) and sends the deactivation sequence (``V``) on clean shutdown.
     - Async Task
     - No
   * - ``ds18b20``
     - Periodically queries 1-Wire DS18B20 digital thermometers via Linux ``sysfs`` for both water and ambient temperature.
     - Async Task
     - No
   * - ``messaging``
     - Receives external control commands via POSIX message queues (or a stub receiver on non-Linux platforms such as macOS).
     - Async Task
     - No

Tokio Runtime Configuration
---------------------------

The Tokio runtime is explicitly built at startup with a constrained
configuration:

.. code-block:: rust

   let rt = tokio::runtime::Builder::new_multi_thread()
       .worker_threads(1)
       .max_blocking_threads(4)
       .enable_all()
       .build();

Why This Configuration Is Chosen
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

#. ``worker_threads(1)``: The application runs on a Raspberry Pi. Limiting the
   event loop scheduler to one worker thread minimizes CPU context-switching
   overhead and prevents resource exhaustion.
#. ``max_blocking_threads(4)``: Restricting the blocking thread pool prevents
   the runtime from spawning too many concurrent threads when database pings,
   file operations, or synchronous calculations are invoked (via
   ``tokio::task::spawn_blocking`` or ``tokio::task::block_in_place``).

Developer Diagnostics with Tokio Console
----------------------------------------

For runtime inspection, task profiling, and detecting deadlocks or starvation,
you can run the application with Tokio Console integration.

Prerequisites & Compilation
^^^^^^^^^^^^^^^^^^^^^^^^^^^

Tokio Console requires unstable Tokio tracing instrumentation:

#. Build with the ``debug_tokio`` feature flag (which initializes
   ``console-subscriber`` in ``run.rs``) and the ``tokio_unstable`` compiler
   flag:

   .. code-block:: bash

      RUSTFLAGS="--cfg tokio_unstable" cargo build --features "debug_tokio"

#. The ``tokio_unstable`` compiler flag ensures that Tokio exposes internal
   tracing endpoints (including task builder names).

Installing the Terminal Console
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

Install the ``tokio-console`` CLI client on your development machine
(macOS/Linux) via Cargo:

.. code-block:: bash

   cargo install --locked tokio-console

Running and Reading
^^^^^^^^^^^^^^^^^^^

#. Launch the compiled ``aquarium_control`` application.
#. Open a separate terminal window and run ``tokio-console``.

This presents a live dashboard of running tasks showing busy poll times, total
lifetime, and idle periods.

.. figure:: images/Tokio-console.png
   :alt: Screenshot of tokio-console during execution of the main application.
   :width: 100%
   :align: center

   Screenshot of ``tokio-console`` during execution of the main application.

Interpreting Task Size Warnings
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

When inspecting the application with ``tokio-console``, you may see warnings
that tasks such as ``signal_handler``, ``relay_manager``, ``data_logger``, or
``heating`` are 1024 bytes or larger:

* These warnings can be safely ignored.
* The size refers to the footprint of the compiler-generated ``Future`` state
  machine. In debug builds, these are larger due to lack of optimization.
* Because these tasks are long-lived workers spawned once at startup and run
  until shutdown, they are allocated on the heap only once. A 1–2 KiB heap
  footprint has zero impact on application performance, fragmentation, or
  memory leaks.
