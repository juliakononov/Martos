//! In-memory storage for the Mok platform.
//!
//! Emulates flash with a static RAM buffer so that platform-independent
//! storage logic can be tested on the host (`cargo test --features storage`).

use crate::ports::StorageError;
use core::ptr::addr_of_mut;

/// Size of the emulated storage region in bytes.
const STORAGE_SIZE: usize = 64 * 1024;

/// Emulated storage. Erased flash reads as 0xFF.
static mut STORAGE: [u8; STORAGE_SIZE] = [0xFF; STORAGE_SIZE];

/// Checks that `[offset, offset + len)` lies inside the storage region.
fn check_range(offset: u32, len: usize) -> Result<usize, StorageError> {
    let start = offset as usize;
    match start.checked_add(len) {
        Some(end) if end <= STORAGE_SIZE => Ok(start),
        _ => Err(StorageError::OutOfBounds),
    }
}

/// Storage initialization: fills the region with 0xFF (erased state).
pub fn init_storage() {
    unsafe { (*addr_of_mut!(STORAGE)).fill(0xFF) };
}

/// Size of the storage region in bytes.
pub fn storage_capacity() -> u32 {
    STORAGE_SIZE as u32
}

/// Reads data from the storage region.
pub fn storage_read(offset: u32, buf: &mut [u8]) -> Result<(), StorageError> {
    let start = check_range(offset, buf.len())?;
    let storage = unsafe { &*addr_of_mut!(STORAGE) };
    buf.copy_from_slice(&storage[start..start + buf.len()]);
    Ok(())
}

/// Writes data to the storage region.
pub fn storage_write(offset: u32, data: &[u8]) -> Result<(), StorageError> {
    let start = check_range(offset, data.len())?;
    let storage = unsafe { &mut *addr_of_mut!(STORAGE) };
    storage[start..start + data.len()].copy_from_slice(data);
    Ok(())
}
