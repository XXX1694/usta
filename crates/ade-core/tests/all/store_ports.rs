use std::path::Path;

use ade_core::Store;

#[test]
fn a_block_of_ports_has_one_copy_and_a_copy_one_block() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let (one, two) = (Path::new("/copies/shop/1"), Path::new("/copies/shop/2"));
    {
        let store = Store::open(&file).unwrap();
        assert!(store.lend_port(one, 42_000).unwrap());
        assert!(store.lend_port(one, 42_000).unwrap(), "asked twice");
        assert!(!store.lend_port(two, 42_000).unwrap(), "it is lent");
        assert!(store.lend_port(two, 42_010).unwrap());
        assert!(store.lend_port(one, 42_020).unwrap(), "it moves");
    }
    let store = Store::open(&file).unwrap();
    let lent = [(42_010, two.to_owned()), (42_020, one.to_owned())];
    assert_eq!(store.ports_lent().unwrap(), lent);
    store.free_port_of(two).unwrap();
    assert_eq!(store.ports_lent().unwrap(), lent[1..]);
    assert!(store.lend_port(two, 42_000).unwrap());
}
