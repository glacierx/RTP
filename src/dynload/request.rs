//! The requests rtpx sends: one `req_*` method of [`TraderHandle`] per vendor `Req…` method.
//!
//! A request encodes its unified value into a zeroed buffer of the adapter's struct size (aligned to
//! 8, allocated off the stack), calls `int Req…(T *p, int nRequestID)` through the trader object's
//! vtable slot (resolved by name when the object was created) and frees the buffer when the call
//! returns. The vendor's return value is passed back: 0 -> `Ok(())`, anything else -> `Refused`.

use std::alloc::{alloc_zeroed, dealloc, handle_alloc_error, Layout};
use std::ffi::{c_int, c_void};
use std::fmt;

use super::wire::Wire;
use super::*;

/// Why a request was not sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReqError {
    /// The handle has not been started (nothing was called).
    NotStarted,
    /// The vendor returned this non-zero value (e.g. -1 not connected, -2 / -3 flow control).
    Refused(i32),
}

impl fmt::Display for ReqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReqError::NotStarted => write!(f, "the trader object has not been started"),
            ReqError::Refused(rc) => write!(f, "the vendor refused the request (returned {})", rc),
        }
    }
}

impl std::error::Error for ReqError {}

/// The requests rtpx sends: (method name, C struct name). Index = position in `Resolved::req_slots`.
pub(super) const REQUESTS: &[(&str, &str)] = &[
    ("ReqAuthenticate", ReqAuthenticateField::C_NAME),
    ("ReqUserLogin", ReqUserLoginField::C_NAME),
    ("ReqUserLogout", UserLogoutField::C_NAME),
    ("ReqSettlementInfoConfirm", SettlementInfoConfirmField::C_NAME),
    ("ReqQrySettlementInfo", QrySettlementInfoField::C_NAME),
    ("ReqOrderInsert", InputOrderField::C_NAME),
    ("ReqOrderAction", InputOrderActionField::C_NAME),
    ("ReqQryInstrument", QryInstrumentField::C_NAME),
    ("ReqQryInstrumentCommissionRate", QryInstrumentCommissionRateField::C_NAME),
    ("ReqQryInstrumentMarginRate", QryInstrumentMarginRateField::C_NAME),
    ("ReqQryInvestorPosition", QryInvestorPositionField::C_NAME),
    ("ReqQryOrder", QryOrderField::C_NAME),
    ("ReqQryTrade", QryTradeField::C_NAME),
    ("ReqQryTradingAccount", QryTradingAccountField::C_NAME),
];

/// The adapter signature (`api_slots` form) of request `name` with struct `c_struct`.
pub(super) fn signature(name: &str, c_struct: &str) -> String {
    format!("{name}({c_struct}*, int)")
}

/// A zeroed heap buffer, freed on drop.
struct Buffer {
    ptr: *mut u8,
    layout: Layout,
}

impl Buffer {
    fn zeroed(size: usize) -> Buffer {
        let layout = Layout::from_size_align(size.max(1), 8).expect("struct size overflows a Layout");
        // SAFETY: the layout has a non-zero size.
        let ptr = unsafe { alloc_zeroed(layout) };
        if ptr.is_null() {
            handle_alloc_error(layout);
        }
        Buffer { ptr, layout }
    }

    fn bytes_mut(&mut self, len: usize) -> &mut [u8] {
        // SAFETY: ptr holds layout.size() >= len initialised (zeroed) bytes owned by this buffer.
        unsafe { std::slice::from_raw_parts_mut(self.ptr, len.min(self.layout.size())) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: allocated in `zeroed` with this layout, freed once.
        unsafe { dealloc(self.ptr, self.layout) }
    }
}

macro_rules! requests {
    ($( $index:literal $method:ident $vendor:literal $t:ty ; )*) => {
        impl TraderHandle<'_> {
            $(
                #[doc = concat!("`int ", $vendor, "(", stringify!($t), " *, int nRequestID)`.")]
                pub fn $method(&self, f: &$t, request_id: i32) -> Result<(), ReqError> {
                    debug_assert_eq!(REQUESTS[$index].0, $vendor);
                    self.request($index, f, request_id)
                }
            )*
        }
    };
}

requests! {
    0 req_authenticate "ReqAuthenticate" ReqAuthenticateField;
    1 req_user_login "ReqUserLogin" ReqUserLoginField;
    2 req_user_logout "ReqUserLogout" UserLogoutField;
    3 req_settlement_info_confirm "ReqSettlementInfoConfirm" SettlementInfoConfirmField;
    4 req_qry_settlement_info "ReqQrySettlementInfo" QrySettlementInfoField;
    5 req_order_insert "ReqOrderInsert" InputOrderField;
    6 req_order_action "ReqOrderAction" InputOrderActionField;
    7 req_qry_instrument "ReqQryInstrument" QryInstrumentField;
    8 req_qry_instrument_commission_rate "ReqQryInstrumentCommissionRate" QryInstrumentCommissionRateField;
    9 req_qry_instrument_margin_rate "ReqQryInstrumentMarginRate" QryInstrumentMarginRateField;
    10 req_qry_investor_position "ReqQryInvestorPosition" QryInvestorPositionField;
    11 req_qry_order "ReqQryOrder" QryOrderField;
    12 req_qry_trade "ReqQryTrade" QryTradeField;
    13 req_qry_trading_account "ReqQryTradingAccount" QryTradingAccountField;
}

impl TraderHandle<'_> {
    /// Encode `f` by this adapter's layout of `T` and call request `index` of [`REQUESTS`].
    fn request<T: Wire>(&self, index: usize, f: &T, request_id: i32) -> Result<(), ReqError> {
        let obj = match (self.started, self.raw) {
            (true, Some(obj)) => obj,
            _ => return Err(ReqError::NotStarted),
        };
        let layout = self
            .resolved
            .layout(T::C_NAME)
            .expect("every request struct was resolved when the trader object was created");
        let mut buf = Buffer::zeroed(layout.size);
        f.encode(layout, buf.bytes_mut(layout.size));
        let slot = self.resolved.req_slots[index];
        // SAFETY: obj is a live object of this adapter; `slot` was resolved by name and checked to
        // have the signature `int Req…(T*, int)`; the buffer outlives the call.
        let rc = unsafe {
            let vtable = *(obj.as_ptr() as *const *const *const c_void);
            let call: extern "C" fn(*mut c_void, *mut c_void, c_int) -> c_int = std::mem::transmute(*vtable.add(slot));
            call(obj.as_ptr(), buf.ptr as *mut c_void, request_id)
        };
        drop(buf);
        if rc == 0 {
            Ok(())
        } else {
            Err(ReqError::Refused(rc))
        }
    }
}
