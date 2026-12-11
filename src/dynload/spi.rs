//! The callback object handed to the vendor's `RegisterSpi`, built at run time.
//!
//! The vendor calls back through a C++ object of class `CThostFtdcTraderSpi`. That class has
//! no data members and no virtual destructor; its first virtual function is
//! `OnFrontConnected()`, its second `OnFrontDisconnected(int)`. rtpx builds such an object by
//! hand from the adapter's generated slot table, so no C++ is compiled.
//!
//! # Layout (Linux x86-64, Itanium C++ ABI)
//! The object's first word is its vtable pointer. The vtable is an array
//! `[offset_to_top = 0, rtti = null, slot 0, ..., slot N-1]` (N = the adapter's
//! `spi_slots.len()`), and the vtable pointer points at the "slot 0" entry. After the vtable
//! pointer the object stores one pointer to its context: the event sender (behind a `Mutex`) and the
//! slots / struct layouts resolved for the adapter when the trader object was created.
//!
//! The 32 slots rtpx handles (the three connection callbacks and [`CALLBACKS`]) hold `extern "C"`
//! functions of the callback's own shape; every other slot holds one shared empty function
//! `extern "C" fn()`. That is sound only because on this platform's calling convention the caller
//! cleans up the arguments and passes them in registers / on its own stack, so a callee that ignores
//! them does no harm. This is platform-specific: the ABI part of this module is compiled only on
//! `cfg(all(unix, target_arch = "x86_64"))`; elsewhere `TraderHandle::start` returns
//! `LoadError::Unsupported`.
//!
//! A callback's shape is one of `(this)`, `(this, int)`, `(this, T*)`, `(this, T*, RspInfo*)`,
//! `(this, T*, RspInfo*, int, bool)`, `(this, RspInfo*, int, bool)`; a slot is used only when the
//! adapter's signature for it is exactly the expected one (checked when the trader object is created).
//!
//! # Lifetime
//! A callback object, its vtable and its context are never freed once built (deliberate leak):
//! a vendor thread may still call back after `Release()`, so the memory must stay valid until
//! the process exits. The event sender inside the context is not leaked with it: the trader handle
//! takes it out and drops it when the object is released (after `Release()`), so the receiver sees
//! the channel closed once it has taken the events already sent.
//!
//! # Callbacks
//! A callback copies what the vendor passed into the unified types (a null data / `RspInfo` pointer
//! becomes `None`; an `OnRtn…` with a null data pointer sends [`TraderEvent::RtnNull`] with the
//! callback's name in place of its own event), then sends one `TraderEvent`
//! through the context of `this`. A failed send (the receiver was dropped), a sender already taken
//! (the object was released) or a poisoned lock is ignored: the event is dropped. A callback never lets a panic cross into vendor code: its whole body, decoding included,
//! runs inside `std::panic::catch_unwind`, and anything caught is dropped.

use super::types::{ErrRtn, Rsp};
use super::wire::Wire;
use super::*;

