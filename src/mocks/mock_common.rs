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

use crate::launch::channels::{AquaChannelError, AquaReceiver};
use crate::utilities::channel_content::InternalCommand;

/// Performs the `mock_common_receive_from_signal_handler` operation.
///
/// # Arguments
/// * `rx_common_from_signal_handler` - A parameter representing `rx_common_from_signal_handler`.
/// * `sourced_from` - A parameter representing `sourced_from`.
#[allow(unused)]
pub fn mock_common_receive_from_signal_handler(
    rx_common_from_signal_handler: &mut AquaReceiver<InternalCommand>,
    sourced_from: &str,
) -> bool {
    match rx_common_from_signal_handler.try_recv() {
        Ok(c) => match c {
            InternalCommand::Quit => true,
            _ => {
                panic!("{sourced_from}: Received invalid command.");
            }
        },
        Err(e) => match e {
            AquaChannelError::Empty => false,
            AquaChannelError::Disconnected => {
                panic!(
                    "{sourced_from}: Error in trying to receive command from signal handler: {e:?}"
                );
            }
        },
    }
}

/// Handles a channel receive error from the test environment, panicking if the channel
/// is disconnected and ignoring empty or full channel states.
///
/// # Arguments
/// * `error` - The `AquaChannelError` returned by `try_recv()`.
/// * `sourced_from` - Module path identifying the calling mock (typically `module_path!()`).
///
/// # Panics
/// Panics if `error` is `AquaChannelError::Disconnected`.
#[allow(unused)]
pub fn mock_common_handle_test_env_recv_error(error: AquaChannelError, sourced_from: &str) {
    match error {
        #[cfg(feature = "debug_channels")]
        AquaChannelError::Full => { /* do nothing */ }
        AquaChannelError::Empty => { /* empty buffer - no action required */ }
        AquaChannelError::Disconnected => {
            panic!(
                "{sourced_from}: Error in trying to receive command from test environment: {error:?}"
            );
        }
    }
}
