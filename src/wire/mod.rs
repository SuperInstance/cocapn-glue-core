//! Wire protocol types — TierId, WireMessage, transport traits, serialization.

mod addr;
mod message;
mod serde;
mod transport;

pub use addr::TierId;
pub use message::{Ack, DataChunk, Handshake, WireError, WireMessage};
pub use serde::{deserialize_message, serialize_message};
#[cfg(feature = "async")]
pub use transport::AsyncTransport;
pub use transport::Transport;
