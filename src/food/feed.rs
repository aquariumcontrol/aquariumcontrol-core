/* Copyright 2024 Uwe Martin (uwe.martin@gmail.com)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
*/

//! Implements the main control logic for automated and manual fish feeding.
//!
//! This module contains the `Feed` struct, which runs as a dedicated thread to manage all
//! aspects of the feeding process. It is responsible for executing scheduled feed profiles,
//! responding to external commands (e.g., from aquarium_client or the web server), and ensuring
//! that feeding operations are performed safely and reliably.
//!
//! ## Key Components
//!
//! - **`Feed` Struct**: The central state machine for the feeding subsystem. It holds the
//!   configuration, communication channels, and internal state flags like `execution_blocked`.
//!
//! - **`execute()` Method**: The main thread loop. It continuously performs the following actions:
//!   1.  Checks for external commands (`Start`, `Stop`, `Execute`, `Quit`).
//!   2.  If active, periodically queries the database for overdue feed schedules.
//!   3.  Uses a configurable strategy to select a single profile if multiple are overdue.
//!   4.  Executes the selected profile by calling the `FoodInjectionTrait`.
//!   5.  Logs the feed event to the database.
//!   6.  Pings the database to keep the connection alive.
//!
//! - **`execute_feed()` Method**: A private helper that orchestrates a single feeding event. It
//!   retrieves the feed profile from the database, actuates the feeder via the
//!   `FoodInjectionTrait`, and logs the event.
//!
//! ## Design and Architecture
//!
//! The `Feed` module is designed to be a robust, testable, and decoupled component.
//!
//! - **Dependency Injection**: The module relies on traits for its core dependencies:
//!   - `FoodInjectionTrait`: An abstraction for the physical act of dispensing food. This
//!     allows for mock implementations in tests without needing real hardware.
//!   - `DatabaseInterfaceFeedTrait`: An abstraction for all database operations, enabling
//!     the use of a mock database during testing.
//!
//! - **State Management**: The module maintains an internal state to handle various conditions:
//!   - `feed_inhibited`: A flag to temporarily pause scheduled feeding based on `Start`/`Stop` commands.
//!   - `execution_blocked`: A critical safety flag. If any part of a feeding process fails
//!     (e.g., cannot write to the database), this flag is set to `true`, preventing all
//!     further feeding operations until it is reset by an external command. This
//!     prevents unintended behavior due to a faulty system state.
//!
//! - **Concurrency Control**: It uses an `Arc<Mutex<i32>>` to coordinate with other device-actuating
//!   modules, ensuring that only one major physical action (like feeding or dosing) occurs at a time.
//!
//! - **Scheduling Strategy**: When multiple scheduled feeds are found in the past, a
//!   configurable strategy (`strategy_multiple_schedule_entries_in_past`) is used to
//!   decide which one to execute (e.g., the oldest, the newest, or none).
//!
//! ### Example Flow
//!
//! 1.  The `execute()` loop starts.
//! 2.  It checks the database and finds a feed profile was scheduled for 10 minutes ago.
//! 3.  It calls `execute_feed()` with the profile ID.
//! 4.  `execute_feed()` retrieves the profile.
//! 5.  It calls `food_injection.inject_food()`, which communicates with the `RelayManager`
//!     to turn the feeder relay on and then off.
//! 6.  After injection, it writes a record of the event to the `feedlog` table.
//! 7.  Finally, it updates the `feed_schedule` table to mark the entry as completed or to
//!     reschedule it if it's a repeating event.

#[cfg(all(not(test), not(feature = "test-utils")))] // only required in real-life execution
use log::info;

#[cfg(all(feature = "debug_feed", not(test), not(feature = "test-utils")))]
// only required in real-life execution
use log::debug;

#[cfg(all(
    feature = "debug_signal_handler",
    not(test),
    not(feature = "test-utils")
))]
// only required in real-life execution
use log::debug;

use crate::check_quit_increment_counter_ping_database;
use crate::database::database_interface_feed_trait::DatabaseInterfaceFeedTrait;
use crate::food::feed_channels::FeedChannels;
use crate::food::feed_config::FeedConfig;
use crate::food::feed_profile::FeedProfile;
use crate::food::feed_schedule_entry::FeedScheduleEntry;
use crate::food::food_injection::{FoodInjectionOutcome, FoodInjectionTrait};
use crate::utilities::acknowledge_signal_handler::AcknowledgeSignalHandlerTrait;
use crate::utilities::database_ping_trait::DatabasePingTrait;
use crate::utilities::logger::{log_error_chain, log_thread_started};
use crate::utilities::proc_ext_req::ProcessExternalRequestTrait;
use crate::utilities::wait_for_termination::WaitForTerminationTrait;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg_attr(doc, aquamarine::aquamarine)]
/// Contains the configuration and the implementation for the feed control.
/// Thread communication is as follows:
/// ```mermaid
/// graph LR
///     feed[Feed Control] --> food_injection[Food Injection]
///     food_injection --> relay_manager[Relay Manager]
///     relay_manager --> food_injection
///     feed --> signal_handler[Signal Handler]
///     signal_handler --> feed
///     signal_handler --> food_injection
///     messaging[Messaging] --> feed
/// ```
/// Communication channel to relay manager is forwarded to implementation of FoodInjectionTrait.
/// Signal handler is communicating with both directly: feed as well with implementation of FoodInjectionTrait.
pub struct Feed {
    /// Configuration data for Feed control
    config: FeedConfig,

    /// Communication from trait implementation: request to execute a certain feed profile has been received
    pub execute_command_received: bool,

    /// Communication from trait implementation: id of feed profile to be executed requested externally
    pub profile_id_requested: i32,

