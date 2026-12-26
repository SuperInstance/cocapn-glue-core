//! Fleet discovery — peers, capabilities, beacons.

mod beacon;
mod capabilities;
mod peer;

pub use beacon::{Beacon, Discovery};
pub use capabilities::{Capabilities, Capability};
pub use peer::DiscoveredPeer;
