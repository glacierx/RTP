//! Runtime loading of vendor trader libraries that implement the `CThostFtdcTraderApi` interface.
//!
//! A library is opened at run time, its self-reported API version picks an adapter from a table
//! of adapters ([`BUILTIN`] for [`TraderLibrary::open`]; any table for
//! [`TraderLibrary::open_with`], so a caller can add adapters generated outside rtpx), and
//! objects are created and released through that adapter. One process may hold several vendor
//! libraries at once. An object can be started: a callback object is
//! registered, one front address is registered and the vendor's `Init()` runs, after which the
//! vendor reports its callbacks as [`TraderEvent`]s. A started object sends requests through its
//! `req_*` methods.
//!
//! Vendor structs are handled as unified Rust types (one per struct a request or callback carries,
//! generated from the built-in adapters' headers): each is decoded from / encoded into the C struct by
//! the layout table of the adapter in use (`Adapter::structs`), so a member one vendor build lacks is
//! simply absent there. String members are raw bytes ([`Text`]); no character-set conversion.

mod adapter;
mod error;
pub mod generated;
mod layout;
mod request;
mod spi;
pub mod sys;
mod types;
/// The unified vendor types (generated once by `dynload/tools/gen_adapter.py emit-types`).
#[path = "generated/types.rs"]
mod vendor_types;
pub mod wire;

pub use self::adapter::{select_in, Adapter, ADAPTER_LAYOUT_REV, BUILTIN};
pub use self::error::LoadError;
pub use self::layout::{find_struct, FieldKind, FieldLayout, StructLayout};
pub use self::request::ReqError;
pub use self::spi::TraderEvent;
pub use self::types::{ErrRtn, ResumeType, Rsp, Text};
pub use self::vendor_types::*;

use std::ffi::{c_char, c_void, CStr, CString};
use std::marker::PhantomData;
use std::path::Path;
use std::ptr::NonNull;
use std::sync::mpsc::Receiver;
use std::sync::Arc;

use self::adapter::{symbol_name, Resolved};

/// A loaded vendor trader library together with the adapter chosen for it.
pub struct TraderLibrary {
    lib: sys::Library,
    adapter: &'static Adapter,
    api_version: String,
}

impl TraderLibrary {
    /// `open_with(vendor, path, BUILTIN)`: only the adapters built into rtpx.
    pub fn open(vendor: &str, path: &Path) -> Result<TraderLibrary, LoadError> {
        TraderLibrary::open_with(vendor, path, BUILTIN)
    }

    /// Check the table -> load -> resolve the two entry points -> call GetApiVersion -> select
    /// the adapter by (vendor, version) from `adapters` only. A caller that wants the built-in
    /// adapters and its own passes one table holding both.
    ///
    /// In this order: an adapter in `adapters` with a `layout_rev` other than
    /// [`ADAPTER_LAYOUT_REV`] -> `AdapterRevMismatch`; no adapter of `vendor` -> `UnknownVendor`
    /// (in both cases the library is not opened); the loader refuses the file -> `Open`; an entry
    /// point missing -> `MissingSymbol`; no adapter of `vendor` whose version prefix matches ->
    /// `UnsupportedVersion` (never guessed); two or more match -> `AmbiguousAdapter`.
    ///
    /// Before an adapter is chosen, the entry-point names are taken from the adapters of
    /// `vendor` in `adapters`, first that resolves.
    pub fn open_with(
        vendor: &str,
        path: &Path,
        adapters: &[&'static Adapter],
    ) -> Result<TraderLibrary, LoadError> {
        if let Some(a) = adapters.iter().find(|a| a.layout_rev != ADAPTER_LAYOUT_REV) {
            return Err(LoadError::AdapterRevMismatch {
                id: a.id,
                found: a.layout_rev,
                expected: ADAPTER_LAYOUT_REV,
            });
        }
        let probe: Vec<&'static Adapter> = adapters.iter().copied().filter(|a| a.vendor == vendor).collect();
        if probe.is_empty() {
            return Err(LoadError::UnknownVendor { vendor: vendor.to_string() });
        }
        let lib = sys::Library::open(path).map_err(|reason| LoadError::Open {
            path: path.to_path_buf(),
            reason,
        })?;
        let resolve = |pick: fn(&Adapter) -> &'static [u8]| {
            probe
                .iter()
                .find_map(|a| lib.symbol(pick(a)))
                .ok_or(LoadError::MissingSymbol { symbol: symbol_name(pick(probe[0])) })
        };
        resolve(|a| a.sym_create)?;
        let get_version = resolve(|a| a.sym_get_api_version)?;
        // SAFETY: the symbol is the static `const char *CThostFtdcTraderApi::GetApiVersion()`,
        // which takes no arguments and returns null or a NUL-terminated string.
        let api_version = unsafe {
            let f: extern "C" fn() -> *const c_char = std::mem::transmute(get_version.as_ptr());
            let p = f();
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        };
        let adapter = select_in(adapters, vendor, &api_version)?;
        for sym in [adapter.sym_create, adapter.sym_get_api_version] {
            if lib.symbol(sym).is_none() {
                return Err(LoadError::MissingSymbol { symbol: symbol_name(sym) });
            }
        }
        Ok(TraderLibrary { lib, adapter, api_version })
    }

