==============================
Core Application Code Coverage
==============================

This page describes how to measure and compare line coverage for the Rust core
application (:doc:`developer_guide`) using ``cargo-tarpaulin`` and
``cargo-llvm-cov``.

Prerequisites
=============

Coverage measurement requires a Linux environment (native Raspberry Pi OS or
Lima Ubuntu VM) with the following tools installed:

.. code-block:: bash

   cargo install cargo-tarpaulin
   cargo install cargo-llvm-cov
   rustup toolchain install nightly
   rustup component add llvm-tools-preview --toolchain nightly

Measuring Coverage with ``tarpaulin``
=====================================

Run ``cargo-tarpaulin`` with the ``test-utils`` feature enabled to generate an
HTML report:

.. code-block:: bash

   cargo tarpaulin --features "test-utils" --out Html

The measurement takes approximately 22 minutes.

Measuring Coverage with ``llvm-cov``
====================================

Run ``cargo-llvm-cov`` on the ``nightly`` toolchain to generate an HTML report
while excluding boilerplate/wrapper files:

.. code-block:: bash

   cargo +nightly llvm-cov --features "test-utils" --html --ignore-filename-regex '(main\.rs|.*_channels\.rs|mock.*\.rs|pingable\.rs|privilege_check\.rs|recorder_data_frame\.rs)'

* **Excluded files:** The excluded files contain primarily debug functionality
  or thin wrappers without intrinsic logic that would otherwise distort the
  coverage metrics and where adding test cases would add no value.
* **Nightly toolchain requirement:** The ``nightly`` compiler is required
  because unit test modules are excluded from coverage instrumentation via
  ``#[cfg_attr(coverage_nightly, coverage(off))]``.
* **Runtime:** The measurement takes approximately 8 minutes.

Comparison: ``llvm-cov`` vs. ``tarpaulin``
==========================================

Reference comparison based on commit ``8f557814f679c30ebd70e181f2a3f996ce0e295c``.

Module Summary Comparison (Line Coverage)
-----------------------------------------

.. list-table::
   :header-rows: 1
   :widths: 34 24 24 18

   * - Subsystem / Module
     - llvm-cov Line Coverage
     - tarpaulin Line Coverage
     - Difference (% pts)
   * - **TOTAL (All Application Source Files)**
     - 71.53% (11216/15681)
     - 54.48% (4929/9047)
     - +17.04%
   * - ``src/bin/``
     - 0.00% (0/597)
     - 0.00% (0/457)
     - +0.00%
   * - ``src/database/``
     - 69.73% (1283/1840)
     - 52.72% (631/1197)
     - +17.01%
   * - ``src/dispatch/``
     - 46.32% (44/95)
     - 33.80% (24/71)
     - +12.51%
   * - ``src/food/``
     - 79.06% (721/912)
     - 58.80% (244/415)
     - +20.26%
   * - ``src/launch/``
     - 84.06% (944/1123)
     - 59.48% (411/691)
     - +24.58%
   * - ``src/mineral/``
     - 88.11% (467/530)
     - 60.33% (181/300)
     - +27.78%
   * - ``src/mocks/``
     - 58.82% (610/1037)
     - 55.57% (334/601)
     - +3.25%
   * - ``src/permission/``
     - 94.25% (377/400)
     - 81.58% (93/114)
     - +12.67%
   * - ``src/recorder/``
     - 77.46% (701/905)
     - 47.50% (304/640)
     - +29.96%
   * - ``src/relays/``
     - 60.22% (448/744)
     - 47.58% (216/454)
     - +12.64%
   * - ``src/sensors/``
     - 75.70% (1748/2309)
     - 54.76% (656/1198)
     - +20.95%
   * - ``src/simulator/``
     - 3.07% (10/326)
     - 2.05% (4/195)
     - +1.02%
   * - ``src/test_server/``
     - 67.93% (822/1210)
     - 59.67% (429/719)
     - +8.27%
   * - ``src/thermal/``
     - 88.45% (1019/1152)
     - 67.96% (437/643)
     - +20.49%
   * - ``src/utilities/``
     - 80.91% (1187/1467)
     - 75.10% (564/751)
     - +5.81%
   * - ``src/watchmen/``
     - 64.29% (135/210)
     - 54.69% (70/128)
     - +9.60%
   * - ``src/water/``
     - 86.10% (700/813)
     - 71.18% (331/465)
     - +14.92%

