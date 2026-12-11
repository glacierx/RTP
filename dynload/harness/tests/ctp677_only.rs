mod common;

use common::{flow_dir, open};

#[test]
fn load_create_release() {
    let lib = open("ctp", "ctp-6.7.7-linux");
    println!("api_version = {:?}", lib.api_version());
    assert!(lib.api_version().starts_with("v6.7.7"), "{}", lib.api_version());
    assert_eq!(lib.adapter_id(), "ctp-6.7.7-linux");
    assert_eq!(lib.vendor(), "ctp");
    let h = lib.create_trader(&flow_dir("ctp677_load_create_release")).unwrap();
    assert!(!h.as_ptr().is_null());
    h.release();
}
