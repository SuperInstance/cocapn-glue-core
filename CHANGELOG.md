# Changelog

## 0.2.0

- New Merkle rule (RFC 6962 style). Repeating the last leaf no longer gives the same root. Roots from 0.1 do not match.
- The `std`, `async` and `plato` features compile. `AsyncTransport` is now a plain `async fn` trait.
- A tile cache of size 0 stores nothing.
- `deserialize_message` rejects bytes after the message.
- README: examples compile; the length prefix it described was never produced.
