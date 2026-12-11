//! Errors of the runtime loader.

use std::fmt;
use std::path::PathBuf;

/// Why a vendor library could not be opened, matched to an adapter, or asked for an object.
#[derive(Debug)]
pub enum LoadError {
    /// The adapter table holds an adapter generated for another `Adapter` layout revision;
    /// nothing was opened.
    AdapterRevMismatch { id: &'static str, found: u32, expected: u32 },
    /// The adapter table holds no adapter of this vendor; nothing was opened.
    UnknownVendor { vendor: String },
    /// The dynamic loader refused the file (missing file, wrong architecture, unresolved dependency, ...).
    Open { path: PathBuf, reason: String },
    /// The library does not export an entry point the adapter needs.
    MissingSymbol { symbol: &'static str },
    /// The library's self-reported API version matches no adapter of this vendor in the table.
    UnsupportedVersion { vendor: String, api_version: String },
    /// Two or more adapters of this vendor in the table match the library's self-reported version.
    AmbiguousAdapter { vendor: String, api_version: String },
    /// `CreateFtdcTraderApi` returned a null object (or the flow path could not be passed to it).
    Create,
    /// `start` was called on a handle that has already been started.
    AlreadyStarted,
    /// The adapter has no request / callback of this name with the signature rtpx expects (or has it
    /// more than once); no trader object was created.
    MissingMethod(&'static str),
    /// The adapter has no layout for this struct, which a request or callback rtpx uses carries; no
    /// trader object was created.
    MissingStruct(&'static str),
    /// Starting a trader object (the callback object's vtable layout) is not implemented on
    /// this platform; only Linux x86-64 (Itanium C++ ABI) is.
    Unsupported,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::AdapterRevMismatch { id, found, expected } => write!(
                f,
                "adapter {} has layout revision {}, this loader expects {}",
                id, found, expected
            ),
            LoadError::UnknownVendor { vendor } => {
                write!(f, "no adapter for vendor {:?} in the adapter table", vendor)
            }
            LoadError::Open { path, reason } => {
                write!(f, "cannot open vendor library {}: {}", path.display(), reason)
            }
            LoadError::MissingSymbol { symbol } => {
                write!(f, "vendor library does not export {}", symbol)
            }
            LoadError::UnsupportedVersion { vendor, api_version } => write!(
                f,
                "no adapter for vendor {:?} and API version {:?}",
                vendor, api_version
            ),
            LoadError::AmbiguousAdapter { vendor, api_version } => write!(
                f,
                "more than one adapter for vendor {:?} matches API version {:?}",
                vendor, api_version
            ),
            LoadError::Create => write!(f, "CreateFtdcTraderApi returned no object"),
            LoadError::MissingMethod(name) => {
                write!(f, "the adapter has no {} with the expected signature", name)
            }
            LoadError::MissingStruct(name) => write!(f, "the adapter has no layout for {}", name),
            LoadError::AlreadyStarted => write!(f, "this trader object has already been started"),
            LoadError::Unsupported => {
                write!(f, "starting a trader object is not implemented on this platform")
            }
        }
    }
}

impl std::error::Error for LoadError {}