/// An event reported by the vendor through the callback object. The name is the callback's without
/// `On` (except [`TraderEvent::RtnNull`], which any `OnRtn…` sends for a null data pointer).
#[derive(Debug, Clone, PartialEq)]
pub enum TraderEvent {
    /// `OnFrontConnected()`.
    FrontConnected,
    /// `OnFrontDisconnected(int nReason)`, with the vendor's reason code.
    FrontDisconnected(i32),
    /// `OnHeartBeatWarning(int nTimeLapse)`, with the vendor's time lapse.
    HeartBeatWarning(i32),
    RspAuthenticate(Rsp<RspAuthenticateField>),
    RspUserLogin(Rsp<RspUserLoginField>),
    RspUserLogout(Rsp<UserLogoutField>),
    /// `OnRspError(RspInfo*, int, bool)`: `data` is always None.
    RspError(Rsp<()>),
    RspSettlementInfoConfirm(Rsp<SettlementInfoConfirmField>),
    RspQrySettlementInfo(Rsp<SettlementInfoField>),
    RspOrderInsert(Rsp<InputOrderField>),
    RspOrderAction(Rsp<InputOrderActionField>),
    ErrRtnOrderInsert(ErrRtn<InputOrderField>),
    ErrRtnOrderAction(ErrRtn<OrderActionField>),
    RtnOrder(OrderField),
    RtnTrade(TradeField),
    RspQryInstrument(Rsp<InstrumentField>),
    RspQryInstrumentCommissionRate(Rsp<InstrumentCommissionRateField>),
    RspQryInstrumentMarginRate(Rsp<InstrumentMarginRateField>),
    RspQryInvestor(Rsp<InvestorField>),
    RspQryInvestorPosition(Rsp<InvestorPositionField>),
    RspQryInvestorPositionDetail(Rsp<InvestorPositionDetailField>),
    RspQryInvestorPositionCombineDetail(Rsp<InvestorPositionCombineDetailField>),
    RspQryOrder(Rsp<OrderField>),
    RspQryTrade(Rsp<TradeField>),
    RspQryTradingAccount(Rsp<TradingAccountField>),
    RspQryTradingCode(Rsp<TradingCodeField>),
    RtnFromBankToFutureByBank(RspTransferField),
    RtnFromFutureToBankByBank(RspTransferField),
    RtnRepealFromBankToFutureByBank(RspRepealField),
    RtnRepealFromFutureToBankByBank(RspRepealField),
    RtnFromBankToFutureByFuture(RspTransferField),
    RtnFromFutureToBankByFuture(RspTransferField),
    /// A notification callback (`OnRtn…`) was called with a null data pointer. The payload is the
    /// callback's C name, e.g. "OnRtnOrder".
    RtnNull(&'static str),
}

/// The ABI shape of a data callback (the three connection callbacks are not in [`CALLBACKS`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    /// `(this, T*, RspInfo*, int, bool)`.
    Rsp,
    /// `(this, RspInfo*, int, bool)`; the struct is `CThostFtdcRspInfoField`.
    RspError,
    /// `(this, T*, RspInfo*)`.
    ErrRtn,
    /// `(this, T*)`.
    Rtn,
}

impl Shape {
    /// The adapter signature (`api_slots` / `spi_slots` form) of callback `name` of this shape.
    pub(super) fn signature(self, name: &str, c_struct: &str) -> String {
        const INFO: &str = "CThostFtdcRspInfoField*";
        match self {
            Shape::Rsp => format!("{name}({c_struct}*, {INFO}, int, bool)"),
            Shape::RspError => format!("{name}({INFO}, int, bool)"),
            Shape::ErrRtn => format!("{name}({c_struct}*, {INFO})"),
            Shape::Rtn => format!("{name}({c_struct}*)"),
        }
    }
}

macro_rules! callbacks {
    ($( $shape:ident $cb:ident $variant:ident $t:ty ; )*) => {
        /// The data callbacks rtpx handles: (name, shape, C struct name). Index = position in
        /// `Resolved::cb_slots`.
        pub(super) const CALLBACKS: &[(&str, Shape, &str)] = &[
            $( (stringify!($cb), Shape::$shape, <$t as Wire>::C_NAME), )*
        ];

        #[cfg(all(unix, target_arch = "x86_64"))]
        mod handlers {
            use std::ffi::{c_int, c_void};
            use super::super::types::{ErrRtn, Rsp};
            use super::super::*;
            use super::imp::{deliver, SpiObject};
            $( callbacks!(@handler $shape $cb $variant $t); )*

            /// The handler of every entry of `CALLBACKS`, in the same order, as vtable words.
            pub(in super::super) fn table() -> Vec<usize> {
                vec![ $( callbacks!(@addr $shape $cb), )* ]
            }
        }
    };
    (@handler Rsp $cb:ident $variant:ident $t:ty) => {
        #[allow(non_snake_case)]
        extern "C" fn $cb(this: *mut SpiObject, data: *const c_void, info: *const c_void, request_id: c_int, is_last: u8) {
            deliver(this, |c| Some(TraderEvent::$variant(Rsp {
                data: c.decode::<$t>(data),
                error: c.decode::<RspInfoField>(info),
                request_id,
                is_last: is_last != 0,
            })));
        }
    };
    (@handler RspError $cb:ident $variant:ident $t:ty) => {
        #[allow(non_snake_case)]
        extern "C" fn $cb(this: *mut SpiObject, info: *const c_void, request_id: c_int, is_last: u8) {
            deliver(this, |c| Some(TraderEvent::$variant(Rsp {
                data: None,
                error: c.decode::<$t>(info),
                request_id,
                is_last: is_last != 0,
            })));
        }
    };
    (@handler ErrRtn $cb:ident $variant:ident $t:ty) => {
        #[allow(non_snake_case)]
        extern "C" fn $cb(this: *mut SpiObject, data: *const c_void, info: *const c_void) {
            deliver(this, |c| Some(TraderEvent::$variant(ErrRtn {
                data: c.decode::<$t>(data),
                error: c.decode::<RspInfoField>(info),
            })));
        }
    };
    (@handler Rtn $cb:ident $variant:ident $t:ty) => {
        #[allow(non_snake_case)]
        extern "C" fn $cb(this: *mut SpiObject, data: *const c_void) {
            deliver(this, |c| {
                if data.is_null() {
                    return Some(TraderEvent::RtnNull(stringify!($cb)));
                }
                c.decode::<$t>(data).map(TraderEvent::$variant)
            });
        }
    };
    (@addr Rsp $cb:ident) => { $cb as extern "C" fn(*mut SpiObject, *const c_void, *const c_void, c_int, u8) as usize };
    (@addr RspError $cb:ident) => { $cb as extern "C" fn(*mut SpiObject, *const c_void, c_int, u8) as usize };
    (@addr ErrRtn $cb:ident) => { $cb as extern "C" fn(*mut SpiObject, *const c_void, *const c_void) as usize };
    (@addr Rtn $cb:ident) => { $cb as extern "C" fn(*mut SpiObject, *const c_void) as usize };
}