    /// Inhibition flag for further execution of feed profiles. It is set whenever errors occur during feeding and can be reset by external command.
    pub execution_blocked: bool,

    /// Inhibition flag to avoid flooding the log file with repeated messages about failure to read feed schedule entry from the database
    lock_error_get_feed_schedule_entry: bool,

    /// recording when the last database ping happened
    pub last_ping_instant: Instant,

    /// database ping interval
    pub database_ping_interval: Duration,

    /// Inhibition flag to avoid flooding the log file with repeated messages about having received inapplicable command
    pub lock_warn_inapplicable_command_signal_handler: bool,

    /// Inhibition flag to avoid flooding the log file with repeated messages about failure to receive termination signal via the channel
    pub lock_error_channel_receive_termination: bool,
}

impl Feed {
    /// Creates a new `Feed` control instance.
    ///
    /// This constructor initializes the feed control module with its configuration
    /// and a database interface for managing feed-related data. It also sets
    /// initial states for command reception, execution blocking, and internal
    /// logging inhibition flags.
    ///
    /// # Arguments
    /// * `config` - Configuration data for the feed control, loaded from a TOML file.
    /// * `database_ping_interval` - A `Duration` instance, providing the interval to ping the database.
    ///
    /// # Returns
    /// A new `Feed` struct, ready for operation within the application loop.
    pub fn new(config: FeedConfig, database_ping_interval: Duration) -> Feed {
        Self {
            config,
            execute_command_received: false,
            profile_id_requested: -1,
            execution_blocked: false,
            lock_error_get_feed_schedule_entry: false,
            last_ping_instant: Instant::now(),
            database_ping_interval,
            lock_warn_inapplicable_command_signal_handler: false,
            lock_error_channel_receive_termination: false,
        }
    }

    #[cfg(all(feature = "debug_feed", not(test)))] // only required in real-life execution
    #[cfg(not(tarpaulin_include))]
    // Converts a vector of `FeedScheduleEntry` into a human-readable string for visualization.
    //
    // This helper function is active only in non-test builds when the `debug_feed` feature is enabled.
    // It iterates through the provided vector of feed schedule entries and formats them into a
    // single string, displaying their index, profile ID, and profile name. This is useful for
    // logging or debugging the contents of the feed schedule.
    //
    // # Arguments
    // * `feedschedule_entries` - A `Vec<FeedScheduleEntry>` (passed by value to allow internal iteration)
    //   containing the feed schedule entries to be visualized.
    //
    // # Returns
    // A `String` representation of the feed schedule entries.
    /// [impl->SW_REQ__food__read_schedule]
    fn feed_schedule_entries_to_string(feedschedule_entries: Vec<FeedScheduleEntry>) -> String {
        let mut output: String = "Vec<FeedscheduleEntry>=".to_string();
        for (i, s) in feedschedule_entries.iter().enumerate() {
            output += &(" #".to_owned() + &format!("{}: ID= {} ", i, s.profile_id));
        }
        output
    }

    /// Logs the recently executed feed profile to the database using feed-specific interface
    ///
    /// # Arguments
    /// * `feed_profile` - The feed profile that was executed.
    /// * `sql_interface_feed` - A boxed trait object representing the interface
    ///   to the SQL database for feed-specific operations. This allows for
    ///   dependency injection and mock implementations during testing.
    /// * `actual_feeder_runtime_millis` - Actual elapsed feeder energization duration in milliseconds.
    /// * `aborted` - `false` if the feed operation completed normally, `true` if interrupted,
    ///   failed, or aborted by a runtime safety safeguard.
    /// * `is_multi_thread` - A boolean flag indicating if the Tokio runtime is running in multithreaded mode.
    ///
    /// # Returns
    /// An empty Ok() or Err() depending on result of the logging operation.
    ///
    /// [impl->SW_REQ__food__log_database]
    fn log_feed_operation(
        &mut self,
        feed_profile: FeedProfile,
        sql_interface_feed: &mut Box<dyn DatabaseInterfaceFeedTrait + Sync + Send>,
        actual_feeder_runtime_millis: f64,
        aborted: bool,
        is_multi_thread: bool,
    ) -> Result<(), ()> {
        let mut action = || {
            // Get the current timestamp to log the event
            let current_timestamp = match sql_interface_feed.get_current_timestamp() {
                Ok(c) => c,
                Err(_e) => {
                    #[cfg(all(not(test), not(feature = "test-utils")))]
                    #[cfg(not(tarpaulin_include))]
                    log_error_chain(
                        // not required during testing
                        module_path!(),
                        "Could not get current timestamp from database.",
                        _e,
                    );
                    return Err(());
                }
            };

            //*** Insert the feed event into the log ***
            match sql_interface_feed.insert_feed_event(
                current_timestamp,
                actual_feeder_runtime_millis,
                feed_profile.profile_id,
                aborted,
            ) {
                Ok(_) => Ok(()),
                Err(_e) => {
                    #[cfg(all(not(test), not(feature = "test-utils")))]
                    #[cfg(not(tarpaulin_include))]
                    log_error_chain(
                        // not required during testing
                        module_path!(),
                        "Could not insert feed event into database.",
                        _e,
                    );
                    Err(())
                }
            }
        };

        if is_multi_thread {
            tokio::task::block_in_place(action)
        } else {
            action()
        }
    }

