//! Persistent storage for ESP32 platforms.
//!
//! TODO: implement via `esp-storage` (FlashStorage) in a dedicated flash
//! region that does not overlap with the application partition.
//! Until then all operations report [`StorageError::Unsupported`].

use crate::ports::StorageError;

/// Storage initialization.
pub fn init_storage() {}

/// Size of the storage region in bytes.
pub fn storage_capacity() -> u32 {
    0
}

/// Reads data from the storage region.
pub fn storage_read(_offset: u32, _buf: &mut [u8]) -> Result<(), StorageError> {
    Err(StorageError::Unsupported)
}

/// Writes data to the storage region.
pub fn storage_write(_offset: u32, _data: &[u8]) -> Result<(), StorageError> {
    Err(StorageError::Unsupported)
}
