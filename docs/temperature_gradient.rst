================================
Temperature Gradient Calculation
================================

.. note::
   For the structured component specification and requirements of the thermal
   subsystem, see :doc:`components` and :doc:`requirements/thermal`.

The **Temperature Gradient Calculation** module in the Aquarium Control system
determines the rate of change of the water temperature over time. By
calculating the slope (gradient) of the temperature curve, the system can
identify trends — such as heating up, cooling down, or stable conditions — more
reliably than by looking at instantaneous values alone.

Overview
--------

The primary purpose of this module is to provide a reliable trend indicator for
the thermal control logic. It helps in:

* **Verifying Actuator Effectiveness:** Confirming that the heater is actually
  raising the temperature or that the surface ventilation is cooling it down.
* **Anomaly Detection:** Identifying rapid temperature spikes or drops that
  might indicate sensor failure or equipment malfunction.
* **Predictive Control:** Allowing control loops to react to the *direction* of
  the temperature change (providing a basis for PID control to reduce
  overshoot — not currently planned for implementation).

Algorithm
---------

The module employs a **Least Squares Linear Regression** algorithm on a sliding
window of historical data points to calculate the gradient, smoothing out
sensor noise and quantization errors.

Process
^^^^^^^

#. **Sampling:** The module triggers a measurement update at the configured
   ``sampling_interval``.
#. **Data Acquisition:** It reads the current water temperature from the
   central ``SensorManager`` and captures the current timestamp.
#. **Storage:** The data point :math:`(t, T_{Water})` is pushed into a
   First-In-First-Out (FIFO) sliding-window buffer.
#. **Window Management:** If the buffer exceeds the configured ``sample_size``,
   the oldest data point is removed.
#. **Calculation:** Once the buffer is full, the gradient :math:`m` is
   calculated using:

   .. math::

      m = \frac{N \sum (t \cdot T_{Water}) - \sum t \sum T_{Water}}{N \sum t^2 - (\sum t)^2}

   where:

   * :math:`N` is the number of samples,
   * :math:`t` is the elapsed time in seconds (normalized relative to the oldest
     sample to preserve floating-point precision),
   * :math:`T_{Water}` is the water temperature in degrees Celsius.

#. **Output:** The resulting slope :math:`m` (in °C/s) is written to a shared
   mutex (``Arc<Mutex<f64>>``).

Configuration
-------------

The behavior of the gradient calculation is defined in the application's TOML
configuration file (typically ``/etc/aquarium_control/aquarium_control.toml``)
under the ``[temperature_gradient]`` section.

.. list-table::
   :header-rows: 1
   :widths: 22 12 46 20

   * - Parameter
     - Type
     - Description
     - Constraints
   * - ``active``
     - Boolean
     - Master switch to enable or disable the calculation logic.
     - ``true`` / ``false``
   * - ``execute``
     - Boolean
     - Determines whether the task is spawned (primarily for testing).
     - ``true`` / ``false``
   * - ``sampling_interval``
     - Integer
     - Time duration (in seconds) between two consecutive temperature samples.
     - Must be > 0
   * - ``sample_size``
     - Integer
     - Number of historical data points kept in the sliding window for regression.
     - Must be between 2 and 100

Example Configuration
^^^^^^^^^^^^^^^^^^^^^

.. code-block:: toml

   [temperature_gradient]
   active = true
   execute = true
   sampling_interval = 10   # Take a sample every 10 seconds
   sample_size = 20         # Calculate trend based on the last 20 samples (200 seconds window)

Architecture and Integration
----------------------------

The Temperature Gradient module runs as a dedicated asynchronous Tokio task
concurrently with the other control components (see :doc:`async_runtime`).

Dependencies
^^^^^^^^^^^^

* **Input:** Reads ``water_temperature`` from the shared
  ``SensorManagerSignals`` mutex populated by ``SensorManager``.
* **Output:** Writes the calculated gradient (``f64``) to a shared
  ``Arc<Mutex<f64>>``, which is consumed by ``Heating``, ``Ventilation``, and
  ``DataLogger``.
* **Lifecycle:** Managed by ``SignalHandler``, listening for ``Quit`` and
  ``Terminate`` commands over a dedicated MPSC channel to ensure graceful
  shutdown.

Task Communication
^^^^^^^^^^^^^^^^^^

The module uses Rust ``mpsc`` (multi-producer, single-consumer) channels for
lifecycle control signals and ``Arc<Mutex<...>>`` for shared data exchange.

.. graphviz::
   :caption: Data and lifecycle communication of the TemperatureGradient task.
   :align: center

   digraph temperature_gradient_comm {
       rankdir=LR;
       splines=true;
       nodesep=0.45;
       ranksep=0.75;
       fontname="Helvetica";
       node [shape=box, style="rounded,filled", fontname="Helvetica", fontsize=10, margin="0.14,0.08"];
       edge [fontname="Helvetica", fontsize=9, color="#4A5568", arrowsize=0.8];

       sensor_mgr [
           label="SensorManager\n(SensorManagerSignals)",
           fillcolor="#F0FDF4",
           color="#16A34A"
       ];
       sig_handler [
           label="SignalHandler",
           fillcolor="#FEF3C7",
           color="#D97706"
       ];
       temp_grad [
           label="TemperatureGradient",
           fillcolor="#DBEAFE",
           color="#2563EB",
           penwidth=1.8
       ];
       shared_state [
           label="Shared State\nArc<Mutex<f64>>",
           shape=cylinder,
           fillcolor="#EEF2FF",
           color="#4F46E5"
       ];
       consumers [
           label="Consumers\nHeating / Ventilation / DataLogger",
           fillcolor="#F8FAFC",
           color="#475569"
       ];

       sensor_mgr -> temp_grad [label="Reads water_temperature", style=dashed, color="#16A34A"];
       temp_grad -> shared_state [label="Updates gradient (f64)", color="#2563EB"];
       shared_state -> consumers [label="Reads gradient", style=dashed, color="#4F46E5"];
       sig_handler -> temp_grad [label="Quit / Terminate", color="#D97706"];
       temp_grad -> sig_handler [label="Acknowledge", color="#D97706"];
   }

Error Handling
--------------

The module defines specific error variants in ``TemperatureGradientError`` to
handle configuration failures at initialization:

* ``InvalidSamplingInterval``: Raised if ``sampling_interval`` is set to ``0``.
* ``InvalidSampleSize``: Raised if ``sample_size`` is outside the allowed range
  (``2``–``100``).

During runtime, the module includes log-flood protection: if it fails to
acquire a lock on either the sensor data mutex or the output gradient mutex, it
logs the error once and inhibits further identical log entries until a lock
succeeds again.