    /// Executes a previously loaded feed profile via food injection.
    ///
    /// This private helper function orchestrates the process of executing a single feed profile.
    /// It calls the `food_injection` trait method to actuate the feeder according to the
    /// feed profile.
    ///
    /// The function also monitors for a `Quit` command from the signal handler during the
    /// food injection process, indicating an early termination request.
    ///
    /// # Arguments
    /// * `feed_profile` - The feed profile to be executed.
    /// * `food_injection` - A mutable reference to an object implementing the `FoodInjectionTrait`,
    ///   responsible for the physical actuation of the feeder.
    /// * `feed_channels` - A mutable reference to the struct containing the channels.
    ///
    /// # Returns
    /// A tuple `(Result<(), ()>, bool)` where:
    /// - The first element is the overall result of the operation. It is `Ok(())` only if
    ///   the food injection completed without error.
    /// - The second element is a `bool,` which is `true` if a `Quit` command was received
    ///   from the signal handler during the `inject_food` process, `false` otherwise. This
    ///   value is independent of the success or failure of the operation itself.
    ///
    /// # Errors
    /// This function does not return a distinct error type. Instead, it returns `Err(())`
    /// in the result tuple to signify failure. The function can fail if:
    /// the `food_injection.inject_food` method reports an error.
    async fn execute_feed(
        &mut self,
        feed_profile: FeedProfile,
        food_injection: &mut impl FoodInjectionTrait,
        feed_channels: &mut FeedChannels,
    ) -> FoodInjectionOutcome {
        // *** Execute the feed profile and inspect the outcome ***
        let outcome = food_injection
            .inject_food(feed_channels, &feed_profile)
            .await;
        // If hardware/relay errors occurred during injection, log each one.
        if let Err(errors) = &outcome.result {
            for _error in errors {
                #[cfg(all(not(test), not(feature = "test-utils")))]
                #[cfg(not(tarpaulin_include))]
                log_error_chain(
                    // not required during testing
                    module_path!(),
                    "Food injection failed.",
                    _error,
                );
            }
        }

        outcome
    }

    /// Selects a specific feed schedule entry for execution based on the configured strategy.
    ///
    /// This function is used when multiple `FeedScheduleEntry` items are found to be
    /// in the past (i.e., overdue for execution). It applies the `strategy_multiple_schedule_entries_in_past`
    /// from the `FeedConfig` to determine which single entry, if any, should be executed.
    ///
    /// The strategy is defined as follows:
    /// - **Negative value**: No entry will be selected for execution.
    /// - **Positive value (N)**: The N-th entry from the `feedschedule_entries` vector (0-indexed)
    ///   will be selected.
    ///   - If `N` is greater than or equal to the number of available entries, the *last* entry in the vector is selected.
    ///
    /// # Arguments
    /// * `feedschedule_entries` - A slice of `FeedScheduleEntry` structs, assumed to be ordered.
    ///
    /// # Returns
    /// An `Option<FeedScheduleEntry>`:
    /// - `Some(FeedScheduleEntry)`: The selected feed schedule entry to be executed.
    /// - `None`: If no entry is selected based on the strategy (e.g., negative strategy value,
    ///   or an empty `feedschedule_entries` vector).
    fn select_feed_schedule_entry_for_execution(
        &self,
        feedschedule_entries: &[FeedScheduleEntry],
    ) -> Option<FeedScheduleEntry> {
        // MODIFIED: Refactored for conciseness and idiomatic Rust.
        let strategy = self.config.strategy_multiple_schedule_entries_in_past;

        if strategy < 0 || feedschedule_entries.is_empty() {
            return None;
        }

        // Try to get the entry at the specified index.
        // If the index is out of bounds (`get` returns None), fall back to the last element.
        feedschedule_entries
            .get(strategy as usize)
            .or_else(|| feedschedule_entries.last())
            .cloned()
    }