    /// The library's self-reported API version, verbatim.
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    pub fn adapter_id(&self) -> &'static str {
        self.adapter.id
    }

    pub fn vendor(&self) -> &'static str {
        self.adapter.vendor
    }

    /// Create one trader API object; the vendor writes its flow files under `flow_path`
    /// (a prefix: end it with a path separator to name a directory). A flow path containing
    /// a NUL byte cannot be passed and yields `Create`.
    ///
    /// Before the object is created, the requests and callbacks rtpx uses are resolved by name in the
    /// adapter's slot tables (missing or of another signature -> `MissingMethod`) and the structs they
    /// carry in its layout table (missing -> `MissingStruct`); nothing is created then.
    pub fn create_trader(&self, flow_path: &str) -> Result<TraderHandle<'_>, LoadError> {
        let c = CString::new(flow_path).map_err(|_| LoadError::Create)?;
        let resolved = Arc::new(self.adapter.resolve()?);
        // SAFETY: the adapter was selected for this library by its self-reported version.
        let raw = unsafe { self.adapter.create(&self.lib, &c)? };
        Ok(TraderHandle {
            raw: Some(raw),
            adapter: self.adapter,
            resolved,
            started: false,
            front: None,
            events: None,
            _lib: PhantomData,
        })
    }
}

/// One vendor trader API object. Released once: by `release`, or on drop.
///
/// Threads: the handle is `Send` but not `Sync`. It may be moved to another thread and used there
/// (requests, release), but is called from one thread at a time.
///
/// Releasing (by `release` or on drop) closes the event channel of a started object: after
/// `Release()` the handle drops the callback object's sender, so the receiver returned by `start`
/// yields the events already sent and then reports the channel disconnected. A callback the vendor
/// still makes after that is dropped.
pub struct TraderHandle<'a> {
    raw: Option<NonNull<c_void>>,
    adapter: &'static Adapter,
    /// Request / callback slots and struct layouts of `adapter`.
    resolved: Arc<Resolved>,
    /// `start` has run on this object.
    started: bool,
    /// The front address passed to `RegisterFront`, kept alive until the object is released.
    front: Option<CString>,
    /// The sender slot of the callback object built by `start` (taken and dropped on release).
    events: Option<&'static spi::EventSlot>,
    _lib: PhantomData<&'a TraderLibrary>,
}

// SAFETY: two members are not `Send` by themselves.
// - `raw`, the vendor's `CThostFtdcTraderApi*`: the vendor interface is used from threads other than
//   the one that created the object (the vendor runs its own threads and calls back from them; a C++
//   broker session creates the object in one place and calls its requests and `Release()` from its
//   event-loop threads). The pointer is only dereferenced through `&self` / `&mut self` / `self` of
//   this handle, and the handle is not `Sync`, so the object is called from one thread at a time,
//   whichever thread holds the handle; it is released exactly once (`release_once`).
// - `_lib`, a marker borrow of `TraderLibrary` (whose library handle is a raw pointer): the handle
//   never reaches the library through it, and the library is never unloaded (`sys::Library`), so the
//   code the object runs stays mapped wherever the handle is moved.
// Every other member is `Send` on its own (`&'static Adapter` of a `static` table, `Arc` of immutable
// slot / layout tables, `CString`, `&'static` mutex of a `Sender`).
unsafe impl Send for TraderHandle<'_> {}

