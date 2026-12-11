use rtpx_dynload_harness::dynload::{Adapter, LoadError, TraderLibrary, BUILTIN};
use std::path::{Path, PathBuf};

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("environment variable {name} is not set"))
}

#[test]
fn missing_file_is_open_error() {
    let missing = PathBuf::from(env("RTPX_TEST_FLOW_DIR")).join("missing_file_is_open_error/no-such-library.so");
    match TraderLibrary::open("ctp", &missing) {
        Err(LoadError::Open { path, reason }) => {
            println!("reason = {reason:?}");
            assert_eq!(path, missing);
        }
        Err(e) => panic!("unexpected error: {e}"),
        Ok(lib) => panic!("unexpectedly opened with adapter {}", lib.adapter_id()),
    }
}

/// The vendor has an adapter, but none for this library's version: refused, never guessed. The table holds
/// one ctp adapter for another version (a copy of the built-in ctp-6.7.7-linux adapter with version prefix
/// "v6.5.1"), leaked to get the `'static` lifetime a table entry needs.
#[test]
fn version_without_adapter_is_unsupported() {
    let ctp677 = BUILTIN.iter().copied().find(|a| a.id == "ctp-6.7.7-linux").unwrap();
    let other: &'static Adapter =
        Box::leak(Box::new(Adapter { id: "ctp-6.5.1-linux", version_prefix: "v6.5.1", ..*ctp677 }));
    let only_other: [&'static Adapter; 1] = [other];
    match TraderLibrary::open_with("ctp", Path::new(&env("RTPX_TEST_BUNDLED_677_SO")), &only_other) {
        Err(LoadError::UnsupportedVersion { vendor, api_version }) => {
            println!("vendor = {vendor:?}, api_version = {api_version:?}");
            assert_eq!(vendor, "ctp");
            assert!(api_version.starts_with("v6.7.7"), "{api_version}");
        }
        Err(e) => panic!("unexpected error: {e}"),
        Ok(lib) => panic!("unexpectedly opened with adapter {}", lib.adapter_id()),
    }
}