    /// Executes the main control loop for the feed module.
    ///
    /// This function runs continuously, managing the automatic execution of feed profiles
    /// based on a schedule, processing external commands, and ensuring graceful shutdown.
    /// It periodically checks the database for overdue feed schedule entries
    /// and executes selected profiles, while also handling `Start`, `Stop`, and `Execute`
    /// commands received from external channels.
    ///
    /// The loop breaks when a `Quit` command is received from the signal handler.
    /// After breaking, it sends a confirmation back to the signal handler and then
    /// waits for a `Terminate` command to ensure a complete shutdown.
    ///
    /// # Arguments
    /// * `mutex_device_scheduler_feed` - An `Arc<Mutex<i32>>` used for coordinating
    ///   access to device scheduling, preventing parallel actuation across different
    ///   control modules. It holds a counter of the completed actuation.
    /// * `feed_channels` - A mutable reference to `FeedChannels` struct containing all necessary `mpsc`
    ///   sender and receiver channels for inter-thread communication (e.g., with
    ///   the signal handler, relay manager, and messaging).
    /// * `food_injection` - A mutable reference to an object implementing the
    ///   `FoodInjectionTrait`, responsible for the physical dispensing of food.
    /// * `sql_interface_feed` - A boxed trait object representing the interface
    ///   to the SQL database for feed-specific operations. This allows for
    ///   dependency injection and mock implementations during testing.
    /// * `is_multi_thread` - A boolean indicating if the tokio runtime is running in multithreaded mode.
    ///
    /// [impl->SW_REQ__food__execute_schedule]
    pub async fn execute(
        &mut self,
        mutex_device_scheduler_feed: Arc<tokio::sync::Mutex<i32>>,
        feed_channels: &mut FeedChannels,
        food_injection: &mut (impl FoodInjectionTrait + Send),
        mut sql_interface_feed: Box<dyn DatabaseInterfaceFeedTrait + Sync + Send>,
        is_multi_thread: bool,
    ) {
        log_thread_started(module_path!());

        let sleep_duration_hundred_millis = Duration::from_millis(100);

        let mut loop_counter = 0;
        let mut feed_inhibited: bool = false; // state of feed control determined by if the start/stop command has been received
        let mut quit_command_received: bool = false; // the request to end the application has been received
        let mut start_command_received: bool; // the request to (re-)start feed has been received
        let mut stop_command_received: bool; // the request to (temporarily) stop the feed has been received

        loop {
            if self.config.active
                && !feed_inhibited
                && (loop_counter % (self.config.schedule_check_interval * 10) == 0)
            {
                #[cfg(all(feature = "debug_feed", not(test), not(feature = "test-utils")))] // only required in real-life execution
                #[cfg(not(tarpaulin_include))]
                debug!(
                    target: module_path!(),
                    "Starting feed control cycle"
                );

                let get_past_res = if is_multi_thread {
                    tokio::task::block_in_place(|| {
                        sql_interface_feed.get_past_feed_schedule_entries_from_database()
                    })
                } else {
                    sql_interface_feed.get_past_feed_schedule_entries_from_database()
                };

                match get_past_res {
                    Ok(feed_schedule_entries_opt) => {
                        if let Some(mut feed_schedule_entries) = feed_schedule_entries_opt {
                            #[cfg(all(
                                feature = "debug_feed",
                                not(test),
                                not(feature = "test-utils")
                            ))] // only required in real-life execution
                            #[cfg(not(tarpaulin_include))]
                            debug!(
                                target: module_path!(),
                                "Discovered following feed schedule entries in the past: {}",
                                Self::feedschedule_entries_to_string(feed_schedule_entries.clone())
                            );

                            let feed_schedule_entry_opt = self
                                .select_feed_schedule_entry_for_execution(&feed_schedule_entries);

                            if let Some(feed_schedule_entry) = feed_schedule_entry_opt {
                                #[cfg(all(
                                    feature = "debug_feed",
                                    not(test),
                                    not(feature = "test-utils")
                                ))] // only required in real-life execution
                                #[cfg(not(tarpaulin_include))]
                                debug!(
                                    target: module_path!(),
                                    "Selected following feed schedule entry for execution: {}",
                                    feed_schedule_entry
                                );

                                self.lock_error_get_feed_schedule_entry = false;

                                if !self.execution_blocked {
                                    // execute database query before locking mutex
                                    // First, load the feed profile from the database.
                                    let get_profile_res = if is_multi_thread {
                                        tokio::task::block_in_place(|| {
                                            sql_interface_feed
                                                .get_single_feed_profile_from_database(
                                                    feed_schedule_entry.profile_id,
                                                )
                                        })
                                    } else {
                                        sql_interface_feed.get_single_feed_profile_from_database(
                                            feed_schedule_entry.profile_id,
                                        )
                                    };

                                    #[allow(clippy::manual_ok_err)]
                                    let feed_profile_opt = match get_profile_res {
                                        Ok(feed_profile_loaded) => Some(feed_profile_loaded),
                                        Err(_e) => {
                                            #[cfg(all(not(test), not(feature = "test-utils")))]
                                            #[cfg(not(tarpaulin_include))]
                                            log_error_chain( // not required during testing
                                                             module_path!(),
                                                             "Error occurred when trying to read feed profile {profile_id} from database.",
                                                             _e,
                                                );
                                            None
                                        }
                                    };

                                    if let Some(feed_profile) = feed_profile_opt {
                                        let mut mutex_data =
                                            mutex_device_scheduler_feed.lock().await;
                                        let outcome = self
                                            .execute_feed(
                                                feed_profile.clone(),
                                                food_injection,
                                                feed_channels,
                                            )
                                            .await;
                                        quit_command_received = outcome.quit_received;
                                        // Only hardware/relay errors block future feeds; safeguard
                                        // aborts terminate only the offending profile execution.
                                        if outcome.result.is_err() {
                                            self.execution_blocked = true;
                                        }
                                        *mutex_data = mutex_data.saturating_add(1);

                                        let logging_result = self.log_feed_operation(
                                            feed_profile,
                                            &mut sql_interface_feed,
                                            outcome.actual_feeder_runtime_millis,
                                            outcome.was_aborted(),
                                            is_multi_thread,
                                        );
                                        if logging_result.is_err() {
                                            // block further execution if logging of feed event does not work
                                            self.execution_blocked = true;
                                        }
                                    }

                                    //*** update schedule ***
                                    let update_res = if is_multi_thread {
                                        tokio::task::block_in_place(|| {
                                            sql_interface_feed
                                                .update_feed_schedule_entries_in_database(
                                                    &mut feed_schedule_entries,
                                                )
                                        })
                                    } else {
                                        sql_interface_feed.update_feed_schedule_entries_in_database(
                                            &mut feed_schedule_entries,
                                        )
                                    };

                                    match update_res {
                                        Ok(()) => {
                                            // do nothing
                                        }
                                        #[cfg(all(not(test), not(feature = "test-utils")))] // only required in real-life execution
                                        #[cfg(not(tarpaulin_include))]
                                        Err(e) => {
                                            #[cfg(all(not(test), not(feature = "test-utils")))]
                                            #[cfg(not(tarpaulin_include))]
                                            log_error_chain(
                                                // not required during testing
                                                module_path!(),
                                                "Updating feed schedule entry failed.",
                                                e,
                                            );
                                            self.execution_blocked = true;
                                        }
                                        #[cfg(any(test, feature = "test-utils"))]
                                        Err(_) => {
                                            self.execution_blocked = true;
                                        }
                                    }

                                    // update database after dropping mutex
                                }
                            }
                        }
                    }
                    Err(e) => {
                        #[cfg(all(not(test), not(feature = "test-utils")))] // only required in real-life execution
                        #[cfg(not(tarpaulin_include))]
                        // [impl->SW_REQ__food__log_flood_protection]
                        if !self.lock_error_get_feed_schedule_entry {
                            #[cfg(all(not(test), not(feature = "test-utils")))]
                            #[cfg(not(tarpaulin_include))]
                            log_error_chain(
                                // not required during testing
                                module_path!(),
                                "Could not retrieve feed schedule information from database.",
                                e,
                            );
                            self.lock_error_get_feed_schedule_entry = true;
                        }
                        #[cfg(any(test, feature = "test-utils"))]
                        let _e = e; // Explicitly declare and "use" with an underscore
                        self.lock_error_get_feed_schedule_entry = true;
                    }
                };
            }

            // exit loop right after feed execution if the quit command has been received meanwhile
            if quit_command_received {
                break;
            }

            // check and process external requests
            (
                quit_command_received,  // the request to end the application has been received
                start_command_received, // the request to (re-)start feed has been received
                stop_command_received, // the request to (temporarily) stop the feed has been received
            ) = self.process_external_request(
                &mut feed_channels.rx_feed_from_signal_handler,
                Some(&mut feed_channels.rx_feed_from_messaging),
            );
            if quit_command_received {
                break;
            }
            // [impl->SW_REQ__food__stop_indefinitely]
            if stop_command_received {
                #[cfg(all(not(test), not(feature = "test-utils")))] // only required in real-life execution
                #[cfg(not(tarpaulin_include))]
                info!(
                    target: module_path!(),
                    "received Stop command. Inhibiting feed."
                );

                #[cfg(all(feature = "debug_feed", not(test), not(feature = "test-utils")))] // only required in real-life execution
                #[cfg(not(tarpaulin_include))]
                debug!(
                    target: module_path!(),
                    "received Stop command."
                );

                feed_inhibited = true;
            }
            // [impl->SW_REQ__food__restart]
            if start_command_received {
                #[cfg(all(not(test), not(feature = "test-utils")))] // only required in real-life execution
                #[cfg(not(tarpaulin_include))]
                info!(
                    target: module_path!(),
                    "received Start command. Restarting feed."
                );

                #[cfg(all(feature = "debug_feed", not(test), not(feature = "test-utils")))] // only required in real-life execution
                #[cfg(not(tarpaulin_include))]
                debug!(
                    target: module_path!(),
                    "received Start command"
                );

                feed_inhibited = false;
            }
            // [impl->SW_REQ__food__execute_remote]
            if self.execute_command_received
                && self.profile_id_requested >= 0
                && !self.execution_blocked
            {
                #[cfg(all(feature = "debug_feed", not(test), not(feature = "test-utils")))] // only required in real-life execution
                #[cfg(not(tarpaulin_include))]
                debug!(
                    target: module_path!(),
                    "received execution command"
                );

                // First, load the feed profile from the database.
                let get_profile_res = if is_multi_thread {
                    tokio::task::block_in_place(|| {
                        sql_interface_feed
                            .get_single_feed_profile_from_database(self.profile_id_requested)
                    })
                } else {
                    sql_interface_feed
                        .get_single_feed_profile_from_database(self.profile_id_requested)
                };

                #[allow(clippy::manual_ok_err)]
                let feed_profile_opt = match get_profile_res {
                    Ok(feed_profile_loaded) => Some(feed_profile_loaded),
                    Err(_e) => {
                        log_error_chain(
                                         module_path!(),
                                         "Error occurred when trying to read feed profile {profile_id} from database.",
                                         _e,
                            );
                        None
                    }
                };

                if let Some(feed_profile) = feed_profile_opt {
                    let feed_profile_clone = feed_profile.clone();
                    let mut mutex_data = mutex_device_scheduler_feed.lock().await;
                    let outcome = self
                        .execute_feed(feed_profile_clone.clone(), food_injection, feed_channels)
                        .await;

                    *mutex_data = mutex_data.saturating_add(1);

                    let logging_result = self.log_feed_operation(
                        feed_profile_clone,
                        &mut sql_interface_feed,
                        outcome.actual_feeder_runtime_millis,
                        outcome.was_aborted(),
                        is_multi_thread,
                    );

                    // Only hardware/relay or DB logging errors block future feeds;
                    // safeguard aborts leave the feed controller active for subsequent feeds.
                    self.execution_blocked |= outcome.result.is_err();
                    self.execution_blocked |= logging_result.is_err();
                    quit_command_received = outcome.quit_received;
                }
            }

            check_quit_increment_counter_ping_database!(
                quit_command_received,
                sleep_duration_hundred_millis,
                loop_counter,
                self,
                &mut *sql_interface_feed,
                is_multi_thread
            );
        }

        // The application received request to terminate. That is why the loop was left.
        // Answer to the thread which sent the request for termination, so that shutdown can proceed further.
        #[cfg(all(
            feature = "debug_signal_handler",
            not(test),
            not(feature = "test-utils")
        ))] // only required in real-life execution
        #[cfg(not(tarpaulin_include))]
        debug!(
            target: module_path!(),
            "Sending Quit confirmation to signal handler."
        );

        feed_channels.acknowledge_signal_handler();

        // This thread has channel connections to underlying threads.
        // Those threads have to stop receiving commands from this thread.
        // The shutdown sequence is handled by the signal_handler module.
        self.wait_for_termination_async(
            &mut feed_channels.rx_feed_from_signal_handler,
            sleep_duration_hundred_millis,
            module_path!(),
        )
        .await;
    }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
