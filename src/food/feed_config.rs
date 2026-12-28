/* Copyright 2024 Uwe Martin (uwe.martin@gmail.com)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
*/

//! Defines the configuration structure for the automated feeding system.
//!
//! This module contains the `FeedConfig` struct, which is used with `serde` to
//! deserialize the `[feed]` section from the application's TOML configuration file.
//! It holds all the parameters that control the behavior of the `Feed` thread,
//! from its activation status to its scheduling logic.

use serde_derive::Deserialize;

/// Default maximum permissible total duration of a single feed profile in seconds (30 minutes).
pub const DEFAULT_MAX_FEED_PROFILE_DURATION_SECS: u64 = 1800;

/// Default maximum permissible cumulative feeder motor ON time per feed profile in seconds (5 minutes).
pub const DEFAULT_MAX_FEEDER_ON_TIME_SECS: u64 = 300;

fn default_max_feed_profile_duration() -> u64 {
    DEFAULT_MAX_FEED_PROFILE_DURATION_SECS
}

fn default_max_feeder_on_time() -> u64 {
    DEFAULT_MAX_FEEDER_ON_TIME_SECS
}

/// Holds the configuration data for the feed control.
/// The configuration is loaded from the .toml configuration file.
/// This struct does not contain any implementation.
///
/// [impl->SW_REQ__food__max_profile_duration]
/// [impl->SW_REQ__food__max_feeder_on_time]
#[derive(Deserialize, Debug, PartialEq, Clone)]
pub struct FeedConfig {
    /// control will only be active when the flag is set to true
    pub active: bool,

    /// indicates if the thread shall be started or not
    pub execute: bool,

    /// interval for the main control in seconds    
    pub schedule_check_interval: u32,

    /// waiting time in milliseconds before switching on or off a device during feed
    pub device_switch_delay_millis: u32,

    /// Describes the strategy to use when there are multiple feed schedule entries in the past.
    /// Using strategy_multiple_schedule_entries_in_past:
    /// negative value: execute none of them
    /// positive value: execute the xth entry according to how they are stacked in time
    /// Example 0: Execute the first entry which has a timestamp closest to the current time.
    /// Example 1: Execute the second last entry which lies closest to the current time.
    /// Example 99: Numbers higher than the number of entries found in the past will trigger execution of the
    /// last entry which has a timestamp furthest from the current time.
    pub strategy_multiple_schedule_entries_in_past: i32,

    /// Maximum permissible total execution duration of a single feed profile in seconds.
    /// Exceeding this safeguard aborts the active profile and restores all pumps to ON.
    #[serde(default = "default_max_feed_profile_duration")]
    pub max_feed_profile_duration: u64,

    /// Maximum permissible cumulative feeder motor ON time per feed profile in seconds.
    /// Exceeding this safeguard aborts the active profile, switches the feeder OFF, and restores all pumps to ON.
    #[serde(default = "default_max_feeder_on_time")]
    pub max_feeder_on_time: u64,
}
