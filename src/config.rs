//! Configuration from environment variables (GLUE_* prefix).
//!
//! Requires `std` feature for env var access.

/// Core configuration for the glue protocol.
#[derive(Clone, Debug)]
pub struct Config {
    /// Our tier ID (from GLUE_TIER_ID hex string).
    pub tier_id_bytes: [u8; 8],
    /// Protocol version we advertise.
    pub protocol_version: u16,
    /// Maximum message size in bytes.
    pub max_message_size: usize,
    /// PLATO sync interval in milliseconds.
    pub plato_sync_interval_ms: u64,
    /// Beacon broadcast interval in milliseconds.
    pub beacon_interval_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            tier_id_bytes: [0; 8],
            protocol_version: 1,
            max_message_size: 65536,
            plato_sync_interval_ms: 5000,
            beacon_interval_ms: 1000,
        }
    }
}

/// Exactly 16 hex digits.
#[cfg(feature = "std")]
fn parse_tier_id(s: &str) -> Option<[u8; 8]> {
    if s.len() != 16 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(s, 16).ok().map(u64::to_be_bytes)
}

#[cfg(feature = "std")]
impl Config {
    /// Load configuration from environment variables.
    pub fn from_env() -> Self {
        use std::env;
        Config {
            tier_id_bytes: env::var("GLUE_TIER_ID")
                .ok()
                .and_then(|s| parse_tier_id(&s))
                .unwrap_or([0; 8]),
            protocol_version: env::var("GLUE_PROTOCOL_VERSION")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1),
            max_message_size: env::var("GLUE_MAX_MESSAGE_SIZE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(65536),
            plato_sync_interval_ms: env::var("GLUE_PLATO_SYNC_INTERVAL_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5000),
            beacon_interval_ms: env::var("GLUE_BEACON_INTERVAL_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1000),
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::parse_tier_id;

    #[test]
    fn tier_id_is_sixteen_hex_digits() {
        assert_eq!(
            parse_tier_id("0102030405060a0F"),
            Some([1, 2, 3, 4, 5, 6, 10, 15])
        );
        for bad in [
            "",
            "01",
            "+102030405060708",
            "01020304050607080",
            "0102030405060é0",
        ] {
            assert_eq!(parse_tier_id(bad), None, "{bad}");
        }
    }
}