#[cfg_attr(coverage_nightly, coverage(off))]
pub mod tests {
    // unit tests shall not appear in code coverage measurement
    use std::time::Duration;

    use crate::database::database_interface_feed_trait::DatabaseInterfaceFeedTrait;
    use crate::food::feed::Feed;
    use crate::food::food_injection::FoodInjectionOutcome;
    use crate::mocks::mock_feed_schedule_entries::create_mock_feed_schedule_entries;
    use crate::utilities::config::{
        read_config_file, read_config_file_with_test_database, ConfigData,
    };
    use crate::utilities::logger::setup_logger;
    use crate::utilities::logger_config::LoggerConfig;

    #[test]
    // Test case test selection of feed schedule entry in case there are multiple entries in the past
    // This test case tests the strategy to select none of them.
    // This test case does not require any communication with the database.
    // [utest->SW_REQ__food__read_schedule]
    pub fn test_select_feed_schedule_entry_for_execution_none() {
        setup_logger(LoggerConfig::default()).unwrap();
        let mut config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        config.feed.strategy_multiple_schedule_entries_in_past = -1;

        // create the test object
        let feed = Feed::new(config.feed, Duration::from_millis(1000));

        // input for the function to be tested
        let feed_schedule_entries = create_mock_feed_schedule_entries();

        assert_eq!(
            feed.select_feed_schedule_entry_for_execution(&feed_schedule_entries),
            None
        );
    }

