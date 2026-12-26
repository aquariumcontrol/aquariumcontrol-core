==================
RAM Usage Analysis
==================

This guide describes how to monitor and profile the RAM consumption of
``aquarium_control`` during simulator testing and real-hardware operation on a
Raspberry Pi.

Live Process Monitoring (``top`` and ``htop``)
==============================================

When running the application, start ``top`` and observe the process's RAM
consumption. Memory usage varies depending on the available hardware and
operating system configuration.

.. figure:: images/LinuxTopOutput.png
   :alt: Linux top output showing aquarium_control RAM consumption
   :align: center

   Live RAM consumption monitored with ``top``.

Alternatively, run ``htop -p <PID>`` for a more detailed, per-thread view of
RAM consumption:

.. figure:: images/LinuxHTopOutput.png
   :alt: Linux htop output showing aquarium_control RAM consumption
   :align: center

   Detailed per-process RAM consumption monitored with ``htop -p <PID>``.

Heap Profiling with ``heaptrack``
=================================

For allocation and leak analysis, run a short (< 1 minute) session with
``heaptrack`` enabled:

.. code-block:: bash

   sudo MALLOC_ARENA_MAX="2" heaptrack /usr/local/bin/aquarium_control config/aquarium_control_test_simulator.toml

Inspect the recorded trace using ``heaptrack_print``, which outputs an overview
summary at the end of its terminal output.

Simulator Run (Debug Build)
---------------------------

Example summary from running a debug build against the simulator:

.. code-block:: text

   total runtime: 60.00s.
   calls to allocation functions: 40764 (679/s)
   temporary memory allocations: 29342 (489/s)
   peak heap memory consumption: 92.81MB
   peak RSS (including heaptrack overhead): 80.16MB
   total memory leaked: 263.92KB

Watch for excessive allocation rates or unbounded memory growth.

Real-Hardware Run
-----------------

Repeat the ``heaptrack`` measurement while running against real hardware:

.. code-block:: text

   total runtime: 72.65s.
   bytes allocated in total (ignoring deallocations): 232.92MB (3.21MB/s)
   calls to allocation functions: 17988 (247/s)
   temporary memory allocations: 11873 (163/s)
   peak heap memory consumption: 92.70MB
   peak RSS (including heaptrack overhead): 404.26MB
   total memory leaked: 42.27MB

Memory churn without the simulator is lower because there is no high-frequency
TCP communication with the simulator.
