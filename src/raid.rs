//! RAID-like distributed data storage for Martos.
//!
//! Each node (agent) of a multi-agent system stores its own data in local
//! persistent storage. To survive the loss of up to `m` nodes, the nodes
//! jointly compute `m` checksums over the data of all nodes in a
//! decentralized way and keep them distributed across the group.
//! The approach follows K. Tyushev, K. Amelin, B. Andrievsky,
//! "The method of saving data integrity for decentralized network of group
//! of UAV using quantized gossip algorithms" (ALCOSP 2016).
//!
//! # Architecture
//!
//! - [`local_storage`]: platform-independent access to the node's persistent
//!   storage (wrapper over the platform `storage_*` functions in `ports`).
//! - [`stripe`]: layout of data into stripes and per-stripe metadata.
//! - [`checksum`]: decentralized checksum computation (quantized gossip).
//! - [`recovery`]: restoring data of lost nodes from checksums.
//! - [`protocol`]: messages exchanged between nodes (transported via ESP-NOW).

pub mod checksum;
pub mod local_storage;
pub mod protocol;
pub mod recovery;
pub mod stripe;

pub use local_storage::{LocalStorage, StorageError};

/// Configuration of the RAID-like storage.
#[derive(Debug, Clone, Copy)]
pub struct RaidConfig {
    /// Index of this node in the group (0-based).
    pub node_index: u8,
    /// Total number of nodes in the group.
    pub node_count: u8,
    /// Number of checksums `m`: data survives the loss of up to `m` nodes.
    pub checksum_count: u8,
}