    #[test]
    // Test case test selection of feed schedule entry in case there are multiple entries in the past
    // This test case tests the strategy to select the first one.
    // This test case does not require any communication with the database.
    /// [utest->SW_REQ__food__read_schedule]
    pub fn test_select_feed_schedule_entry_for_execution_first() {
        setup_logger(LoggerConfig::default()).unwrap();
        let mut config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        config.feed.strategy_multiple_schedule_entries_in_past = 0;

        // create the test object
        let feed = Feed::new(config.feed, Duration::from_millis(1000));

        // input for the function to be tested
        let feed_schedule_entries = create_mock_feed_schedule_entries();

        assert_eq!(
            feed.select_feed_schedule_entry_for_execution(&feed_schedule_entries)
                .unwrap()
                .profile_id,
            77
        );
    }

    #[test]
    // Test case test selection of feed schedule entry in case there are multiple entries in the past
    // This test case tests the strategy to select a middle one.
    // This test case does not require any communication with the database.
    /// [utest->SW_REQ__food__read_schedule]
    pub fn test_select_feed_schedule_entry_for_execution_middle() {
        setup_logger(LoggerConfig::default()).unwrap();
        let mut config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        config.feed.strategy_multiple_schedule_entries_in_past = 1;

        // create the test object
        let feed = Feed::new(config.feed, Duration::from_millis(1000));

        // input for the function to be tested
        let feed_schedule_entries = create_mock_feed_schedule_entries();

        assert_eq!(
            feed.select_feed_schedule_entry_for_execution(&feed_schedule_entries)
                .unwrap()
                .profile_id,
            78
        );
    }

    #[test]
    // Test case tests selection of feed schedule entry in case there are multiple entries in the past.
    // This test case tests the strategy to select the last one.
    // This test case does not require any communication with the database.
    /// [utest->SW_REQ__food__read_schedule]
    pub fn test_select_feed_schedule_entry_for_execution_last() {
        let mut config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        config.feed.strategy_multiple_schedule_entries_in_past = 99;

        // create the test object
        let feed = Feed::new(config.feed, Duration::from_millis(1000));

        // input for the function to be tested
        let feed_schedule_entries = create_mock_feed_schedule_entries();

        assert_eq!(
            feed.select_feed_schedule_entry_for_execution(&feed_schedule_entries)
                .unwrap()
                .profile_id,
            79
        );
    }

    #[test]
    // Verifies that the `Feed::new` constructor correctly initializes the struct.
    //
    // This test checks that all fields are set to their expected default values upon creation,
    // ensuring a predictable starting state for the Feed controller.
    //
    // Test case uses test database #65 for configuration loading.
    // [utest->SW_REQ__food__execute_schedule]
    // [utest->SW_REQ__food__log_flood_protection]
    fn test_feed_new() {
        println!("* Testing Feed::new constructor...");

        // --- Setup ---
        // Load a test configuration. The database number is part of the config loading
        // but is not directly used by the `Feed::new` constructor itself.
        let config = read_config_file_with_test_database(
            "/config/aquarium_control_test_generic.toml".to_string(),
            65,
        );
        let ping_interval = Duration::from_secs(30);

        // --- Execution ---
        let feed = Feed::new(config.feed.clone(), ping_interval);

        // --- Assertions ---

        // 1. Check that the configuration and interval were stored correctly.
        assert_eq!(
            &feed.config, &config.feed,
            "The provided FeedConfig should be stored in the struct."
        );
        assert_eq!(
            feed.database_ping_interval, ping_interval,
            "The provided database_ping_interval should be stored in the struct."
        );
        println!("* Succeeded: Config and ping interval are stored correctly.");

        // 2. Check the initial state of command/request flags.
        assert!(
            !feed.execute_command_received,
            "execute_command_received should be initialized to false."
        );
        assert_eq!(
            feed.profile_id_requested, -1,
            "profile_id_requested should be initialized to -1."
        );
        println!("* Succeeded: Command flags are initialized correctly.");

        // 3. Check the initial state of all blocking and locking flags.
        assert!(
            !feed.execution_blocked,
            "execution_blocked should be initialized to false."
        );
        assert!(
            !feed.lock_error_get_feed_schedule_entry,
            "lock_error_get_feedschedule_entry should be initialized to false."
        );
        assert!(
            !feed.lock_warn_inapplicable_command_signal_handler,
            "lock_warn_inapplicable_command_signal_handler should be initialized to false."
        );
        assert!(
            !feed.lock_error_channel_receive_termination,
            "lock_error_channel_receive_termination should be initialized to false."
        );
        println!("* Succeeded: State and lock flags are initialized to false.");

        // 4. Check the `last_ping_instant`.
        // We can't check for an exact time, but we can assert that it was created very recently.
        assert!(
            feed.last_ping_instant.elapsed() < Duration::from_millis(100),
            "last_ping_instant should be set to a very recent time."
        );
        println!("* Succeeded: last_ping_instant is initialized to the current time.");

        println!("* Test for Feed::new completed successfully.");
    }