callbacks! {
    Rsp OnRspAuthenticate RspAuthenticate RspAuthenticateField;
    Rsp OnRspUserLogin RspUserLogin RspUserLoginField;
    Rsp OnRspUserLogout RspUserLogout UserLogoutField;
    RspError OnRspError RspError RspInfoField;
    Rsp OnRspSettlementInfoConfirm RspSettlementInfoConfirm SettlementInfoConfirmField;
    Rsp OnRspQrySettlementInfo RspQrySettlementInfo SettlementInfoField;
    Rsp OnRspOrderInsert RspOrderInsert InputOrderField;
    Rsp OnRspOrderAction RspOrderAction InputOrderActionField;
    ErrRtn OnErrRtnOrderInsert ErrRtnOrderInsert InputOrderField;
    ErrRtn OnErrRtnOrderAction ErrRtnOrderAction OrderActionField;
    Rtn OnRtnOrder RtnOrder OrderField;
    Rtn OnRtnTrade RtnTrade TradeField;
    Rsp OnRspQryInstrument RspQryInstrument InstrumentField;
    Rsp OnRspQryInstrumentCommissionRate RspQryInstrumentCommissionRate InstrumentCommissionRateField;
    Rsp OnRspQryInstrumentMarginRate RspQryInstrumentMarginRate InstrumentMarginRateField;
    Rsp OnRspQryInvestor RspQryInvestor InvestorField;
    Rsp OnRspQryInvestorPosition RspQryInvestorPosition InvestorPositionField;
    Rsp OnRspQryInvestorPositionDetail RspQryInvestorPositionDetail InvestorPositionDetailField;
    Rsp OnRspQryInvestorPositionCombineDetail RspQryInvestorPositionCombineDetail InvestorPositionCombineDetailField;
    Rsp OnRspQryOrder RspQryOrder OrderField;
    Rsp OnRspQryTrade RspQryTrade TradeField;
    Rsp OnRspQryTradingAccount RspQryTradingAccount TradingAccountField;
    Rsp OnRspQryTradingCode RspQryTradingCode TradingCodeField;
    Rtn OnRtnFromBankToFutureByBank RtnFromBankToFutureByBank RspTransferField;
    Rtn OnRtnFromFutureToBankByBank RtnFromFutureToBankByBank RspTransferField;
    Rtn OnRtnRepealFromBankToFutureByBank RtnRepealFromBankToFutureByBank RspRepealField;
    Rtn OnRtnRepealFromFutureToBankByBank RtnRepealFromFutureToBankByBank RspRepealField;
    Rtn OnRtnFromBankToFutureByFuture RtnFromBankToFutureByFuture RspTransferField;
    Rtn OnRtnFromFutureToBankByFuture RtnFromFutureToBankByFuture RspTransferField;
}

/// Where a callback object sends its events: the sender, until the trader handle takes it out on
/// release (`None` from then on).
pub(super) type EventSlot = std::sync::Mutex<Option<std::sync::mpsc::Sender<TraderEvent>>>;

#[cfg(all(unix, target_arch = "x86_64"))]
pub(super) use self::imp::new_spi_object;

