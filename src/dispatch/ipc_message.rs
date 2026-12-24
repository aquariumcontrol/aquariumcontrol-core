/* Copyright 2025 Uwe Martin (uwe.martin@gmail.com)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
*/

//! Defines the message structure used for Inter-Process Communication (IPC).
//!
//! This module contains the `Message` struct which represents the data exchanged
//! between the external control client (`aquarium_client`) and the main application
//! via POSIX message queues.

/// Stores the content of the message and provides functionality for serialization and deserialization.
///
/// [impl->SW_REQ__dispatch__ipc_message_encoding]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct Message {
    /// The domain (subsystem) the message is addressed to.
    pub domain: i32,
    /// The command to be executed.
    pub command: i32,
    /// Optional first parameter for the command.
    pub command_param1: i32,
    /// Optional second parameter for the command.
    pub command_param2: i32,
}

impl Message {
    /// Creates a new `Message` instance with all its fields initialized to zero.
    ///
    /// [impl->SW_REQ__dispatch__process_posix_messages]
    /// [impl->SW_REQ__dispatch__ipc_message_encoding]
    pub fn new() -> Message {
        Message {
            domain: 0,
            command: 0,
            command_param1: 0,
            command_param2: 0,
        }
    }

    /// Serializes the message into a byte vector for transmission.
    ///
    /// The format is a 20-byte buffer where bytes 4-19 contain the little-endian
    /// representation of the four `i32` fields. Bytes 0-3 are currently unused (padding).
    ///
    /// [impl->SW_REQ__dispatch__ipc_message_encoding]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = vec![0; 20];
        let domain_buf = self.domain.to_le_bytes();
        let command_buf = self.command.to_le_bytes();
        let command_param1_buf = self.command_param1.to_le_bytes();
        let command_param2_buf = self.command_param2.to_le_bytes();

        // transfer partial arrays to array for a complete message
        // Bytes 0-3 are padding/unused in the current protocol
        buf[4] = domain_buf[0];
        buf[5] = domain_buf[1];
        buf[6] = domain_buf[2];
        buf[7] = domain_buf[3];
        buf[8] = command_buf[0];
        buf[9] = command_buf[1];
        buf[10] = command_buf[2];
        buf[11] = command_buf[3];
        buf[12] = command_param1_buf[0];
        buf[13] = command_param1_buf[1];
        buf[14] = command_param1_buf[2];
        buf[15] = command_param1_buf[3];
        buf[16] = command_param2_buf[0];
        buf[17] = command_param2_buf[1];
        buf[18] = command_param2_buf[2];
        buf[19] = command_param2_buf[3];

        buf
    }

    /// Deserializes a byte buffer into a `Message`.
    ///
    /// Expects a buffer of at least 20 bytes.
    ///
    /// # Arguments
    /// * `msgbuf` - The byte buffer containing the message data.
    ///
    /// # Returns
    /// * `Ok(Message)` if parsing is successful.
    /// * `Err(&str)` if the buffer is too short.
    ///
    /// [impl->SW_REQ__dispatch__ipc_message_encoding]
    pub fn from_bytes(msgbuf: &[u8]) -> Result<Message, &'static str> {
        if msgbuf.len() < 20 {
            return Err("Message buffer too short");
        }

        let mut msg = Message::new();

        let mut domain_buf: [u8; 4] = [0; 4];
        domain_buf.copy_from_slice(&msgbuf[4..8]);
        msg.domain = i32::from_le_bytes(domain_buf);

        let mut command_buf: [u8; 4] = [0; 4];
        command_buf.copy_from_slice(&msgbuf[8..12]);
        msg.command = i32::from_le_bytes(command_buf);

        let mut command_param1_buf: [u8; 4] = [0; 4];
        command_param1_buf.copy_from_slice(&msgbuf[12..16]);
        msg.command_param1 = i32::from_le_bytes(command_param1_buf);

        let mut command_param2_buf: [u8; 4] = [0; 4];
        command_param2_buf.copy_from_slice(&msgbuf[16..20]);
        msg.command_param2 = i32::from_le_bytes(command_param2_buf);

        Ok(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // Verifies constructor and Default trait implementation for Message.
    // [utest->SW_REQ__dispatch__ipc_message_encoding]
    fn test_message_new_and_default() {
        let msg = Message::new();
        assert_eq!(msg.domain, 0);
        assert_eq!(msg.command, 0);
        assert_eq!(msg.command_param1, 0);
        assert_eq!(msg.command_param2, 0);

        let default_msg = Message::default();
        assert_eq!(default_msg.domain, 0);
        assert_eq!(default_msg.command, 0);
        assert_eq!(default_msg.command_param1, 0);
        assert_eq!(default_msg.command_param2, 0);
    }

    #[test]
    // Verifies round trip binary serialization and deserialization for Message.
    // [utest->SW_REQ__dispatch__ipc_message_encoding]
    fn test_message_to_from_bytes_round_trip() {
        let msg = Message {
            domain: 1,
            command: 2,
            command_param1: -3,
            command_param2: 400,
        };

        let bytes = msg.to_bytes();
        assert_eq!(bytes.len(), 20);

        let parsed_msg = Message::from_bytes(&bytes).expect("Failed to parse valid message bytes");
        assert_eq!(parsed_msg.domain, 1);
        assert_eq!(parsed_msg.command, 2);
        assert_eq!(parsed_msg.command_param1, -3);
        assert_eq!(parsed_msg.command_param2, 400);
    }

    #[test]
    // Verifies error handling when deserializing a message buffer that is too short.
    // [utest->SW_REQ__dispatch__ipc_message_encoding]
    fn test_message_from_bytes_buffer_too_short() {
        let short_buffer = vec![0u8; 19];
        let result = Message::from_bytes(&short_buffer);
        assert_eq!(result, Err("Message buffer too short"));
    }

    #[test]
    // Verifies Copy, Clone, and Debug trait implementations for Message.
    // [utest->SW_REQ__dispatch__ipc_message_encoding]
    fn test_message_copy_clone_debug() {
        let msg = Message {
            domain: 10,
            command: 20,
            command_param1: 30,
            command_param2: 40,
        };
        #[allow(clippy::clone_on_copy)]
        let msg_clone = msg.clone();
        let msg_copy = msg;
        assert_eq!(msg_clone.domain, 10);
        assert_eq!(msg_copy.domain, 10);
        assert!(format!("{:?}", msg).contains("Message"));
    }
}