    struct MockSqlInterfaceFeedInsertError;
    impl crate::database::pingable::Pingable for MockSqlInterfaceFeedInsertError {
        fn ping(&mut self) {}
    }
    impl DatabaseInterfaceFeedTrait for MockSqlInterfaceFeedInsertError {
        fn get_current_timestamp(
            &mut self,
        ) -> Result<chrono::NaiveDateTime, crate::database::sql_interface_error::SqlInterfaceError>
        {
            Ok(chrono::NaiveDateTime::default())
        }
        fn get_past_feed_schedule_entries_from_database(
            &mut self,
        ) -> Result<
            Option<Vec<crate::food::feed_schedule_entry::FeedScheduleEntry>>,
            crate::database::sql_interface_error::SqlInterfaceError,
        > {
            Ok(None)
        }
        fn insert_feed_event(
            &mut self,
            _timestamp: chrono::NaiveDateTime,
            _feeder_run_time: f64,
            _profile_id: i32,
            _aborted: bool,
        ) -> Result<(), crate::database::sql_interface_error::SqlInterfaceError> {
            Err(
                crate::database::sql_interface_error::SqlInterfaceError::MockError(
                    "insert_feed_event error".to_string(),
                ),
            )
        }
        fn get_single_feed_profile_from_database(
            &mut self,
            _profile_id: i32,
        ) -> Result<
            crate::food::feed_profile::FeedProfile,
            crate::database::sql_interface_error::SqlInterfaceError,
        > {
            Err(
                crate::database::sql_interface_error::SqlInterfaceError::MockError(
                    "get_profile error".to_string(),
                ),
            )
        }
        fn update_feed_schedule_entries_in_database(
            &mut self,
            _entries: &mut Vec<crate::food::feed_schedule_entry::FeedScheduleEntry>,
        ) -> Result<(), crate::database::sql_interface_error::SqlInterfaceError> {
            Ok(())
        }
        #[cfg(feature = "test-utils")]
        fn insert_feed_schedule_entry(
            &mut self,
            _timestamp: chrono::NaiveDateTime,
            _profile_id: i32,
            _is_weekly: bool,
            _is_daily: bool,
        ) -> Result<(), crate::database::sql_interface_error::SqlInterfaceError> {
            Ok(())
        }
    }

    struct MockFoodInjectionError;
    impl crate::food::food_injection::FoodInjectionTrait for MockFoodInjectionError {
        async fn inject_food(
            &mut self,
            _feed_channels: &mut crate::food::feed_channels::FeedChannels,
            _feed_pattern: &crate::food::feed_profile::FeedProfile,
        ) -> FoodInjectionOutcome {
            FoodInjectionOutcome {
                quit_received: false,
                safeguard_abort: None,
                actual_feeder_runtime_millis: 0.0,
                result: Err(vec![
                    crate::food::food_injection_error::FoodInjectionError::UndefinedTargetState(
                        "test".to_string(),
                        crate::utilities::channel_content::AquariumDevice::RefillPump,
                    ),
                ]),
            }
        }
    }

    fn test_feed_profile() -> crate::food::feed_profile::FeedProfile {
        crate::food::feed_profile::FeedProfile {
            profile_id: 1,
            profile_name: "test".to_string(),
            feedphases: vec![],
        }
    }

    #[test]
    // Verifies log_feed_operation returns error when timestamp retrieval fails.
    /// [utest->SW_REQ__food__log_database]
    fn test_log_feed_operation_error_timestamp() {
        let config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        let mut feed = Feed::new(config.feed, Duration::from_millis(1000));
        let mut mock_sql: Box<dyn DatabaseInterfaceFeedTrait + Sync + Send> =
            Box::new(crate::mocks::mock_sql_interface_feed::tests::MockSqlInterfaceFeed::new());
        let res = feed.log_feed_operation(test_feed_profile(), &mut mock_sql, 0.0, false, false);
        assert_eq!(res, Err(()));
    }

    #[test]
    // Verifies log_feed_operation returns error when database insertion fails.
    /// [utest->SW_REQ__food__log_database]
    fn test_log_feed_operation_error_insert() {
        let config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        let mut feed = Feed::new(config.feed, Duration::from_millis(1000));
        let mut mock_sql: Box<dyn DatabaseInterfaceFeedTrait + Sync + Send> =
            Box::new(MockSqlInterfaceFeedInsertError);
        let res = feed.log_feed_operation(test_feed_profile(), &mut mock_sql, 0.0, false, false);
        assert_eq!(res, Err(()));
    }

