//! Messages exchanged between nodes.
//!
//! Messages are transported via ESP-NOW (see `ports::xtensa_esp32::network`),
//! similar to the time synchronization protocol in `time_sync`.
//!
//! TODO: message types (gossip step, metadata exchange, completion marker)
//! and their serialization.
