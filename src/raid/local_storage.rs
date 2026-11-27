//! Platform-independent access to the node's local persistent storage.
//!
//! All platform-specific work is done by `storage_*` functions of
//! [`PortTrait`](crate::ports::PortTrait); this module only forwards calls,
//! so the rest of the RAID logic does not depend on the platform.

use crate::ports::{Port, PortTrait};

pub use crate::ports::StorageError;

/// Local persistent storage of the node.
pub struct LocalStorage;

impl LocalStorage {
    /// Size of the storage region in bytes.
    pub fn capacity() -> u32 {
        Port::storage_capacity()
    }

    /// Reads `buf.len()` bytes starting at `offset`.
    pub fn read(offset: u32, buf: &mut [u8]) -> Result<(), StorageError> {
        Port::storage_read(offset, buf)
    }

    /// Writes `data` starting at `offset`.
    pub fn write(offset: u32, data: &[u8]) -> Result<(), StorageError> {
        Port::storage_write(offset, data)
    }
}
