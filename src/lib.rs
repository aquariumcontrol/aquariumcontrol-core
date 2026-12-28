/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Uwe Martin
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

// `aquamarine` is a proc-macro crate used only under `#[cfg_attr(doc, aquamarine::aquamarine)]`
// to render Mermaid diagrams in rustdoc; reference it here so `cargo::unused_dependencies`
// stays enabled for all other crates without flagging `aquamarine` during non-doc builds.
#[cfg(not(doc))]
use aquamarine as _;

/// This container module features all functionality related to RGB LED.
pub mod beacon;
/// This is the container module for the database communication.
/// Communicating with the SQL database includes preparing SQL queries, executing the queries and processing of query results.
pub mod database;
/// Communication with the user via client application or webserver using POSIX message queues.
pub mod dispatch;
/// This container module features all the functionality to execute the automatic feeding.
pub mod food;
/// This container module features all the functionality to execute the Balling mineral dosing.
pub mod mineral;
/// This container module features a set of mock functionality used by test cases.
pub mod mocks;
/// The container module contains the schedule checker.
pub mod permission;
/// This container module contains all functionality to periodically store signals either in one table of the SQL database or in specific text files stored in the RAM disk
pub mod recorder;
/// This container module features all functionality to actuate the relays which control the actuators.
pub mod relays;
/// This container module features all functionality to read and postprocess sensor data.
pub mod sensors;
/// This container module features all functionality to communicate with the test server via TCP.
pub mod simulator;
/// This container module features all functionality to either cool the water using ventilation heat the water using a heater.
pub mod thermal;
/// This container module features all functionality that could not be assigned to any other container module.
pub mod utilities;
/// This container module features all functionality to monitor the control system.
pub mod watchmen;
/// This container module features all functionality to replace the evaporated water with fresh water.
pub mod water;

/// This container module features all supporting functionality for the main module.
pub mod launch;

/// Functionality for test server
pub mod test_server;