#[cfg(all(unix, target_arch = "x86_64"))]
mod imp {
    use std::ffi::{c_int, c_void};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::mpsc::Sender;
    use std::sync::{Arc, Mutex};

    use super::super::adapter::{Adapter, Resolved};
    use super::super::wire::Wire;
    use super::{EventSlot, TraderEvent};

    /// What a callback needs: where to send (until the object is released), and the adapter's
    /// resolved layouts.
    pub(super) struct Context {
        sender: EventSlot,
        resolved: Arc<Resolved>,
    }

    impl Context {
        /// The unified value of the vendor struct at `p` (laid out by this adapter); None for null.
        pub(super) fn decode<T: Wire>(&self, p: *const c_void) -> Option<T> {
            if p.is_null() {
                return None;
            }
            let layout = self.resolved.layout(T::C_NAME)?;
            // SAFETY: the vendor passes a pointer to a live struct of this type for the duration of
            // the callback; the adapter's layout gives its size.
            let bytes = unsafe { std::slice::from_raw_parts(p as *const u8, layout.size) };
            Some(T::decode(layout, bytes))
        }
    }

    /// The hand-built `CThostFtdcTraderSpi` object.
    #[repr(C)]
    pub(super) struct SpiObject {
        /// Points at "slot 0" of the vtable array.
        vtable: *const usize,
        context: *const Context,
    }

    /// Every slot rtpx does not handle.
    extern "C" fn ignored() {}

    /// Build an event from the context of `this` and send it; never unwinds.
    pub(super) fn deliver(this: *mut SpiObject, make: impl FnOnce(&Context) -> Option<TraderEvent>) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if this.is_null() {
                return;
            }
            // SAFETY: `this` is an object built by `new_spi_object`, never freed; its context
            // pointer is set once at build time and never freed either.
            let context = unsafe { &*(*this).context };
            if let Some(event) = make(context) {
                if let Ok(sender) = context.sender.lock() {
                    // `None`: the object was released and its sender taken; the event is dropped.
                    if let Some(sender) = sender.as_ref() {
                        let _ = sender.send(event);
                    }
                }
            }
        }));
    }

    extern "C" fn on_front_connected(this: *mut SpiObject) {
        deliver(this, |_| Some(TraderEvent::FrontConnected));
    }

    extern "C" fn on_front_disconnected(this: *mut SpiObject, reason: c_int) {
        deliver(this, |_| Some(TraderEvent::FrontDisconnected(reason)));
    }

    extern "C" fn on_heart_beat_warning(this: *mut SpiObject, time_lapse: c_int) {
        deliver(this, |_| Some(TraderEvent::HeartBeatWarning(time_lapse)));
    }

    /// Build a callback object laid out for `adapter` that sends its events to `sender`; `resolved`
    /// was resolved for `adapter`. The object, its vtable and its context are leaked (see the module
    /// documentation). Also returns the context's sender slot, from which the trader handle takes the
    /// sender on release.
    pub(in super::super) fn new_spi_object(
        adapter: &Adapter,
        resolved: Arc<Resolved>,
        sender: Sender<TraderEvent>,
    ) -> (*mut c_void, &'static EventSlot) {
        let n = adapter.spi_slots.len();
        let mut table = vec![ignored as extern "C" fn() as usize; n + 2];
        table[0] = 0; // offset_to_top
        table[1] = 0; // rtti: none
        table[2 + adapter.spi_slot_on_front_connected] = on_front_connected as extern "C" fn(*mut SpiObject) as usize;
        table[2 + adapter.spi_slot_on_front_disconnected] = on_front_disconnected as extern "C" fn(*mut SpiObject, c_int) as usize;
        table[2 + adapter.spi_slot_on_heart_beat_warning] = on_heart_beat_warning as extern "C" fn(*mut SpiObject, c_int) as usize;
        for (slot, handler) in resolved.cb_slots.iter().zip(super::handlers::table()) {
            table[2 + slot] = handler;
        }
        let table: &'static mut [usize] = Box::leak(table.into_boxed_slice());
        let context: &'static Context = Box::leak(Box::new(Context { sender: Mutex::new(Some(sender)), resolved }));
        let object: &'static mut SpiObject = Box::leak(Box::new(SpiObject {
            vtable: &table[2] as *const usize,
            context: context as *const Context,
        }));
        (object as *mut SpiObject as *mut c_void, &context.sender)
    }
}
