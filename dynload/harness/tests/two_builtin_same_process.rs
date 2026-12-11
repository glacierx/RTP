mod common;

use common::{flow_dir, open};

#[test]
fn hold_one_object_each() {
    let libs = [
        ("ctp", "ctp-6.7.7-linux", "v6.7.7"),
        ("atp", "atp-6.3.15-linux", "6.3.15"),
    ]
    .map(|(vendor, id, prefix)| (open(vendor, id), id, prefix));
    for (lib, id, prefix) in &libs {
        println!("{id}: api_version = {:?}", lib.api_version());
        assert!(lib.api_version().starts_with(prefix), "{id}: {}", lib.api_version());
        assert_eq!(lib.adapter_id(), *id);
    }
    // One object of each library alive at the same time before any is released.
    let handles: Vec<_> = libs
        .iter()
        .map(|(lib, id, _)| lib.create_trader(&flow_dir(&format!("hold_one_object_each/{id}"))).unwrap())
        .collect();
    let ptrs: Vec<_> = handles.iter().map(|h| h.as_ptr()).collect();
    println!("objects: {ptrs:?}");
    assert!(ptrs.iter().all(|p| !p.is_null()));
    assert!(ptrs[0] != ptrs[1]);
    for (h, (_, id, _)) in handles.into_iter().zip(libs.iter()) {
        h.release();
        println!("RELEASE {id} done");
    }
}