Detailed File Comparison (Line Coverage)
----------------------------------------

.. list-table::
   :header-rows: 1
   :widths: 46 20 20 14

   * - File Path
     - llvm-cov Line Coverage
     - tarpaulin Line Coverage
     - Difference (% pts)
   * - ``src/bin/aquarium_client.rs``
     - 0.00% (0/117)
     - 0.00% (0/98)
     - +0.00%
   * - ``src/bin/aquarium_commissioning.rs``
     - 0.00% (0/426)
     - 0.00% (0/315)
     - +0.00%
   * - ``src/bin/aquarium_test_server.rs``
     - 0.00% (0/54)
     - 0.00% (0/44)
     - +0.00%
   * - ``src/database/database_interface_feed_trait.rs``
     - 77.86% (102/131)
     - 58.06% (54/93)
     - +19.80%
   * - ``src/database/pingable.rs``
     - 44.44% (4/9)
     - 33.33% (2/6)
     - +11.11%
   * - ``src/database/sql_interface.rs``
     - 65.79% (250/380)
     - 48.57% (119/245)
     - +17.22%
   * - ``src/database/sql_interface_balling.rs``
     - 69.31% (140/202)
     - 53.91% (69/128)
     - +15.40%
   * - ``src/database/sql_interface_data.rs``
     - 60.76% (48/79)
     - 59.62% (31/52)
     - +1.14%
   * - ``src/database/sql_interface_feed.rs``
     - 63.70% (186/292)
     - 45.00% (90/200)
     - +18.70%
   * - ``src/database/sql_interface_heating_set_vals.rs``
     - 66.12% (80/121)
     - 37.97% (30/79)
     - +28.15%
   * - ``src/database/sql_interface_heating_stats.rs``
     - 77.65% (139/179)
     - 67.59% (73/108)
     - +10.06%
   * - ``src/database/sql_interface_heating_stats_data_transfer.rs``
     - 100.00% (7/7)
     - 100.00% (2/2)
     - +0.00%
   * - ``src/database/sql_interface_midnight.rs``
     - 100.00% (8/8)
     - 100.00% (4/4)
     - +0.00%
   * - ``src/database/sql_interface_refill.rs``
     - 66.94% (83/124)
     - 57.14% (48/84)
     - +9.80%
   * - ``src/database/sql_interface_schedule.rs``
     - 85.54% (142/166)
     - 69.16% (74/107)
     - +16.38%
   * - ``src/database/sql_interface_test_utils.rs``
     - 100.00% (10/10)
     - 100.00% (5/5)
     - +0.00%
   * - ``src/database/sql_interface_ventilation_set_vals.rs``
     - 63.64% (84/132)
     - 35.71% (30/84)
     - +27.92%
   * - ``src/dispatch/ipc_message.rs``
     - 0.00% (0/51)
     - 0.00% (0/41)
     - +0.00%
   * - ``src/dispatch/messaging.rs``
     - 100.00% (44/44)
     - 80.00% (24/30)
     - +20.00%
   * - ``src/food/feed.rs``
     - 86.40% (305/353)
     - 62.65% (104/166)
     - +23.75%
   * - ``src/food/feed_channels.rs``
     - 71.43% (10/14)
     - 57.14% (4/7)
     - +14.29%
   * - ``src/food/feed_profile.rs``
     - 100.00% (100/100)
     - 100.00% (4/4)
     - +0.00%
   * - ``src/food/feed_schedule_entry.rs``
     - 97.62% (82/84)
     - 100.00% (10/10)
     - -2.38%
   * - ``src/food/food_injection.rs``
     - 62.43% (113/181)
     - 56.64% (64/113)
     - +5.79%
   * - ``src/food/food_injection_actuator_state.rs``
     - 61.11% (11/18)
     - 54.55% (6/11)
     - +6.57%
   * - ``src/food/food_injection_signals.rs``
     - 62.50% (100/160)
     - 48.08% (50/104)
     - +14.42%
   * - ``src/launch/config_app.rs``
     - 82.35% (98/119)
     - 57.14% (44/77)
     - +25.21%
   * - ``src/launch/execution_config.rs``
     - 86.30% (63/73)
     - 72.34% (34/47)
     - +13.96%
   * - ``src/launch/pid_file.rs``
     - 96.67% (58/60)
     - 77.14% (27/35)
     - +19.52%
   * - ``src/launch/run.rs``
     - 83.40% (725/869)
     - 58.74% (306/521)
     - +24.66%
   * - ``src/mineral/balling.rs``
     - 88.08% (340/386)
     - 61.08% (135/221)
     - +27.00%
   * - ``src/mineral/balling_channels.rs``
     - 71.43% (10/14)
     - 57.14% (4/7)
     - +14.29%
   * - ``src/mineral/balling_profile.rs``
     - 100.00% (71/71)
     - 100.00% (18/18)
     - +0.00%
   * - ``src/mineral/balling_set_val.rs``
     - 77.97% (46/59)
     - 44.44% (24/54)
     - +33.53%
   * - ``src/mocks/mock_dht.rs``
     - 74.07% (40/54)
     - 64.71% (22/34)
     - +9.36%
   * - ``src/mocks/mock_food_injection.rs``
     - 83.33% (20/24)
     - 75.00% (12/16)
     - +8.33%
   * - ``src/mocks/mock_i2c_interface.rs``
     - 32.50% (13/40)
     - 28.00% (7/25)
     - +4.50%
   * - ``src/mocks/mock_peristaltic_pump.rs``
     - 85.00% (17/20)
     - 72.73% (8/11)
     - +12.27%
   * - ``src/mocks/mock_relay_manager.rs``
     - 82.50% (33/40)
     - 75.86% (22/29)
     - +6.64%
   * - ``src/mocks/mock_sql_interface.rs``
     - 66.21% (241/364)
     - 63.81% (134/210)
     - +2.40%
   * - ``src/mocks/mock_water_injection.rs``
     - 82.61% (19/23)
     - 75.00% (12/16)
     - +7.61%
   * - ``src/permission/process_privileges.rs``
     - 94.25% (377/400)
     - 81.58% (93/114)
     - +12.67%
   * - ``src/recorder/recorder.rs``
     - 84.77% (590/696)
     - 54.12% (269/497)
     - +30.65%
   * - ``src/recorder/recorder_channels.rs``
     - 58.82% (10/17)
     - 45.45% (5/11)
     - +13.37%
   * - ``src/recorder/recorder_data_frame.rs``
     - 52.66% (101/192)
     - 22.31% (27/121)
     - +30.35%
   * - ``src/relays/actuator_state.rs``
     - 74.07% (20/27)
     - 75.00% (15/20)
     - -0.93%
   * - ``src/relays/aquarium_device.rs``
     - 66.67% (14/21)
     - 68.75% (11/16)
     - -2.08%
   * - ``src/relays/relay_manager.rs``
     - 58.46% (394/674)
     - 45.43% (179/394)
     - +13.03%
   * - ``src/relays/relay_manager_channels.rs``
     - 90.91% (20/22)
     - 45.83% (11/24)
     - +45.08%
   * - ``src/sensors/atlas_scientific.rs``
     - 74.77% (329/440)
     - 55.42% (92/166)
     - +19.35%
   * - ``src/sensors/atlas_scientific_channels.rs``
     - 69.23% (9/13)
     - 50.00% (3/6)
     - +19.23%
   * - ``src/sensors/dht.rs``
     - 75.00% (105/140)
     - 53.64% (59/110)
     - +21.36%
   * - ``src/sensors/dht_channels.rs``
     - 69.23% (9/13)
     - 50.00% (3/6)
     - +19.23%
   * - ``src/sensors/ds18b20.rs``
     - 74.55% (123/165)
     - 51.09% (47/92)
     - +23.46%
   * - ``src/sensors/ds18b20_channels.rs``
     - 69.23% (9/13)
     - 50.00% (3/6)
     - +19.23%
   * - ``src/sensors/i2c_interface.rs``
     - 76.54% (362/473)
     - 57.51% (153/266)
     - +19.03%
   * - ``src/sensors/i2c_interface_channels.rs``
     - 69.23% (9/13)
     - 50.00% (3/6)
     - +19.23%
   * - ``src/sensors/sensor_manager.rs``
     - 76.10% (761/1000)
     - 54.34% (282/519)
     - +21.76%
   * - ``src/sensors/sensor_manager_channels.rs``
     - 84.62% (33/39)
     - 75.00% (9/12)
     - +9.62%
   * - ``src/thermal/heating.rs``
     - 90.96% (332/365)
     - 68.60% (148/216)
     - +22.36%
   * - ``src/thermal/heating_actuation.rs``
     - 84.47% (87/103)
     - 67.24% (39/58)
     - +17.23%
   * - ``src/thermal/heating_channels.rs``
     - 75.00% (15/20)
     - 50.00% (5/10)
     - +25.00%
   * - ``src/thermal/heating_set_vals.rs``
     - 87.50% (35/40)
     - 64.29% (18/28)
     - +23.21%
   * - ``src/thermal/heating_stats_entry.rs``
     - 94.67% (142/150)
     - 82.22% (74/90)
     - +12.44%
   * - ``src/thermal/saw_tooth_profile.rs``
     - 100.00% (64/64)
     - 100.00% (23/23)
     - +0.00%
   * - ``src/thermal/saw_tooth_profile_config.rs``
     - 70.83% (17/24)
     - 50.00% (7/14)
     - +20.83%
   * - ``src/thermal/temperature_gradient.rs``
     - 100.00% (64/64)
     - 100.00% (32/32)
     - +0.00%
   * - ``src/thermal/thermal_control_status.rs``
     - 81.25% (26/32)
     - 58.82% (10/17)
     - +22.43%
   * - ``src/thermal/ventilation.rs``
     - 87.67% (192/219)
     - 61.16% (74/121)
     - +26.51%
   * - ``src/thermal/ventilation_channels.rs``
     - 75.00% (15/20)
     - 50.00% (5/10)
     - +25.00%
   * - ``src/thermal/ventilation_set_vals.rs``
     - 58.82% (30/51)
     - 58.82% (20/34)
     - +0.00%
   * - ``src/utilities/config.rs``
     - 76.99% (830/1078)
     - 72.84% (437/600)
     - +4.15%
   * - ``src/utilities/spin_sleeper.rs``
     - 79.17% (19/24)
     - 69.23% (9/13)
     - +9.94%
   * - ``src/utilities/thread_builder.rs``
     - 92.59% (25/27)
     - 78.57% (11/14)
     - +14.02%
   * - ``src/watchmen/monitors.rs``
     - 64.29% (135/210)
     - 54.69% (70/128)
     - +9.60%
   * - ``src/water/refill.rs``
     - 86.81% (447/515)
     - 69.45% (216/311)
     - +17.36%
   * - ``src/water/refill_channels.rs``
     - 71.43% (10/14)
     - 57.14% (4/7)
     - +14.29%
   * - ``src/water/tank_level_switch.rs``
     - 84.14% (191/227)
     - 74.47% (105/141)
     - +9.67%
   * - ``src/water/tank_level_switch_signals.rs``
     - 90.36% (75/83)
     - 86.96% (40/46)
     - +3.40%
