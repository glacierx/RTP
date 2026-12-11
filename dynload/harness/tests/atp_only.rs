mod common;

use common::{flow_dir, open};

#[test]
fn load_create_release() {
    let lib = open("atp", "atp-6.3.15-linux");
    println!("api_version = {:?}", lib.api_version());
    assert!(lib.api_version().starts_with("6.3.15"), "{}", lib.api_version());
    assert_eq!(lib.adapter_id(), "atp-6.3.15-linux");
    assert_eq!(lib.vendor(), "atp");
    let h = lib.create_trader(&flow_dir("atp_load_create_release")).unwrap();
    assert!(!h.as_ptr().is_null());
    h.release();
}
