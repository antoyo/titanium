/*
 * Copyright (c) 2018 Boucher, Antoni <bouanto@zoho.com>
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy of
 * this software and associated documentation files (the "Software"), to deal in
 * the Software without restriction, including without limitation the rights to
 * use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
 * the Software, and to permit persons to whom the Software is furnished to do so,
 * subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
 * FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
 * COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
 * IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
 * CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
 */

//! Communication protocol between the UI process and the web processes.

use Message;
use crate::InnerMessage;

/// Encode a message to be sent on the wire.
pub fn encode(msg: InnerMessage) -> Result<Vec<u8>, String> {
    ::rmp_serde::to_vec(&Message(msg))
        .map_err(|error| format!("Failed to serialize message. {}", error))
}

/// Decode a message from bytes.
pub fn decode_bytes(bytes: Vec<u8>) -> Result<InnerMessage, String> {
    ::rmp_serde::from_slice::<Message>(&bytes)
        .map(|msg| msg.0)
        .map_err(|error| format!("Failed to deserialize message. {}", error))
}

/// Decode a user message.
pub fn decode(msg: &Option<glib::Variant>) -> Result<InnerMessage, String> {
    if let Some(variant) = msg {
        match variant.get::<Vec<u8>>() {
            Some(bytes) => {
                match decode_bytes(bytes) {
                    Ok(msg) => Ok(msg),
                    Err(error) => Err(error),
                }
            },
            None => {
                Err("User message parameter doesn't contain bytes.".to_string())
            },
        }
    }
    else {
        Err("Missing parameter in user message".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{decode_bytes, encode};
    use crate::{FollowMode, InnerMessage};

    #[test]
    fn message_round_trip() {
        let bytes = encode(InnerMessage::ActivateHint(FollowMode::Hover, true)).unwrap();
        assert!(matches!(decode_bytes(bytes), Ok(InnerMessage::ActivateHint(FollowMode::Hover, true))));
        let bytes = encode(InnerMessage::ActivateSelection()).unwrap();
        assert!(matches!(decode_bytes(bytes), Ok(InnerMessage::ActivateSelection())));
    }

    #[test]
    fn rejects_invalid_message() {
        assert!(decode_bytes(vec![0xc1]).is_err());
    }
}
