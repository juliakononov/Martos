#[cfg(all(test, feature = "storage"))]
mod storage_tests {
    use martos::init_system;
    use martos::raid::{LocalStorage, StorageError};
    use sequential_test::sequential;

    #[test]
    #[sequential]
    fn test_write_then_read() {
        init_system();
        let data = [1u8, 2, 3, 4, 5];
        LocalStorage::write(100, &data).unwrap();
        let mut buf = [0u8; 5];
        LocalStorage::read(100, &mut buf).unwrap();
        assert_eq!(buf, data);
    }

    #[test]
    #[sequential]
    fn test_erased_storage_reads_ff() {
        init_system();
        let mut buf = [0u8; 4];
        LocalStorage::read(0, &mut buf).unwrap();
        assert_eq!(buf, [0xFF; 4]);
    }

    #[test]
    #[sequential]
    fn test_out_of_bounds() {
        init_system();
        let capacity = LocalStorage::capacity();
        let mut buf = [0u8; 2];
        assert_eq!(
            LocalStorage::read(capacity - 1, &mut buf),
            Err(StorageError::OutOfBounds)
        );
        assert_eq!(
            LocalStorage::write(u32::MAX, &buf),
            Err(StorageError::OutOfBounds)
        );
    }
}
