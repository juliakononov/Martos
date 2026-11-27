#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::entry;
use esp_println::println;
use martos::{init_system, raid::LocalStorage};

#[entry]
fn main() -> ! {
    // Initialize Martos (including persistent storage).
    init_system();

    println!("Storage capacity: {} bytes", LocalStorage::capacity());

    let data = [0xDEu8, 0xAD, 0xBE, 0xEF];
    match LocalStorage::write(0, &data) {
        Ok(()) => println!("Write: ok"),
        Err(e) => println!("Write error: {:?}", e),
    }

    let mut buf = [0u8; 4];
    match LocalStorage::read(0, &mut buf) {
        Ok(()) => println!("Read: {:02X?}", buf),
        Err(e) => println!("Read error: {:?}", e),
    }

    loop {}
}
