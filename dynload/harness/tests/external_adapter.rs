//! Adapters supplied by the caller through `TraderLibrary::open_with`. The external adapters here
//! are copies of the built-in ctp-6.7.7-linux adapter under the vendor name "xtest".
mod common;

use common::{env, flow_dir};
use rtpx_dynload_harness::dynload::{Adapter, LoadError, TraderLibrary, ADAPTER_LAYOUT_REV, BUILTIN};
use std::path::Path;

fn ctp677() -> &'static Adapter {
    BUILTIN.iter().copied().find(|a| a.id == "ctp-6.7.7-linux").unwrap()
}

/// A copy of the built-in ctp-6.7.7-linux adapter with vendor "xtest", id "xtest-6.7.7-linux"
/// and the given layout revision, leaked to get the `'static` lifetime a table entry needs.
fn xtest(layout_rev: u32) -> &'static Adapter {
    Box::leak(Box::new(Adapter { id: "xtest-6.7.7-linux", vendor: "xtest", layout_rev, ..*ctp677() }))
}

fn ctp677_lib() -> String {
    env("RTPX_TEST_BUNDLED_677_SO")
}

#[test]
fn unknown_vendor_with_builtin_only() {
    match TraderLibrary::open("xtest", Path::new(&ctp677_lib())) {
        Err(LoadError::UnknownVendor { vendor }) => {
            println!("open(xtest) -> UnknownVendor {{ vendor: {vendor:?} }}");
            assert_eq!(vendor, "xtest");
        }
        Err(e) => panic!("unexpected error: {e}"),
        Ok(lib) => panic!("unexpectedly opened with adapter {}", lib.adapter_id()),
    }
}

#[test]
fn external_adapter_accepted() {
    let table = [xtest(ADAPTER_LAYOUT_REV)];
    let lib = TraderLibrary::open_with("xtest", Path::new(&ctp677_lib()), &table).unwrap();
    println!("api_version = {:?} adapter = {}", lib.api_version(), lib.adapter_id());
    assert!(lib.api_version().starts_with("v6.7.7"), "{}", lib.api_version());
    assert_eq!(lib.adapter_id(), "xtest-6.7.7-linux");
    assert_eq!(lib.vendor(), "xtest");
    let h = lib.create_trader(&flow_dir("external_adapter_accepted")).unwrap();
    assert!(!h.as_ptr().is_null());
    h.release();
}

#[test]
fn rev_mismatch_refused() {
    let table = [xtest(ADAPTER_LAYOUT_REV + 1)];
    match TraderLibrary::open_with("xtest", Path::new(&ctp677_lib()), &table) {
        Err(LoadError::AdapterRevMismatch { id, found, expected }) => {
            println!("AdapterRevMismatch {{ id: {id:?}, found: {found}, expected: {expected} }}");
            assert_eq!(id, "xtest-6.7.7-linux");
            assert_eq!(found, ADAPTER_LAYOUT_REV + 1);
            assert_eq!(expected, ADAPTER_LAYOUT_REV);
        }
        Err(e) => panic!("unexpected error: {e}"),
        Ok(lib) => panic!("unexpectedly opened with adapter {}", lib.adapter_id()),
    }
}

#[test]
fn ambiguous_refused() {
    let table = [xtest(ADAPTER_LAYOUT_REV), xtest(ADAPTER_LAYOUT_REV)];
    match TraderLibrary::open_with("xtest", Path::new(&ctp677_lib()), &table) {
        Err(LoadError::AmbiguousAdapter { vendor, api_version }) => {
            println!("AmbiguousAdapter {{ vendor: {vendor:?}, api_version: {api_version:?} }}");
            assert_eq!(vendor, "xtest");
            assert!(api_version.starts_with("v6.7.7"), "{api_version}");
        }
        Err(e) => panic!("unexpected error: {e}"),
        Ok(lib) => panic!("unexpectedly opened with adapter {}", lib.adapter_id()),
    }
}