    #[test]
    // Verifies log_feed_operation forwards actual elapsed feeder runtime and both false and true aborted flags to insert_feed_event.
    /// [utest->SW_REQ__food__log_database]
    fn test_log_feed_operation_forwards_aborted_flag() {
        struct RecordingSqlInterfaceFeed {
            recorded: std::sync::Arc<std::sync::Mutex<Vec<(f64, bool)>>>,
        }
        impl crate::database::pingable::Pingable for RecordingSqlInterfaceFeed {
            fn ping(&mut self) {}
        }
        impl DatabaseInterfaceFeedTrait for RecordingSqlInterfaceFeed {
            fn get_current_timestamp(
                &mut self,
            ) -> Result<
                chrono::NaiveDateTime,
                crate::database::sql_interface_error::SqlInterfaceError,
            > {
                Ok(chrono::NaiveDateTime::default())
            }
            fn get_past_feed_schedule_entries_from_database(
                &mut self,
            ) -> Result<
                Option<Vec<crate::food::feed_schedule_entry::FeedScheduleEntry>>,
                crate::database::sql_interface_error::SqlInterfaceError,
            > {
                Ok(None)
            }
            fn insert_feed_event(
                &mut self,
                _timestamp: chrono::NaiveDateTime,
                feeder_run_time: f64,
                _profile_id: i32,
                aborted: bool,
            ) -> Result<(), crate::database::sql_interface_error::SqlInterfaceError> {
                self.recorded
                    .lock()
                    .unwrap()
                    .push((feeder_run_time, aborted));
                Ok(())
            }
            fn get_single_feed_profile_from_database(
                &mut self,
                _profile_id: i32,
            ) -> Result<
                crate::food::feed_profile::FeedProfile,
                crate::database::sql_interface_error::SqlInterfaceError,
            > {
                Err(
                    crate::database::sql_interface_error::SqlInterfaceError::MockError(
                        "unused".to_string(),
                    ),
                )
            }
            fn update_feed_schedule_entries_in_database(
                &mut self,
                _entries: &mut Vec<crate::food::feed_schedule_entry::FeedScheduleEntry>,
            ) -> Result<(), crate::database::sql_interface_error::SqlInterfaceError> {
                Ok(())
            }
            #[cfg(feature = "test-utils")]
            fn insert_feed_schedule_entry(
                &mut self,
                _timestamp: chrono::NaiveDateTime,
                _profile_id: i32,
                _is_weekly: bool,
                _is_daily: bool,
            ) -> Result<(), crate::database::sql_interface_error::SqlInterfaceError> {
                Ok(())
            }
        }

        let config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        let mut feed = Feed::new(config.feed, Duration::from_millis(1000));
        let recorded = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut mock_sql: Box<dyn DatabaseInterfaceFeedTrait + Sync + Send> =
            Box::new(RecordingSqlInterfaceFeed {
                recorded: std::sync::Arc::clone(&recorded),
            });

        assert_eq!(
            feed.log_feed_operation(test_feed_profile(), &mut mock_sql, 2000.0, false, false),
            Ok(())
        );
        assert_eq!(
            feed.log_feed_operation(test_feed_profile(), &mut mock_sql, 450.0, true, false),
            Ok(())
        );
        assert_eq!(
            *recorded.lock().unwrap(),
            vec![(2000.0, false), (450.0, true)]
        );
    }

    #[tokio::test]
    // Verifies execute_feed returns error when feed injection fails.
    /// [utest->SW_REQ__food__execute_schedule]
    async fn test_execute_feed_injection_error() {
        let config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        let mut feed = Feed::new(config.feed, Duration::from_millis(1000));
        let mut mock_injection = MockFoodInjectionError;
        let mut channels = crate::launch::channels::Channels::new_for_test();
        let outcome = feed
            .execute_feed(test_feed_profile(), &mut mock_injection, &mut channels.feed)
            .await;
        assert!(outcome.result.is_err());
        assert!(!outcome.quit_received);
        assert!(outcome.was_aborted());
    }

    #[tokio::test]
    // Verifies execute_feed reports safeguard aborts as aborted with Ok(()) hardware result so Feed does not latch execution_blocked.
    /// [utest->SW_REQ__food__max_profile_duration]
    /// [utest->SW_REQ__food__max_feeder_on_time]
    async fn test_execute_feed_safeguard_abort_does_not_block_execution() {
        struct MockFoodInjectionSafeguardAbort;
        impl crate::food::food_injection::FoodInjectionTrait for MockFoodInjectionSafeguardAbort {
            async fn inject_food(
                &mut self,
                _feed_channels: &mut crate::food::feed_channels::FeedChannels,
                _feed_pattern: &crate::food::feed_profile::FeedProfile,
            ) -> FoodInjectionOutcome {
                FoodInjectionOutcome {
                    quit_received: false,
                    safeguard_abort: Some(
                        crate::food::food_injection::FoodInjectionSafeguardAbort::MaxFeederOnTimeExceeded {
                            elapsed_secs: 300.0,
                            limit_secs: 300.0,
                        },
                    ),
                    actual_feeder_runtime_millis: 300_000.0,
                    result: Ok(()),
                }
            }
        }

        let config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        let mut feed = Feed::new(config.feed, Duration::from_millis(1000));
        let mut mock_injection = MockFoodInjectionSafeguardAbort;
        let mut channels = crate::launch::channels::Channels::new_for_test();
        let outcome = feed
            .execute_feed(test_feed_profile(), &mut mock_injection, &mut channels.feed)
            .await;
        assert!(outcome.result.is_ok());
        assert!(!outcome.quit_received);
        assert!(outcome.was_aborted());
        assert_eq!(outcome.actual_feeder_runtime_millis, 300_000.0);
        // Safeguard abort must not latch execution_blocked
        feed.execution_blocked |= outcome.result.is_err();
        assert!(!feed.execution_blocked);
    }

    #[test]
    // Verifies select_feed_schedule_entry_for_execution returns None for empty schedule entry slice.
    /// [utest->SW_REQ__food__read_schedule]
    fn test_select_feed_schedule_entry_empty_slice() {
        let config: ConfigData =
            read_config_file("/config/aquarium_control_test_generic.toml".to_string()).unwrap();
        let feed = Feed::new(config.feed, Duration::from_millis(1000));
        assert_eq!(feed.select_feed_schedule_entry_for_execution(&[]), None);
    }
}
