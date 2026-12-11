use rtpx_dynload_harness::dynload::{select_in, LoadError, ADAPTER_LAYOUT_REV, BUILTIN};
use std::collections::BTreeSet;

#[test]
fn builtin_has_two_adapters() {
    let ids: Vec<&str> = BUILTIN.iter().map(|a| a.id).collect();
    println!("BUILTIN = {ids:?}");
    let set: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(ids.len(), set.len(), "duplicate ids in BUILTIN: {ids:?}");
    assert_eq!(set, BTreeSet::from(["atp-6.3.15-linux", "ctp-6.7.7-linux"]));
    for (id, api, spi) in [("atp-6.3.15-linux", 94, 125), ("ctp-6.7.7-linux", 125, 155)] {
        let a = BUILTIN.iter().find(|a| a.id == id).unwrap();
        println!("{id}: vendor {:?} prefix {:?} api {} spi {} layout_rev {}", a.vendor, a.version_prefix, a.api_slots.len(), a.spi_slots.len(), a.layout_rev);
        assert_eq!(a.api_slots.len(), api, "{id}");
        assert_eq!(a.spi_slots.len(), spi, "{id}");
        assert_eq!(a.layout_rev, ADAPTER_LAYOUT_REV, "{id}");
    }
}

#[test]
fn select_by_vendor_and_prefix() {
    assert_eq!(select_in(BUILTIN, "ctp", "v6.7.7_x").map(|a| a.id).ok(), Some("ctp-6.7.7-linux"));
    assert_eq!(select_in(BUILTIN, "atp", "6.3.15_x").map(|a| a.id).ok(), Some("atp-6.3.15-linux"));
    match select_in(BUILTIN, "ctp", "v6.5.1") {
        Err(LoadError::UnsupportedVersion { vendor, api_version }) => {
            assert_eq!(vendor, "ctp");
            assert_eq!(api_version, "v6.5.1");
        }
        other => panic!("ctp v6.5.1: unexpected {:?}", other.map(|a| a.id)),
    }
    match select_in(BUILTIN, "nosuch", "v6.6.8") {
        Err(LoadError::UnknownVendor { vendor }) => assert_eq!(vendor, "nosuch"),
        other => panic!("nosuch: unexpected {:?}", other.map(|a| a.id)),
    }
}
