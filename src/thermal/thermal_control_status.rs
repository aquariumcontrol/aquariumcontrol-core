/* Copyright 2026 Uwe Martin (uwe.martin@gmail.com)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
*/

use crate::utilities::channel_content::ActuatorState;
use std::sync::Mutex;
use std::time::Instant;

/// This struct is used by Heating and Ventilation to communicate the status to the data logging.
#[derive(Default, Clone)]
pub struct ThermalControlStatus {
    /// Status bit of thermal control: It follows the actuation of heater or the ventilation.
    pub actuator_switched_on: bool,

    /// Status bit indicating that an ineffectiveness of the actuator has been detected
    pub actuator_ineffective: bool,

    /// Status bit indicating that an actuator has been switched off due to detected ineffectiveness
    pub actuator_disabled: bool,

    /// Status bit indicating that controller was stopped by external command
    pub external_inhibition_request: bool,
}

impl ThermalControlStatus {
    /// Translates the internal states into a humanly readable external state.
    pub fn description(&self) -> &'static str {
        if self.external_inhibition_request {
            "STOPPED"
        } else if self.actuator_disabled {
            "ERROR"
        } else {
            "ACTIVE"
        }
    }

    /// Updates a `Mutex`-protected `ThermalControlStatus` with the latest actuator state.
    ///
    /// # Arguments
    /// * `mutex_status` - Reference to the mutex protecting the shared `ThermalControlStatus`.
    /// * `actuator_state` - Current state of the thermal actuator (`On`, `Off`, or `Undefined`).
    /// * `actuator_disabled` - Whether the actuator has been disabled due to detected ineffectiveness.
    /// * `actuator_ineffective` - Whether ineffectiveness of the actuator has been detected.
    ///
    /// # Returns
    /// The `Instant` recorded immediately after acquiring `mutex_status`, or `Instant::now()` if
    /// locking the mutex failed.
    pub fn update_locked_status(
        mutex_status: &Mutex<ThermalControlStatus>,
        actuator_state: &ActuatorState,
        actuator_disabled: bool,
        actuator_ineffective: bool,
    ) -> Instant {
        match mutex_status.lock() {
            Ok(mut status) => {
                let instant_after_locking_mutex = Instant::now();
                status.actuator_switched_on = matches!(actuator_state, ActuatorState::On);
                status.actuator_disabled = actuator_disabled;
                status.actuator_ineffective = actuator_ineffective;
                instant_after_locking_mutex
            }
            Err(_) => Instant::now(),
        }
    }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
#[cfg_attr(coverage_nightly, coverage(off))]
pub mod tests {
    use super::*;

    #[test]
    // Verifies description returns ACTIVE, STOPPED, or ERROR based on status flags and precedence.
    // [utest->SW_REQ__thermal__read_heating_limits]
    fn test_thermal_control_status_description() {
        let mut status = ThermalControlStatus::default();
        assert_eq!(status.description(), "ACTIVE");

        status.actuator_disabled = true;
        assert_eq!(status.description(), "ERROR");

        status.external_inhibition_request = true;
        assert_eq!(status.description(), "STOPPED");

        status.actuator_disabled = false;
        assert_eq!(status.description(), "STOPPED");
    }

    #[test]
    // Verifies Default initialization and Clone implementation of ThermalControlStatus.
    // [utest->SW_REQ__thermal__read_heating_limits]
    fn test_thermal_control_status_default_and_clone() {
        let status = ThermalControlStatus::default();
        assert!(!status.actuator_switched_on);
        assert!(!status.actuator_ineffective);
        assert!(!status.actuator_disabled);
        assert!(!status.external_inhibition_request);

        let cloned_status = status.clone();
        assert_eq!(cloned_status.description(), status.description());
    }
}