impl TraderHandle<'_> {
    /// `start_with_resume(front, Quick, Quick)`.
    pub fn start(&mut self, front: &str) -> Result<Receiver<TraderEvent>, LoadError> {
        self.start_with_resume(front, ResumeType::Quick, ResumeType::Quick)
    }

    /// In the order the C++ broker session uses: RegisterSpi(null) -> RegisterSpi(spi) ->
    /// RegisterFront(front) -> SubscribePublicTopic(public) -> SubscribePrivateTopic(private) -> Init().
    /// A handle can be started once (a second call -> `LoadError::AlreadyStarted`). `front` looks
    /// like "tcp://127.0.0.1:41205".
    ///
    /// Events arrive on the returned receiver from the vendor's own threads. The callback
    /// object behind them is never freed (see the `spi` module). A `front` containing a NUL
    /// byte cannot be passed to the vendor and yields `LoadError::Create`, with nothing called.
    /// Only Linux x86-64 is implemented; elsewhere -> `LoadError::Unsupported`.
    pub fn start_with_resume(
        &mut self,
        front: &str,
        private: ResumeType,
        public: ResumeType,
    ) -> Result<Receiver<TraderEvent>, LoadError> {
        if self.started {
            return Err(LoadError::AlreadyStarted);
        }
        self.start_impl(front, self.resume_value(private), self.resume_value(public))
    }

    /// The adapter's `THOST_TE_RESUME_TYPE` value of `r`.
    fn resume_value(&self, r: ResumeType) -> i32 {
        match r {
            ResumeType::Restart => self.adapter.tert_restart,
            ResumeType::Resume => self.adapter.tert_resume,
            ResumeType::Quick => self.adapter.tert_quick,
        }
    }

    pub fn is_started(&self) -> bool {
        self.started
    }

    #[cfg(all(unix, target_arch = "x86_64"))]
    fn start_impl(&mut self, front: &str, private: i32, public: i32) -> Result<Receiver<TraderEvent>, LoadError> {
        let obj = self.raw.ok_or(LoadError::Create)?;
        let front = CString::new(front).map_err(|_| LoadError::Create)?;
        let (sender, receiver) = std::sync::mpsc::channel();
        let (spi, events) = spi::new_spi_object(self.adapter, self.resolved.clone(), sender);
        self.events = Some(events);
        let a = self.adapter;
        // SAFETY: obj is a live object of this adapter; spi is laid out for this adapter's
        // callback vtable and never freed; the front string is kept in `self.front` until the
        // object is released.
        unsafe {
            a.register_spi(obj, std::ptr::null_mut());
            a.register_spi(obj, spi);
            a.register_front(obj, front.as_ptr() as *mut c_char);
            a.subscribe_public_topic(obj, public);
            a.subscribe_private_topic(obj, private);
            a.init(obj);
        }
        self.front = Some(front);
        self.started = true;
        Ok(receiver)
    }

    #[cfg(not(all(unix, target_arch = "x86_64")))]
    fn start_impl(&mut self, _front: &str, _private: i32, _public: i32) -> Result<Receiver<TraderEvent>, LoadError> {
        Err(LoadError::Unsupported)
    }

    pub fn release(mut self) {
        self.release_once();
    }

    pub fn as_ptr(&self) -> *mut c_void {
        self.raw.map_or(std::ptr::null_mut(), NonNull::as_ptr)
    }

    /// A started object: RegisterSpi(null) then Release() (as the C++ broker session does), then the
    /// callback object's sender is taken and dropped (the event channel closes); otherwise Release()
    /// only.
    fn release_once(&mut self) {
        if let Some(obj) = self.raw.take() {
            // SAFETY: obj came from this adapter's create and is released exactly once.
            unsafe {
                if self.started {
                    self.adapter.register_spi(obj, std::ptr::null_mut());
                }
                self.adapter.release(obj)
            }
            self.front = None;
        }
        if let Some(slot) = self.events.take() {
            let sender = match slot.lock() {
                Ok(mut s) => s.take(),
                Err(poisoned) => poisoned.into_inner().take(),
            };
            drop(sender);
        }
    }
}

impl Drop for TraderHandle<'_> {
    fn drop(&mut self) {
        self.release_once();
    }
}
