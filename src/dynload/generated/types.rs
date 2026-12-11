// GENERATED FILE - DO NOT EDIT BY HAND. Regenerate with rtpx dynload/tools/gen_adapter.py emit-types.
// manifests: ctp-6.7.7-linux, atp-6.3.15-linux; field order: ctp-6.7.7-linux, then the other manifests' extra fields in order of first
// appearance. One type per slice struct (the parameter structs of the requests / callbacks rtpx
// calls / handles); a field absent from an adapter's layout decodes to its default and is not encoded.

use super::layout::{FieldKind, StructLayout};
use super::types::Text;
use super::wire::{self, FieldValue, Fields, Wire};

/// `CThostFtdcInputOrderActionField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InputOrderActionField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `OrderActionRef` (I32).
    pub order_action_ref: i32,
    /// `OrderRef` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_ref: Text,
    /// `RequestID` (I32).
    pub request_id: i32,
    /// `FrontID` (I32).
    pub front_id: i32,
    /// `SessionID` (I32).
    pub session_id: i32,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `OrderSysID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub order_sys_id: Text,
    /// `ActionFlag` (Char).
    pub action_flag: u8,
    /// `LimitPrice` (F64).
    pub limit_price: f64,
    /// `VolumeChange` (I32).
    pub volume_change: i32,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 16.
    pub reserve2: Text,
    /// `MacAddress` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub mac_address: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `IPAddress` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 16.
    pub ip_address: Text,
    /// `OrderMemo` (Bytes). Only in: ctp-6.7.7-linux 13.
    pub order_memo: Text,
    /// `SessionReqSeq` (I32). Only in: ctp-6.7.7-linux.
    pub session_req_seq: i32,
}

impl Wire for InputOrderActionField {
    const C_NAME: &'static str = "CThostFtdcInputOrderActionField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "OrderActionRef" => if let Some(x) = wire::get_i32(f, bytes) { v.order_action_ref = x },
                "OrderRef" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_ref = x },
                "RequestID" => if let Some(x) = wire::get_i32(f, bytes) { v.request_id = x },
                "FrontID" => if let Some(x) = wire::get_i32(f, bytes) { v.front_id = x },
                "SessionID" => if let Some(x) = wire::get_i32(f, bytes) { v.session_id = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "OrderSysID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_sys_id = x },
                "ActionFlag" => if let Some(x) = wire::get_char(f, bytes) { v.action_flag = x },
                "LimitPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.limit_price = x },
                "VolumeChange" => if let Some(x) = wire::get_i32(f, bytes) { v.volume_change = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "MacAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.mac_address = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "IPAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.ip_address = x },
                "OrderMemo" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_memo = x },
                "SessionReqSeq" => if let Some(x) = wire::get_i32(f, bytes) { v.session_req_seq = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "OrderActionRef" => wire::put_i32(f, out, self.order_action_ref),
                "OrderRef" => wire::put_bytes(f, out, &self.order_ref),
                "RequestID" => wire::put_i32(f, out, self.request_id),
                "FrontID" => wire::put_i32(f, out, self.front_id),
                "SessionID" => wire::put_i32(f, out, self.session_id),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "OrderSysID" => wire::put_bytes(f, out, &self.order_sys_id),
                "ActionFlag" => wire::put_char(f, out, self.action_flag),
                "LimitPrice" => wire::put_f64(f, out, self.limit_price),
                "VolumeChange" => wire::put_i32(f, out, self.volume_change),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "MacAddress" => wire::put_bytes(f, out, &self.mac_address),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "IPAddress" => wire::put_bytes(f, out, &self.ip_address),
                "OrderMemo" => wire::put_bytes(f, out, &self.order_memo),
                "SessionReqSeq" => wire::put_i32(f, out, self.session_req_seq),
                _ => {}
            }
        }
    }
}

impl Fields for InputOrderActionField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("OrderActionRef", FieldKind::I32),
        ("OrderRef", FieldKind::Bytes),
        ("RequestID", FieldKind::I32),
        ("FrontID", FieldKind::I32),
        ("SessionID", FieldKind::I32),
        ("ExchangeID", FieldKind::Bytes),
        ("OrderSysID", FieldKind::Bytes),
        ("ActionFlag", FieldKind::Char),
        ("LimitPrice", FieldKind::F64),
        ("VolumeChange", FieldKind::I32),
        ("UserID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("reserve2", FieldKind::Bytes),
        ("MacAddress", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
        ("IPAddress", FieldKind::Bytes),
        ("OrderMemo", FieldKind::Bytes),
        ("SessionReqSeq", FieldKind::I32),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "OrderActionRef" => Some(FieldValue::I32(self.order_action_ref)),
            "OrderRef" => Some(FieldValue::Bytes(self.order_ref.clone())),
            "RequestID" => Some(FieldValue::I32(self.request_id)),
            "FrontID" => Some(FieldValue::I32(self.front_id)),
            "SessionID" => Some(FieldValue::I32(self.session_id)),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "OrderSysID" => Some(FieldValue::Bytes(self.order_sys_id.clone())),
            "ActionFlag" => Some(FieldValue::Char(self.action_flag)),
            "LimitPrice" => Some(FieldValue::F64(self.limit_price)),
            "VolumeChange" => Some(FieldValue::I32(self.volume_change)),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "MacAddress" => Some(FieldValue::Bytes(self.mac_address.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "IPAddress" => Some(FieldValue::Bytes(self.ip_address.clone())),
            "OrderMemo" => Some(FieldValue::Bytes(self.order_memo.clone())),
            "SessionReqSeq" => Some(FieldValue::I32(self.session_req_seq)),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("OrderActionRef", FieldValue::I32(x)) => { self.order_action_ref = x; true }
            ("OrderRef", FieldValue::Bytes(x)) => { self.order_ref = x; true }
            ("RequestID", FieldValue::I32(x)) => { self.request_id = x; true }
            ("FrontID", FieldValue::I32(x)) => { self.front_id = x; true }
            ("SessionID", FieldValue::I32(x)) => { self.session_id = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("OrderSysID", FieldValue::Bytes(x)) => { self.order_sys_id = x; true }
            ("ActionFlag", FieldValue::Char(x)) => { self.action_flag = x; true }
            ("LimitPrice", FieldValue::F64(x)) => { self.limit_price = x; true }
            ("VolumeChange", FieldValue::I32(x)) => { self.volume_change = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("MacAddress", FieldValue::Bytes(x)) => { self.mac_address = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("IPAddress", FieldValue::Bytes(x)) => { self.ip_address = x; true }
            ("OrderMemo", FieldValue::Bytes(x)) => { self.order_memo = x; true }
            ("SessionReqSeq", FieldValue::I32(x)) => { self.session_req_seq = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInputOrderField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InputOrderField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `OrderRef` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_ref: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `OrderPriceType` (Char).
    pub order_price_type: u8,
    /// `Direction` (Char).
    pub direction: u8,
    /// `CombOffsetFlag` (Bytes). char[N]: ctp-6.7.7-linux 5, atp-6.3.15-linux 5.
    pub comb_offset_flag: Text,
    /// `CombHedgeFlag` (Bytes). char[N]: ctp-6.7.7-linux 5, atp-6.3.15-linux 5.
    pub comb_hedge_flag: Text,
    /// `LimitPrice` (F64).
    pub limit_price: f64,
    /// `VolumeTotalOriginal` (I32).
    pub volume_total_original: i32,
    /// `TimeCondition` (Char).
    pub time_condition: u8,
    /// `GTDDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub gtd_date: Text,
    /// `VolumeCondition` (Char).
    pub volume_condition: u8,
    /// `MinVolume` (I32).
    pub min_volume: i32,
    /// `ContingentCondition` (Char).
    pub contingent_condition: u8,
    /// `StopPrice` (F64).
    pub stop_price: f64,
    /// `ForceCloseReason` (Char).
    pub force_close_reason: u8,
    /// `IsAutoSuspend` (I32).
    pub is_auto_suspend: i32,
    /// `BusinessUnit` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub business_unit: Text,
    /// `RequestID` (I32).
    pub request_id: i32,
    /// `UserForceClose` (I32).
    pub user_force_close: i32,
    /// `IsSwapOrder` (I32).
    pub is_swap_order: i32,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
    /// `ClientID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub client_id: Text,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 16.
    pub reserve2: Text,
    /// `MacAddress` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub mac_address: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `IPAddress` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 16.
    pub ip_address: Text,
    /// `OrderMemo` (Bytes). Only in: ctp-6.7.7-linux 13.
    pub order_memo: Text,
    /// `SessionReqSeq` (I32). Only in: ctp-6.7.7-linux.
    pub session_req_seq: i32,
}

impl Wire for InputOrderField {
    const C_NAME: &'static str = "CThostFtdcInputOrderField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "OrderRef" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_ref = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "OrderPriceType" => if let Some(x) = wire::get_char(f, bytes) { v.order_price_type = x },
                "Direction" => if let Some(x) = wire::get_char(f, bytes) { v.direction = x },
                "CombOffsetFlag" => if let Some(x) = wire::get_bytes(f, bytes) { v.comb_offset_flag = x },
                "CombHedgeFlag" => if let Some(x) = wire::get_bytes(f, bytes) { v.comb_hedge_flag = x },
                "LimitPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.limit_price = x },
                "VolumeTotalOriginal" => if let Some(x) = wire::get_i32(f, bytes) { v.volume_total_original = x },
                "TimeCondition" => if let Some(x) = wire::get_char(f, bytes) { v.time_condition = x },
                "GTDDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.gtd_date = x },
                "VolumeCondition" => if let Some(x) = wire::get_char(f, bytes) { v.volume_condition = x },
                "MinVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.min_volume = x },
                "ContingentCondition" => if let Some(x) = wire::get_char(f, bytes) { v.contingent_condition = x },
                "StopPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.stop_price = x },
                "ForceCloseReason" => if let Some(x) = wire::get_char(f, bytes) { v.force_close_reason = x },
                "IsAutoSuspend" => if let Some(x) = wire::get_i32(f, bytes) { v.is_auto_suspend = x },
                "BusinessUnit" => if let Some(x) = wire::get_bytes(f, bytes) { v.business_unit = x },
                "RequestID" => if let Some(x) = wire::get_i32(f, bytes) { v.request_id = x },
                "UserForceClose" => if let Some(x) = wire::get_i32(f, bytes) { v.user_force_close = x },
                "IsSwapOrder" => if let Some(x) = wire::get_i32(f, bytes) { v.is_swap_order = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                "ClientID" => if let Some(x) = wire::get_bytes(f, bytes) { v.client_id = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "MacAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.mac_address = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "IPAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.ip_address = x },
                "OrderMemo" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_memo = x },
                "SessionReqSeq" => if let Some(x) = wire::get_i32(f, bytes) { v.session_req_seq = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "OrderRef" => wire::put_bytes(f, out, &self.order_ref),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "OrderPriceType" => wire::put_char(f, out, self.order_price_type),
                "Direction" => wire::put_char(f, out, self.direction),
                "CombOffsetFlag" => wire::put_bytes(f, out, &self.comb_offset_flag),
                "CombHedgeFlag" => wire::put_bytes(f, out, &self.comb_hedge_flag),
                "LimitPrice" => wire::put_f64(f, out, self.limit_price),
                "VolumeTotalOriginal" => wire::put_i32(f, out, self.volume_total_original),
                "TimeCondition" => wire::put_char(f, out, self.time_condition),
                "GTDDate" => wire::put_bytes(f, out, &self.gtd_date),
                "VolumeCondition" => wire::put_char(f, out, self.volume_condition),
                "MinVolume" => wire::put_i32(f, out, self.min_volume),
                "ContingentCondition" => wire::put_char(f, out, self.contingent_condition),
                "StopPrice" => wire::put_f64(f, out, self.stop_price),
                "ForceCloseReason" => wire::put_char(f, out, self.force_close_reason),
                "IsAutoSuspend" => wire::put_i32(f, out, self.is_auto_suspend),
                "BusinessUnit" => wire::put_bytes(f, out, &self.business_unit),
                "RequestID" => wire::put_i32(f, out, self.request_id),
                "UserForceClose" => wire::put_i32(f, out, self.user_force_close),
                "IsSwapOrder" => wire::put_i32(f, out, self.is_swap_order),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                "ClientID" => wire::put_bytes(f, out, &self.client_id),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "MacAddress" => wire::put_bytes(f, out, &self.mac_address),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "IPAddress" => wire::put_bytes(f, out, &self.ip_address),
                "OrderMemo" => wire::put_bytes(f, out, &self.order_memo),
                "SessionReqSeq" => wire::put_i32(f, out, self.session_req_seq),
                _ => {}
            }
        }
    }
}

impl Fields for InputOrderField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("OrderRef", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
        ("OrderPriceType", FieldKind::Char),
        ("Direction", FieldKind::Char),
        ("CombOffsetFlag", FieldKind::Bytes),
        ("CombHedgeFlag", FieldKind::Bytes),
        ("LimitPrice", FieldKind::F64),
        ("VolumeTotalOriginal", FieldKind::I32),
        ("TimeCondition", FieldKind::Char),
        ("GTDDate", FieldKind::Bytes),
        ("VolumeCondition", FieldKind::Char),
        ("MinVolume", FieldKind::I32),
        ("ContingentCondition", FieldKind::Char),
        ("StopPrice", FieldKind::F64),
        ("ForceCloseReason", FieldKind::Char),
        ("IsAutoSuspend", FieldKind::I32),
        ("BusinessUnit", FieldKind::Bytes),
        ("RequestID", FieldKind::I32),
        ("UserForceClose", FieldKind::I32),
        ("IsSwapOrder", FieldKind::I32),
        ("ExchangeID", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("AccountID", FieldKind::Bytes),
        ("CurrencyID", FieldKind::Bytes),
        ("ClientID", FieldKind::Bytes),
        ("reserve2", FieldKind::Bytes),
        ("MacAddress", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
        ("IPAddress", FieldKind::Bytes),
        ("OrderMemo", FieldKind::Bytes),
        ("SessionReqSeq", FieldKind::I32),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "OrderRef" => Some(FieldValue::Bytes(self.order_ref.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "OrderPriceType" => Some(FieldValue::Char(self.order_price_type)),
            "Direction" => Some(FieldValue::Char(self.direction)),
            "CombOffsetFlag" => Some(FieldValue::Bytes(self.comb_offset_flag.clone())),
            "CombHedgeFlag" => Some(FieldValue::Bytes(self.comb_hedge_flag.clone())),
            "LimitPrice" => Some(FieldValue::F64(self.limit_price)),
            "VolumeTotalOriginal" => Some(FieldValue::I32(self.volume_total_original)),
            "TimeCondition" => Some(FieldValue::Char(self.time_condition)),
            "GTDDate" => Some(FieldValue::Bytes(self.gtd_date.clone())),
            "VolumeCondition" => Some(FieldValue::Char(self.volume_condition)),
            "MinVolume" => Some(FieldValue::I32(self.min_volume)),
            "ContingentCondition" => Some(FieldValue::Char(self.contingent_condition)),
            "StopPrice" => Some(FieldValue::F64(self.stop_price)),
            "ForceCloseReason" => Some(FieldValue::Char(self.force_close_reason)),
            "IsAutoSuspend" => Some(FieldValue::I32(self.is_auto_suspend)),
            "BusinessUnit" => Some(FieldValue::Bytes(self.business_unit.clone())),
            "RequestID" => Some(FieldValue::I32(self.request_id)),
            "UserForceClose" => Some(FieldValue::I32(self.user_force_close)),
            "IsSwapOrder" => Some(FieldValue::I32(self.is_swap_order)),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            "ClientID" => Some(FieldValue::Bytes(self.client_id.clone())),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "MacAddress" => Some(FieldValue::Bytes(self.mac_address.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "IPAddress" => Some(FieldValue::Bytes(self.ip_address.clone())),
            "OrderMemo" => Some(FieldValue::Bytes(self.order_memo.clone())),
            "SessionReqSeq" => Some(FieldValue::I32(self.session_req_seq)),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("OrderRef", FieldValue::Bytes(x)) => { self.order_ref = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("OrderPriceType", FieldValue::Char(x)) => { self.order_price_type = x; true }
            ("Direction", FieldValue::Char(x)) => { self.direction = x; true }
            ("CombOffsetFlag", FieldValue::Bytes(x)) => { self.comb_offset_flag = x; true }
            ("CombHedgeFlag", FieldValue::Bytes(x)) => { self.comb_hedge_flag = x; true }
            ("LimitPrice", FieldValue::F64(x)) => { self.limit_price = x; true }
            ("VolumeTotalOriginal", FieldValue::I32(x)) => { self.volume_total_original = x; true }
            ("TimeCondition", FieldValue::Char(x)) => { self.time_condition = x; true }
            ("GTDDate", FieldValue::Bytes(x)) => { self.gtd_date = x; true }
            ("VolumeCondition", FieldValue::Char(x)) => { self.volume_condition = x; true }
            ("MinVolume", FieldValue::I32(x)) => { self.min_volume = x; true }
            ("ContingentCondition", FieldValue::Char(x)) => { self.contingent_condition = x; true }
            ("StopPrice", FieldValue::F64(x)) => { self.stop_price = x; true }
            ("ForceCloseReason", FieldValue::Char(x)) => { self.force_close_reason = x; true }
            ("IsAutoSuspend", FieldValue::I32(x)) => { self.is_auto_suspend = x; true }
            ("BusinessUnit", FieldValue::Bytes(x)) => { self.business_unit = x; true }
            ("RequestID", FieldValue::I32(x)) => { self.request_id = x; true }
            ("UserForceClose", FieldValue::I32(x)) => { self.user_force_close = x; true }
            ("IsSwapOrder", FieldValue::I32(x)) => { self.is_swap_order = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            ("ClientID", FieldValue::Bytes(x)) => { self.client_id = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("MacAddress", FieldValue::Bytes(x)) => { self.mac_address = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("IPAddress", FieldValue::Bytes(x)) => { self.ip_address = x; true }
            ("OrderMemo", FieldValue::Bytes(x)) => { self.order_memo = x; true }
            ("SessionReqSeq", FieldValue::I32(x)) => { self.session_req_seq = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInstrumentCommissionRateField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstrumentCommissionRateField {
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `InvestorRange` (Char).
    pub investor_range: u8,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `OpenRatioByMoney` (F64).
    pub open_ratio_by_money: f64,
    /// `OpenRatioByVolume` (F64).
    pub open_ratio_by_volume: f64,
    /// `CloseRatioByMoney` (F64).
    pub close_ratio_by_money: f64,
    /// `CloseRatioByVolume` (F64).
    pub close_ratio_by_volume: f64,
    /// `CloseTodayRatioByMoney` (F64).
    pub close_today_ratio_by_money: f64,
    /// `CloseTodayRatioByVolume` (F64).
    pub close_today_ratio_by_volume: f64,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `BizType` (Char).
    pub biz_type: u8,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for InstrumentCommissionRateField {
    const C_NAME: &'static str = "CThostFtdcInstrumentCommissionRateField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "InvestorRange" => if let Some(x) = wire::get_char(f, bytes) { v.investor_range = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "OpenRatioByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.open_ratio_by_money = x },
                "OpenRatioByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.open_ratio_by_volume = x },
                "CloseRatioByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.close_ratio_by_money = x },
                "CloseRatioByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.close_ratio_by_volume = x },
                "CloseTodayRatioByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.close_today_ratio_by_money = x },
                "CloseTodayRatioByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.close_today_ratio_by_volume = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "BizType" => if let Some(x) = wire::get_char(f, bytes) { v.biz_type = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "InvestorRange" => wire::put_char(f, out, self.investor_range),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "OpenRatioByMoney" => wire::put_f64(f, out, self.open_ratio_by_money),
                "OpenRatioByVolume" => wire::put_f64(f, out, self.open_ratio_by_volume),
                "CloseRatioByMoney" => wire::put_f64(f, out, self.close_ratio_by_money),
                "CloseRatioByVolume" => wire::put_f64(f, out, self.close_ratio_by_volume),
                "CloseTodayRatioByMoney" => wire::put_f64(f, out, self.close_today_ratio_by_money),
                "CloseTodayRatioByVolume" => wire::put_f64(f, out, self.close_today_ratio_by_volume),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "BizType" => wire::put_char(f, out, self.biz_type),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for InstrumentCommissionRateField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("reserve1", FieldKind::Bytes),
        ("InvestorRange", FieldKind::Char),
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("OpenRatioByMoney", FieldKind::F64),
        ("OpenRatioByVolume", FieldKind::F64),
        ("CloseRatioByMoney", FieldKind::F64),
        ("CloseRatioByVolume", FieldKind::F64),
        ("CloseTodayRatioByMoney", FieldKind::F64),
        ("CloseTodayRatioByVolume", FieldKind::F64),
        ("ExchangeID", FieldKind::Bytes),
        ("BizType", FieldKind::Char),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "InvestorRange" => Some(FieldValue::Char(self.investor_range)),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "OpenRatioByMoney" => Some(FieldValue::F64(self.open_ratio_by_money)),
            "OpenRatioByVolume" => Some(FieldValue::F64(self.open_ratio_by_volume)),
            "CloseRatioByMoney" => Some(FieldValue::F64(self.close_ratio_by_money)),
            "CloseRatioByVolume" => Some(FieldValue::F64(self.close_ratio_by_volume)),
            "CloseTodayRatioByMoney" => Some(FieldValue::F64(self.close_today_ratio_by_money)),
            "CloseTodayRatioByVolume" => Some(FieldValue::F64(self.close_today_ratio_by_volume)),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "BizType" => Some(FieldValue::Char(self.biz_type)),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("InvestorRange", FieldValue::Char(x)) => { self.investor_range = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("OpenRatioByMoney", FieldValue::F64(x)) => { self.open_ratio_by_money = x; true }
            ("OpenRatioByVolume", FieldValue::F64(x)) => { self.open_ratio_by_volume = x; true }
            ("CloseRatioByMoney", FieldValue::F64(x)) => { self.close_ratio_by_money = x; true }
            ("CloseRatioByVolume", FieldValue::F64(x)) => { self.close_ratio_by_volume = x; true }
            ("CloseTodayRatioByMoney", FieldValue::F64(x)) => { self.close_today_ratio_by_money = x; true }
            ("CloseTodayRatioByVolume", FieldValue::F64(x)) => { self.close_today_ratio_by_volume = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("BizType", FieldValue::Char(x)) => { self.biz_type = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInstrumentField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstrumentField {
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `InstrumentName` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub instrument_name: Text,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve2: Text,
    /// `reserve3` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve3: Text,
    /// `ProductClass` (Char).
    pub product_class: u8,
    /// `DeliveryYear` (I32).
    pub delivery_year: i32,
    /// `DeliveryMonth` (I32).
    pub delivery_month: i32,
    /// `MaxMarketOrderVolume` (I32).
    pub max_market_order_volume: i32,
    /// `MinMarketOrderVolume` (I32).
    pub min_market_order_volume: i32,
    /// `MaxLimitOrderVolume` (I32).
    pub max_limit_order_volume: i32,
    /// `MinLimitOrderVolume` (I32).
    pub min_limit_order_volume: i32,
    /// `VolumeMultiple` (I32).
    pub volume_multiple: i32,
    /// `PriceTick` (F64).
    pub price_tick: f64,
    /// `CreateDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub create_date: Text,
    /// `OpenDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub open_date: Text,
    /// `ExpireDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub expire_date: Text,
    /// `StartDelivDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub start_deliv_date: Text,
    /// `EndDelivDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub end_deliv_date: Text,
    /// `InstLifePhase` (Char).
    pub inst_life_phase: u8,
    /// `IsTrading` (I32).
    pub is_trading: i32,
    /// `PositionType` (Char).
    pub position_type: u8,
    /// `PositionDateType` (Char).
    pub position_date_type: u8,
    /// `LongMarginRatio` (F64).
    pub long_margin_ratio: f64,
    /// `ShortMarginRatio` (F64).
    pub short_margin_ratio: f64,
    /// `MaxMarginSideAlgorithm` (Char).
    pub max_margin_side_algorithm: u8,
    /// `reserve4` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve4: Text,
    /// `StrikePrice` (F64).
    pub strike_price: f64,
    /// `OptionsType` (Char).
    pub options_type: u8,
    /// `UnderlyingMultiple` (F64).
    pub underlying_multiple: f64,
    /// `CombinationType` (Char).
    pub combination_type: u8,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `ExchangeInstID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub exchange_inst_id: Text,
    /// `ProductID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub product_id: Text,
    /// `UnderlyingInstrID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub underlying_instr_id: Text,
}

impl Wire for InstrumentField {
    const C_NAME: &'static str = "CThostFtdcInstrumentField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "InstrumentName" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_name = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "reserve3" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve3 = x },
                "ProductClass" => if let Some(x) = wire::get_char(f, bytes) { v.product_class = x },
                "DeliveryYear" => if let Some(x) = wire::get_i32(f, bytes) { v.delivery_year = x },
                "DeliveryMonth" => if let Some(x) = wire::get_i32(f, bytes) { v.delivery_month = x },
                "MaxMarketOrderVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.max_market_order_volume = x },
                "MinMarketOrderVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.min_market_order_volume = x },
                "MaxLimitOrderVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.max_limit_order_volume = x },
                "MinLimitOrderVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.min_limit_order_volume = x },
                "VolumeMultiple" => if let Some(x) = wire::get_i32(f, bytes) { v.volume_multiple = x },
                "PriceTick" => if let Some(x) = wire::get_f64(f, bytes) { v.price_tick = x },
                "CreateDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.create_date = x },
                "OpenDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.open_date = x },
                "ExpireDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.expire_date = x },
                "StartDelivDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.start_deliv_date = x },
                "EndDelivDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.end_deliv_date = x },
                "InstLifePhase" => if let Some(x) = wire::get_char(f, bytes) { v.inst_life_phase = x },
                "IsTrading" => if let Some(x) = wire::get_i32(f, bytes) { v.is_trading = x },
                "PositionType" => if let Some(x) = wire::get_char(f, bytes) { v.position_type = x },
                "PositionDateType" => if let Some(x) = wire::get_char(f, bytes) { v.position_date_type = x },
                "LongMarginRatio" => if let Some(x) = wire::get_f64(f, bytes) { v.long_margin_ratio = x },
                "ShortMarginRatio" => if let Some(x) = wire::get_f64(f, bytes) { v.short_margin_ratio = x },
                "MaxMarginSideAlgorithm" => if let Some(x) = wire::get_char(f, bytes) { v.max_margin_side_algorithm = x },
                "reserve4" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve4 = x },
                "StrikePrice" => if let Some(x) = wire::get_f64(f, bytes) { v.strike_price = x },
                "OptionsType" => if let Some(x) = wire::get_char(f, bytes) { v.options_type = x },
                "UnderlyingMultiple" => if let Some(x) = wire::get_f64(f, bytes) { v.underlying_multiple = x },
                "CombinationType" => if let Some(x) = wire::get_char(f, bytes) { v.combination_type = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "ExchangeInstID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_inst_id = x },
                "ProductID" => if let Some(x) = wire::get_bytes(f, bytes) { v.product_id = x },
                "UnderlyingInstrID" => if let Some(x) = wire::get_bytes(f, bytes) { v.underlying_instr_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "InstrumentName" => wire::put_bytes(f, out, &self.instrument_name),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "reserve3" => wire::put_bytes(f, out, &self.reserve3),
                "ProductClass" => wire::put_char(f, out, self.product_class),
                "DeliveryYear" => wire::put_i32(f, out, self.delivery_year),
                "DeliveryMonth" => wire::put_i32(f, out, self.delivery_month),
                "MaxMarketOrderVolume" => wire::put_i32(f, out, self.max_market_order_volume),
                "MinMarketOrderVolume" => wire::put_i32(f, out, self.min_market_order_volume),
                "MaxLimitOrderVolume" => wire::put_i32(f, out, self.max_limit_order_volume),
                "MinLimitOrderVolume" => wire::put_i32(f, out, self.min_limit_order_volume),
                "VolumeMultiple" => wire::put_i32(f, out, self.volume_multiple),
                "PriceTick" => wire::put_f64(f, out, self.price_tick),
                "CreateDate" => wire::put_bytes(f, out, &self.create_date),
                "OpenDate" => wire::put_bytes(f, out, &self.open_date),
                "ExpireDate" => wire::put_bytes(f, out, &self.expire_date),
                "StartDelivDate" => wire::put_bytes(f, out, &self.start_deliv_date),
                "EndDelivDate" => wire::put_bytes(f, out, &self.end_deliv_date),
                "InstLifePhase" => wire::put_char(f, out, self.inst_life_phase),
                "IsTrading" => wire::put_i32(f, out, self.is_trading),
                "PositionType" => wire::put_char(f, out, self.position_type),
                "PositionDateType" => wire::put_char(f, out, self.position_date_type),
                "LongMarginRatio" => wire::put_f64(f, out, self.long_margin_ratio),
                "ShortMarginRatio" => wire::put_f64(f, out, self.short_margin_ratio),
                "MaxMarginSideAlgorithm" => wire::put_char(f, out, self.max_margin_side_algorithm),
                "reserve4" => wire::put_bytes(f, out, &self.reserve4),
                "StrikePrice" => wire::put_f64(f, out, self.strike_price),
                "OptionsType" => wire::put_char(f, out, self.options_type),
                "UnderlyingMultiple" => wire::put_f64(f, out, self.underlying_multiple),
                "CombinationType" => wire::put_char(f, out, self.combination_type),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "ExchangeInstID" => wire::put_bytes(f, out, &self.exchange_inst_id),
                "ProductID" => wire::put_bytes(f, out, &self.product_id),
                "UnderlyingInstrID" => wire::put_bytes(f, out, &self.underlying_instr_id),
                _ => {}
            }
        }
    }
}

impl Fields for InstrumentField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("reserve1", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("InstrumentName", FieldKind::Bytes),
        ("reserve2", FieldKind::Bytes),
        ("reserve3", FieldKind::Bytes),
        ("ProductClass", FieldKind::Char),
        ("DeliveryYear", FieldKind::I32),
        ("DeliveryMonth", FieldKind::I32),
        ("MaxMarketOrderVolume", FieldKind::I32),
        ("MinMarketOrderVolume", FieldKind::I32),
        ("MaxLimitOrderVolume", FieldKind::I32),
        ("MinLimitOrderVolume", FieldKind::I32),
        ("VolumeMultiple", FieldKind::I32),
        ("PriceTick", FieldKind::F64),
        ("CreateDate", FieldKind::Bytes),
        ("OpenDate", FieldKind::Bytes),
        ("ExpireDate", FieldKind::Bytes),
        ("StartDelivDate", FieldKind::Bytes),
        ("EndDelivDate", FieldKind::Bytes),
        ("InstLifePhase", FieldKind::Char),
        ("IsTrading", FieldKind::I32),
        ("PositionType", FieldKind::Char),
        ("PositionDateType", FieldKind::Char),
        ("LongMarginRatio", FieldKind::F64),
        ("ShortMarginRatio", FieldKind::F64),
        ("MaxMarginSideAlgorithm", FieldKind::Char),
        ("reserve4", FieldKind::Bytes),
        ("StrikePrice", FieldKind::F64),
        ("OptionsType", FieldKind::Char),
        ("UnderlyingMultiple", FieldKind::F64),
        ("CombinationType", FieldKind::Char),
        ("InstrumentID", FieldKind::Bytes),
        ("ExchangeInstID", FieldKind::Bytes),
        ("ProductID", FieldKind::Bytes),
        ("UnderlyingInstrID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "InstrumentName" => Some(FieldValue::Bytes(self.instrument_name.clone())),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "reserve3" => Some(FieldValue::Bytes(self.reserve3.clone())),
            "ProductClass" => Some(FieldValue::Char(self.product_class)),
            "DeliveryYear" => Some(FieldValue::I32(self.delivery_year)),
            "DeliveryMonth" => Some(FieldValue::I32(self.delivery_month)),
            "MaxMarketOrderVolume" => Some(FieldValue::I32(self.max_market_order_volume)),
            "MinMarketOrderVolume" => Some(FieldValue::I32(self.min_market_order_volume)),
            "MaxLimitOrderVolume" => Some(FieldValue::I32(self.max_limit_order_volume)),
            "MinLimitOrderVolume" => Some(FieldValue::I32(self.min_limit_order_volume)),
            "VolumeMultiple" => Some(FieldValue::I32(self.volume_multiple)),
            "PriceTick" => Some(FieldValue::F64(self.price_tick)),
            "CreateDate" => Some(FieldValue::Bytes(self.create_date.clone())),
            "OpenDate" => Some(FieldValue::Bytes(self.open_date.clone())),
            "ExpireDate" => Some(FieldValue::Bytes(self.expire_date.clone())),
            "StartDelivDate" => Some(FieldValue::Bytes(self.start_deliv_date.clone())),
            "EndDelivDate" => Some(FieldValue::Bytes(self.end_deliv_date.clone())),
            "InstLifePhase" => Some(FieldValue::Char(self.inst_life_phase)),
            "IsTrading" => Some(FieldValue::I32(self.is_trading)),
            "PositionType" => Some(FieldValue::Char(self.position_type)),
            "PositionDateType" => Some(FieldValue::Char(self.position_date_type)),
            "LongMarginRatio" => Some(FieldValue::F64(self.long_margin_ratio)),
            "ShortMarginRatio" => Some(FieldValue::F64(self.short_margin_ratio)),
            "MaxMarginSideAlgorithm" => Some(FieldValue::Char(self.max_margin_side_algorithm)),
            "reserve4" => Some(FieldValue::Bytes(self.reserve4.clone())),
            "StrikePrice" => Some(FieldValue::F64(self.strike_price)),
            "OptionsType" => Some(FieldValue::Char(self.options_type)),
            "UnderlyingMultiple" => Some(FieldValue::F64(self.underlying_multiple)),
            "CombinationType" => Some(FieldValue::Char(self.combination_type)),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "ExchangeInstID" => Some(FieldValue::Bytes(self.exchange_inst_id.clone())),
            "ProductID" => Some(FieldValue::Bytes(self.product_id.clone())),
            "UnderlyingInstrID" => Some(FieldValue::Bytes(self.underlying_instr_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("InstrumentName", FieldValue::Bytes(x)) => { self.instrument_name = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("reserve3", FieldValue::Bytes(x)) => { self.reserve3 = x; true }
            ("ProductClass", FieldValue::Char(x)) => { self.product_class = x; true }
            ("DeliveryYear", FieldValue::I32(x)) => { self.delivery_year = x; true }
            ("DeliveryMonth", FieldValue::I32(x)) => { self.delivery_month = x; true }
            ("MaxMarketOrderVolume", FieldValue::I32(x)) => { self.max_market_order_volume = x; true }
            ("MinMarketOrderVolume", FieldValue::I32(x)) => { self.min_market_order_volume = x; true }
            ("MaxLimitOrderVolume", FieldValue::I32(x)) => { self.max_limit_order_volume = x; true }
            ("MinLimitOrderVolume", FieldValue::I32(x)) => { self.min_limit_order_volume = x; true }
            ("VolumeMultiple", FieldValue::I32(x)) => { self.volume_multiple = x; true }
            ("PriceTick", FieldValue::F64(x)) => { self.price_tick = x; true }
            ("CreateDate", FieldValue::Bytes(x)) => { self.create_date = x; true }
            ("OpenDate", FieldValue::Bytes(x)) => { self.open_date = x; true }
            ("ExpireDate", FieldValue::Bytes(x)) => { self.expire_date = x; true }
            ("StartDelivDate", FieldValue::Bytes(x)) => { self.start_deliv_date = x; true }
            ("EndDelivDate", FieldValue::Bytes(x)) => { self.end_deliv_date = x; true }
            ("InstLifePhase", FieldValue::Char(x)) => { self.inst_life_phase = x; true }
            ("IsTrading", FieldValue::I32(x)) => { self.is_trading = x; true }
            ("PositionType", FieldValue::Char(x)) => { self.position_type = x; true }
            ("PositionDateType", FieldValue::Char(x)) => { self.position_date_type = x; true }
            ("LongMarginRatio", FieldValue::F64(x)) => { self.long_margin_ratio = x; true }
            ("ShortMarginRatio", FieldValue::F64(x)) => { self.short_margin_ratio = x; true }
            ("MaxMarginSideAlgorithm", FieldValue::Char(x)) => { self.max_margin_side_algorithm = x; true }
            ("reserve4", FieldValue::Bytes(x)) => { self.reserve4 = x; true }
            ("StrikePrice", FieldValue::F64(x)) => { self.strike_price = x; true }
            ("OptionsType", FieldValue::Char(x)) => { self.options_type = x; true }
            ("UnderlyingMultiple", FieldValue::F64(x)) => { self.underlying_multiple = x; true }
            ("CombinationType", FieldValue::Char(x)) => { self.combination_type = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("ExchangeInstID", FieldValue::Bytes(x)) => { self.exchange_inst_id = x; true }
            ("ProductID", FieldValue::Bytes(x)) => { self.product_id = x; true }
            ("UnderlyingInstrID", FieldValue::Bytes(x)) => { self.underlying_instr_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInstrumentMarginRateField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstrumentMarginRateField {
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `InvestorRange` (Char).
    pub investor_range: u8,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `HedgeFlag` (Char).
    pub hedge_flag: u8,
    /// `LongMarginRatioByMoney` (F64).
    pub long_margin_ratio_by_money: f64,
    /// `LongMarginRatioByVolume` (F64).
    pub long_margin_ratio_by_volume: f64,
    /// `ShortMarginRatioByMoney` (F64).
    pub short_margin_ratio_by_money: f64,
    /// `ShortMarginRatioByVolume` (F64).
    pub short_margin_ratio_by_volume: f64,
    /// `IsRelative` (I32).
    pub is_relative: i32,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for InstrumentMarginRateField {
    const C_NAME: &'static str = "CThostFtdcInstrumentMarginRateField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "InvestorRange" => if let Some(x) = wire::get_char(f, bytes) { v.investor_range = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "HedgeFlag" => if let Some(x) = wire::get_char(f, bytes) { v.hedge_flag = x },
                "LongMarginRatioByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.long_margin_ratio_by_money = x },
                "LongMarginRatioByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.long_margin_ratio_by_volume = x },
                "ShortMarginRatioByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.short_margin_ratio_by_money = x },
                "ShortMarginRatioByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.short_margin_ratio_by_volume = x },
                "IsRelative" => if let Some(x) = wire::get_i32(f, bytes) { v.is_relative = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "InvestorRange" => wire::put_char(f, out, self.investor_range),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "HedgeFlag" => wire::put_char(f, out, self.hedge_flag),
                "LongMarginRatioByMoney" => wire::put_f64(f, out, self.long_margin_ratio_by_money),
                "LongMarginRatioByVolume" => wire::put_f64(f, out, self.long_margin_ratio_by_volume),
                "ShortMarginRatioByMoney" => wire::put_f64(f, out, self.short_margin_ratio_by_money),
                "ShortMarginRatioByVolume" => wire::put_f64(f, out, self.short_margin_ratio_by_volume),
                "IsRelative" => wire::put_i32(f, out, self.is_relative),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for InstrumentMarginRateField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("reserve1", FieldKind::Bytes),
        ("InvestorRange", FieldKind::Char),
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("HedgeFlag", FieldKind::Char),
        ("LongMarginRatioByMoney", FieldKind::F64),
        ("LongMarginRatioByVolume", FieldKind::F64),
        ("ShortMarginRatioByMoney", FieldKind::F64),
        ("ShortMarginRatioByVolume", FieldKind::F64),
        ("IsRelative", FieldKind::I32),
        ("ExchangeID", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "InvestorRange" => Some(FieldValue::Char(self.investor_range)),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "HedgeFlag" => Some(FieldValue::Char(self.hedge_flag)),
            "LongMarginRatioByMoney" => Some(FieldValue::F64(self.long_margin_ratio_by_money)),
            "LongMarginRatioByVolume" => Some(FieldValue::F64(self.long_margin_ratio_by_volume)),
            "ShortMarginRatioByMoney" => Some(FieldValue::F64(self.short_margin_ratio_by_money)),
            "ShortMarginRatioByVolume" => Some(FieldValue::F64(self.short_margin_ratio_by_volume)),
            "IsRelative" => Some(FieldValue::I32(self.is_relative)),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("InvestorRange", FieldValue::Char(x)) => { self.investor_range = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("HedgeFlag", FieldValue::Char(x)) => { self.hedge_flag = x; true }
            ("LongMarginRatioByMoney", FieldValue::F64(x)) => { self.long_margin_ratio_by_money = x; true }
            ("LongMarginRatioByVolume", FieldValue::F64(x)) => { self.long_margin_ratio_by_volume = x; true }
            ("ShortMarginRatioByMoney", FieldValue::F64(x)) => { self.short_margin_ratio_by_money = x; true }
            ("ShortMarginRatioByVolume", FieldValue::F64(x)) => { self.short_margin_ratio_by_volume = x; true }
            ("IsRelative", FieldValue::I32(x)) => { self.is_relative = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInvestorField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InvestorField {
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorGroupID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_group_id: Text,
    /// `InvestorName` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 81.
    pub investor_name: Text,
    /// `IdentifiedCardType` (Char).
    pub identified_card_type: u8,
    /// `IdentifiedCardNo` (Bytes). char[N]: ctp-6.7.7-linux 51, atp-6.3.15-linux 51.
    pub identified_card_no: Text,
    /// `IsActive` (I32).
    pub is_active: i32,
    /// `Telephone` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub telephone: Text,
    /// `Address` (Bytes). char[N]: ctp-6.7.7-linux 101, atp-6.3.15-linux 101.
    pub address: Text,
    /// `OpenDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub open_date: Text,
    /// `Mobile` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub mobile: Text,
    /// `CommModelID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub comm_model_id: Text,
    /// `MarginModelID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub margin_model_id: Text,
    /// `IsOrderFreq` (Char). Only in: ctp-6.7.7-linux.
    pub is_order_freq: u8,
    /// `IsOpenVolLimit` (Char). Only in: ctp-6.7.7-linux.
    pub is_open_vol_limit: u8,
}

impl Wire for InvestorField {
    const C_NAME: &'static str = "CThostFtdcInvestorField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorGroupID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_group_id = x },
                "InvestorName" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_name = x },
                "IdentifiedCardType" => if let Some(x) = wire::get_char(f, bytes) { v.identified_card_type = x },
                "IdentifiedCardNo" => if let Some(x) = wire::get_bytes(f, bytes) { v.identified_card_no = x },
                "IsActive" => if let Some(x) = wire::get_i32(f, bytes) { v.is_active = x },
                "Telephone" => if let Some(x) = wire::get_bytes(f, bytes) { v.telephone = x },
                "Address" => if let Some(x) = wire::get_bytes(f, bytes) { v.address = x },
                "OpenDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.open_date = x },
                "Mobile" => if let Some(x) = wire::get_bytes(f, bytes) { v.mobile = x },
                "CommModelID" => if let Some(x) = wire::get_bytes(f, bytes) { v.comm_model_id = x },
                "MarginModelID" => if let Some(x) = wire::get_bytes(f, bytes) { v.margin_model_id = x },
                "IsOrderFreq" => if let Some(x) = wire::get_char(f, bytes) { v.is_order_freq = x },
                "IsOpenVolLimit" => if let Some(x) = wire::get_char(f, bytes) { v.is_open_vol_limit = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorGroupID" => wire::put_bytes(f, out, &self.investor_group_id),
                "InvestorName" => wire::put_bytes(f, out, &self.investor_name),
                "IdentifiedCardType" => wire::put_char(f, out, self.identified_card_type),
                "IdentifiedCardNo" => wire::put_bytes(f, out, &self.identified_card_no),
                "IsActive" => wire::put_i32(f, out, self.is_active),
                "Telephone" => wire::put_bytes(f, out, &self.telephone),
                "Address" => wire::put_bytes(f, out, &self.address),
                "OpenDate" => wire::put_bytes(f, out, &self.open_date),
                "Mobile" => wire::put_bytes(f, out, &self.mobile),
                "CommModelID" => wire::put_bytes(f, out, &self.comm_model_id),
                "MarginModelID" => wire::put_bytes(f, out, &self.margin_model_id),
                "IsOrderFreq" => wire::put_char(f, out, self.is_order_freq),
                "IsOpenVolLimit" => wire::put_char(f, out, self.is_open_vol_limit),
                _ => {}
            }
        }
    }
}

impl Fields for InvestorField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("InvestorID", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("InvestorGroupID", FieldKind::Bytes),
        ("InvestorName", FieldKind::Bytes),
        ("IdentifiedCardType", FieldKind::Char),
        ("IdentifiedCardNo", FieldKind::Bytes),
        ("IsActive", FieldKind::I32),
        ("Telephone", FieldKind::Bytes),
        ("Address", FieldKind::Bytes),
        ("OpenDate", FieldKind::Bytes),
        ("Mobile", FieldKind::Bytes),
        ("CommModelID", FieldKind::Bytes),
        ("MarginModelID", FieldKind::Bytes),
        ("IsOrderFreq", FieldKind::Char),
        ("IsOpenVolLimit", FieldKind::Char),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorGroupID" => Some(FieldValue::Bytes(self.investor_group_id.clone())),
            "InvestorName" => Some(FieldValue::Bytes(self.investor_name.clone())),
            "IdentifiedCardType" => Some(FieldValue::Char(self.identified_card_type)),
            "IdentifiedCardNo" => Some(FieldValue::Bytes(self.identified_card_no.clone())),
            "IsActive" => Some(FieldValue::I32(self.is_active)),
            "Telephone" => Some(FieldValue::Bytes(self.telephone.clone())),
            "Address" => Some(FieldValue::Bytes(self.address.clone())),
            "OpenDate" => Some(FieldValue::Bytes(self.open_date.clone())),
            "Mobile" => Some(FieldValue::Bytes(self.mobile.clone())),
            "CommModelID" => Some(FieldValue::Bytes(self.comm_model_id.clone())),
            "MarginModelID" => Some(FieldValue::Bytes(self.margin_model_id.clone())),
            "IsOrderFreq" => Some(FieldValue::Char(self.is_order_freq)),
            "IsOpenVolLimit" => Some(FieldValue::Char(self.is_open_vol_limit)),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorGroupID", FieldValue::Bytes(x)) => { self.investor_group_id = x; true }
            ("InvestorName", FieldValue::Bytes(x)) => { self.investor_name = x; true }
            ("IdentifiedCardType", FieldValue::Char(x)) => { self.identified_card_type = x; true }
            ("IdentifiedCardNo", FieldValue::Bytes(x)) => { self.identified_card_no = x; true }
            ("IsActive", FieldValue::I32(x)) => { self.is_active = x; true }
            ("Telephone", FieldValue::Bytes(x)) => { self.telephone = x; true }
            ("Address", FieldValue::Bytes(x)) => { self.address = x; true }
            ("OpenDate", FieldValue::Bytes(x)) => { self.open_date = x; true }
            ("Mobile", FieldValue::Bytes(x)) => { self.mobile = x; true }
            ("CommModelID", FieldValue::Bytes(x)) => { self.comm_model_id = x; true }
            ("MarginModelID", FieldValue::Bytes(x)) => { self.margin_model_id = x; true }
            ("IsOrderFreq", FieldValue::Char(x)) => { self.is_order_freq = x; true }
            ("IsOpenVolLimit", FieldValue::Char(x)) => { self.is_open_vol_limit = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInvestorPositionCombineDetailField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InvestorPositionCombineDetailField {
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `OpenDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub open_date: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `ComTradeID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub com_trade_id: Text,
    /// `TradeID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub trade_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `HedgeFlag` (Char).
    pub hedge_flag: u8,
    /// `Direction` (Char).
    pub direction: u8,
    /// `TotalAmt` (I32).
    pub total_amt: i32,
    /// `Margin` (F64).
    pub margin: f64,
    /// `ExchMargin` (F64).
    pub exch_margin: f64,
    /// `MarginRateByMoney` (F64).
    pub margin_rate_by_money: f64,
    /// `MarginRateByVolume` (F64).
    pub margin_rate_by_volume: f64,
    /// `LegID` (I32).
    pub leg_id: i32,
    /// `LegMultiple` (I32).
    pub leg_multiple: i32,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve2: Text,
    /// `TradeGroupID` (I32).
    pub trade_group_id: i32,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `CombInstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub comb_instrument_id: Text,
}

impl Wire for InvestorPositionCombineDetailField {
    const C_NAME: &'static str = "CThostFtdcInvestorPositionCombineDetailField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "OpenDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.open_date = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "ComTradeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.com_trade_id = x },
                "TradeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "HedgeFlag" => if let Some(x) = wire::get_char(f, bytes) { v.hedge_flag = x },
                "Direction" => if let Some(x) = wire::get_char(f, bytes) { v.direction = x },
                "TotalAmt" => if let Some(x) = wire::get_i32(f, bytes) { v.total_amt = x },
                "Margin" => if let Some(x) = wire::get_f64(f, bytes) { v.margin = x },
                "ExchMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.exch_margin = x },
                "MarginRateByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.margin_rate_by_money = x },
                "MarginRateByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.margin_rate_by_volume = x },
                "LegID" => if let Some(x) = wire::get_i32(f, bytes) { v.leg_id = x },
                "LegMultiple" => if let Some(x) = wire::get_i32(f, bytes) { v.leg_multiple = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "TradeGroupID" => if let Some(x) = wire::get_i32(f, bytes) { v.trade_group_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "CombInstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.comb_instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "OpenDate" => wire::put_bytes(f, out, &self.open_date),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "ComTradeID" => wire::put_bytes(f, out, &self.com_trade_id),
                "TradeID" => wire::put_bytes(f, out, &self.trade_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "HedgeFlag" => wire::put_char(f, out, self.hedge_flag),
                "Direction" => wire::put_char(f, out, self.direction),
                "TotalAmt" => wire::put_i32(f, out, self.total_amt),
                "Margin" => wire::put_f64(f, out, self.margin),
                "ExchMargin" => wire::put_f64(f, out, self.exch_margin),
                "MarginRateByMoney" => wire::put_f64(f, out, self.margin_rate_by_money),
                "MarginRateByVolume" => wire::put_f64(f, out, self.margin_rate_by_volume),
                "LegID" => wire::put_i32(f, out, self.leg_id),
                "LegMultiple" => wire::put_i32(f, out, self.leg_multiple),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "TradeGroupID" => wire::put_i32(f, out, self.trade_group_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "CombInstrumentID" => wire::put_bytes(f, out, &self.comb_instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for InvestorPositionCombineDetailField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("TradingDay", FieldKind::Bytes),
        ("OpenDate", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("ComTradeID", FieldKind::Bytes),
        ("TradeID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("HedgeFlag", FieldKind::Char),
        ("Direction", FieldKind::Char),
        ("TotalAmt", FieldKind::I32),
        ("Margin", FieldKind::F64),
        ("ExchMargin", FieldKind::F64),
        ("MarginRateByMoney", FieldKind::F64),
        ("MarginRateByVolume", FieldKind::F64),
        ("LegID", FieldKind::I32),
        ("LegMultiple", FieldKind::I32),
        ("reserve2", FieldKind::Bytes),
        ("TradeGroupID", FieldKind::I32),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
        ("CombInstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "OpenDate" => Some(FieldValue::Bytes(self.open_date.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "ComTradeID" => Some(FieldValue::Bytes(self.com_trade_id.clone())),
            "TradeID" => Some(FieldValue::Bytes(self.trade_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "HedgeFlag" => Some(FieldValue::Char(self.hedge_flag)),
            "Direction" => Some(FieldValue::Char(self.direction)),
            "TotalAmt" => Some(FieldValue::I32(self.total_amt)),
            "Margin" => Some(FieldValue::F64(self.margin)),
            "ExchMargin" => Some(FieldValue::F64(self.exch_margin)),
            "MarginRateByMoney" => Some(FieldValue::F64(self.margin_rate_by_money)),
            "MarginRateByVolume" => Some(FieldValue::F64(self.margin_rate_by_volume)),
            "LegID" => Some(FieldValue::I32(self.leg_id)),
            "LegMultiple" => Some(FieldValue::I32(self.leg_multiple)),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "TradeGroupID" => Some(FieldValue::I32(self.trade_group_id)),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "CombInstrumentID" => Some(FieldValue::Bytes(self.comb_instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("OpenDate", FieldValue::Bytes(x)) => { self.open_date = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("ComTradeID", FieldValue::Bytes(x)) => { self.com_trade_id = x; true }
            ("TradeID", FieldValue::Bytes(x)) => { self.trade_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("HedgeFlag", FieldValue::Char(x)) => { self.hedge_flag = x; true }
            ("Direction", FieldValue::Char(x)) => { self.direction = x; true }
            ("TotalAmt", FieldValue::I32(x)) => { self.total_amt = x; true }
            ("Margin", FieldValue::F64(x)) => { self.margin = x; true }
            ("ExchMargin", FieldValue::F64(x)) => { self.exch_margin = x; true }
            ("MarginRateByMoney", FieldValue::F64(x)) => { self.margin_rate_by_money = x; true }
            ("MarginRateByVolume", FieldValue::F64(x)) => { self.margin_rate_by_volume = x; true }
            ("LegID", FieldValue::I32(x)) => { self.leg_id = x; true }
            ("LegMultiple", FieldValue::I32(x)) => { self.leg_multiple = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("TradeGroupID", FieldValue::I32(x)) => { self.trade_group_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("CombInstrumentID", FieldValue::Bytes(x)) => { self.comb_instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInvestorPositionDetailField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InvestorPositionDetailField {
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `HedgeFlag` (Char).
    pub hedge_flag: u8,
    /// `Direction` (Char).
    pub direction: u8,
    /// `OpenDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub open_date: Text,
    /// `TradeID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub trade_id: Text,
    /// `Volume` (I32).
    pub volume: i32,
    /// `OpenPrice` (F64).
    pub open_price: f64,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `TradeType` (Char).
    pub trade_type: u8,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve2: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `CloseProfitByDate` (F64).
    pub close_profit_by_date: f64,
    /// `CloseProfitByTrade` (F64).
    pub close_profit_by_trade: f64,
    /// `PositionProfitByDate` (F64).
    pub position_profit_by_date: f64,
    /// `PositionProfitByTrade` (F64).
    pub position_profit_by_trade: f64,
    /// `Margin` (F64).
    pub margin: f64,
    /// `ExchMargin` (F64).
    pub exch_margin: f64,
    /// `MarginRateByMoney` (F64).
    pub margin_rate_by_money: f64,
    /// `MarginRateByVolume` (F64).
    pub margin_rate_by_volume: f64,
    /// `LastSettlementPrice` (F64).
    pub last_settlement_price: f64,
    /// `SettlementPrice` (F64).
    pub settlement_price: f64,
    /// `CloseVolume` (I32).
    pub close_volume: i32,
    /// `CloseAmount` (F64).
    pub close_amount: f64,
    /// `TimeFirstVolume` (I32).
    pub time_first_volume: i32,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `SpecPosiType` (Char). Only in: ctp-6.7.7-linux.
    pub spec_posi_type: u8,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `CombInstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub comb_instrument_id: Text,
}

impl Wire for InvestorPositionDetailField {
    const C_NAME: &'static str = "CThostFtdcInvestorPositionDetailField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "HedgeFlag" => if let Some(x) = wire::get_char(f, bytes) { v.hedge_flag = x },
                "Direction" => if let Some(x) = wire::get_char(f, bytes) { v.direction = x },
                "OpenDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.open_date = x },
                "TradeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_id = x },
                "Volume" => if let Some(x) = wire::get_i32(f, bytes) { v.volume = x },
                "OpenPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.open_price = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "TradeType" => if let Some(x) = wire::get_char(f, bytes) { v.trade_type = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "CloseProfitByDate" => if let Some(x) = wire::get_f64(f, bytes) { v.close_profit_by_date = x },
                "CloseProfitByTrade" => if let Some(x) = wire::get_f64(f, bytes) { v.close_profit_by_trade = x },
                "PositionProfitByDate" => if let Some(x) = wire::get_f64(f, bytes) { v.position_profit_by_date = x },
                "PositionProfitByTrade" => if let Some(x) = wire::get_f64(f, bytes) { v.position_profit_by_trade = x },
                "Margin" => if let Some(x) = wire::get_f64(f, bytes) { v.margin = x },
                "ExchMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.exch_margin = x },
                "MarginRateByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.margin_rate_by_money = x },
                "MarginRateByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.margin_rate_by_volume = x },
                "LastSettlementPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.last_settlement_price = x },
                "SettlementPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.settlement_price = x },
                "CloseVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.close_volume = x },
                "CloseAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.close_amount = x },
                "TimeFirstVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.time_first_volume = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "SpecPosiType" => if let Some(x) = wire::get_char(f, bytes) { v.spec_posi_type = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "CombInstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.comb_instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "HedgeFlag" => wire::put_char(f, out, self.hedge_flag),
                "Direction" => wire::put_char(f, out, self.direction),
                "OpenDate" => wire::put_bytes(f, out, &self.open_date),
                "TradeID" => wire::put_bytes(f, out, &self.trade_id),
                "Volume" => wire::put_i32(f, out, self.volume),
                "OpenPrice" => wire::put_f64(f, out, self.open_price),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "TradeType" => wire::put_char(f, out, self.trade_type),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "CloseProfitByDate" => wire::put_f64(f, out, self.close_profit_by_date),
                "CloseProfitByTrade" => wire::put_f64(f, out, self.close_profit_by_trade),
                "PositionProfitByDate" => wire::put_f64(f, out, self.position_profit_by_date),
                "PositionProfitByTrade" => wire::put_f64(f, out, self.position_profit_by_trade),
                "Margin" => wire::put_f64(f, out, self.margin),
                "ExchMargin" => wire::put_f64(f, out, self.exch_margin),
                "MarginRateByMoney" => wire::put_f64(f, out, self.margin_rate_by_money),
                "MarginRateByVolume" => wire::put_f64(f, out, self.margin_rate_by_volume),
                "LastSettlementPrice" => wire::put_f64(f, out, self.last_settlement_price),
                "SettlementPrice" => wire::put_f64(f, out, self.settlement_price),
                "CloseVolume" => wire::put_i32(f, out, self.close_volume),
                "CloseAmount" => wire::put_f64(f, out, self.close_amount),
                "TimeFirstVolume" => wire::put_i32(f, out, self.time_first_volume),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "SpecPosiType" => wire::put_char(f, out, self.spec_posi_type),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "CombInstrumentID" => wire::put_bytes(f, out, &self.comb_instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for InvestorPositionDetailField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("reserve1", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("HedgeFlag", FieldKind::Char),
        ("Direction", FieldKind::Char),
        ("OpenDate", FieldKind::Bytes),
        ("TradeID", FieldKind::Bytes),
        ("Volume", FieldKind::I32),
        ("OpenPrice", FieldKind::F64),
        ("TradingDay", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("TradeType", FieldKind::Char),
        ("reserve2", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("CloseProfitByDate", FieldKind::F64),
        ("CloseProfitByTrade", FieldKind::F64),
        ("PositionProfitByDate", FieldKind::F64),
        ("PositionProfitByTrade", FieldKind::F64),
        ("Margin", FieldKind::F64),
        ("ExchMargin", FieldKind::F64),
        ("MarginRateByMoney", FieldKind::F64),
        ("MarginRateByVolume", FieldKind::F64),
        ("LastSettlementPrice", FieldKind::F64),
        ("SettlementPrice", FieldKind::F64),
        ("CloseVolume", FieldKind::I32),
        ("CloseAmount", FieldKind::F64),
        ("TimeFirstVolume", FieldKind::I32),
        ("InvestUnitID", FieldKind::Bytes),
        ("SpecPosiType", FieldKind::Char),
        ("InstrumentID", FieldKind::Bytes),
        ("CombInstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "HedgeFlag" => Some(FieldValue::Char(self.hedge_flag)),
            "Direction" => Some(FieldValue::Char(self.direction)),
            "OpenDate" => Some(FieldValue::Bytes(self.open_date.clone())),
            "TradeID" => Some(FieldValue::Bytes(self.trade_id.clone())),
            "Volume" => Some(FieldValue::I32(self.volume)),
            "OpenPrice" => Some(FieldValue::F64(self.open_price)),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "TradeType" => Some(FieldValue::Char(self.trade_type)),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "CloseProfitByDate" => Some(FieldValue::F64(self.close_profit_by_date)),
            "CloseProfitByTrade" => Some(FieldValue::F64(self.close_profit_by_trade)),
            "PositionProfitByDate" => Some(FieldValue::F64(self.position_profit_by_date)),
            "PositionProfitByTrade" => Some(FieldValue::F64(self.position_profit_by_trade)),
            "Margin" => Some(FieldValue::F64(self.margin)),
            "ExchMargin" => Some(FieldValue::F64(self.exch_margin)),
            "MarginRateByMoney" => Some(FieldValue::F64(self.margin_rate_by_money)),
            "MarginRateByVolume" => Some(FieldValue::F64(self.margin_rate_by_volume)),
            "LastSettlementPrice" => Some(FieldValue::F64(self.last_settlement_price)),
            "SettlementPrice" => Some(FieldValue::F64(self.settlement_price)),
            "CloseVolume" => Some(FieldValue::I32(self.close_volume)),
            "CloseAmount" => Some(FieldValue::F64(self.close_amount)),
            "TimeFirstVolume" => Some(FieldValue::I32(self.time_first_volume)),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "SpecPosiType" => Some(FieldValue::Char(self.spec_posi_type)),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "CombInstrumentID" => Some(FieldValue::Bytes(self.comb_instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("HedgeFlag", FieldValue::Char(x)) => { self.hedge_flag = x; true }
            ("Direction", FieldValue::Char(x)) => { self.direction = x; true }
            ("OpenDate", FieldValue::Bytes(x)) => { self.open_date = x; true }
            ("TradeID", FieldValue::Bytes(x)) => { self.trade_id = x; true }
            ("Volume", FieldValue::I32(x)) => { self.volume = x; true }
            ("OpenPrice", FieldValue::F64(x)) => { self.open_price = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("TradeType", FieldValue::Char(x)) => { self.trade_type = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("CloseProfitByDate", FieldValue::F64(x)) => { self.close_profit_by_date = x; true }
            ("CloseProfitByTrade", FieldValue::F64(x)) => { self.close_profit_by_trade = x; true }
            ("PositionProfitByDate", FieldValue::F64(x)) => { self.position_profit_by_date = x; true }
            ("PositionProfitByTrade", FieldValue::F64(x)) => { self.position_profit_by_trade = x; true }
            ("Margin", FieldValue::F64(x)) => { self.margin = x; true }
            ("ExchMargin", FieldValue::F64(x)) => { self.exch_margin = x; true }
            ("MarginRateByMoney", FieldValue::F64(x)) => { self.margin_rate_by_money = x; true }
            ("MarginRateByVolume", FieldValue::F64(x)) => { self.margin_rate_by_volume = x; true }
            ("LastSettlementPrice", FieldValue::F64(x)) => { self.last_settlement_price = x; true }
            ("SettlementPrice", FieldValue::F64(x)) => { self.settlement_price = x; true }
            ("CloseVolume", FieldValue::I32(x)) => { self.close_volume = x; true }
            ("CloseAmount", FieldValue::F64(x)) => { self.close_amount = x; true }
            ("TimeFirstVolume", FieldValue::I32(x)) => { self.time_first_volume = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("SpecPosiType", FieldValue::Char(x)) => { self.spec_posi_type = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("CombInstrumentID", FieldValue::Bytes(x)) => { self.comb_instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcInvestorPositionField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InvestorPositionField {
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `PosiDirection` (Char).
    pub posi_direction: u8,
    /// `HedgeFlag` (Char).
    pub hedge_flag: u8,
    /// `PositionDate` (Char).
    pub position_date: u8,
    /// `YdPosition` (I32).
    pub yd_position: i32,
    /// `Position` (I32).
    pub position: i32,
    /// `LongFrozen` (I32).
    pub long_frozen: i32,
    /// `ShortFrozen` (I32).
    pub short_frozen: i32,
    /// `LongFrozenAmount` (F64).
    pub long_frozen_amount: f64,
    /// `ShortFrozenAmount` (F64).
    pub short_frozen_amount: f64,
    /// `OpenVolume` (I32).
    pub open_volume: i32,
    /// `CloseVolume` (I32).
    pub close_volume: i32,
    /// `OpenAmount` (F64).
    pub open_amount: f64,
    /// `CloseAmount` (F64).
    pub close_amount: f64,
    /// `PositionCost` (F64).
    pub position_cost: f64,
    /// `PreMargin` (F64).
    pub pre_margin: f64,
    /// `UseMargin` (F64).
    pub use_margin: f64,
    /// `FrozenMargin` (F64).
    pub frozen_margin: f64,
    /// `FrozenCash` (F64).
    pub frozen_cash: f64,
    /// `FrozenCommission` (F64).
    pub frozen_commission: f64,
    /// `CashIn` (F64).
    pub cash_in: f64,
    /// `Commission` (F64).
    pub commission: f64,
    /// `CloseProfit` (F64).
    pub close_profit: f64,
    /// `PositionProfit` (F64).
    pub position_profit: f64,
    /// `PreSettlementPrice` (F64).
    pub pre_settlement_price: f64,
    /// `SettlementPrice` (F64).
    pub settlement_price: f64,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `OpenCost` (F64).
    pub open_cost: f64,
    /// `ExchangeMargin` (F64).
    pub exchange_margin: f64,
    /// `CombPosition` (I32).
    pub comb_position: i32,
    /// `CombLongFrozen` (I32).
    pub comb_long_frozen: i32,
    /// `CombShortFrozen` (I32).
    pub comb_short_frozen: i32,
    /// `CloseProfitByDate` (F64).
    pub close_profit_by_date: f64,
    /// `CloseProfitByTrade` (F64).
    pub close_profit_by_trade: f64,
    /// `TodayPosition` (I32).
    pub today_position: i32,
    /// `MarginRateByMoney` (F64).
    pub margin_rate_by_money: f64,
    /// `MarginRateByVolume` (F64).
    pub margin_rate_by_volume: f64,
    /// `StrikeFrozen` (I32).
    pub strike_frozen: i32,
    /// `StrikeFrozenAmount` (F64).
    pub strike_frozen_amount: f64,
    /// `AbandonFrozen` (I32).
    pub abandon_frozen: i32,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `YdStrikeFrozen` (I32).
    pub yd_strike_frozen: i32,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `PositionCostOffset` (F64).
    pub position_cost_offset: f64,
    /// `TasPosition` (I32). Only in: ctp-6.7.7-linux.
    pub tas_position: i32,
    /// `TasPositionCost` (F64). Only in: ctp-6.7.7-linux.
    pub tas_position_cost: f64,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for InvestorPositionField {
    const C_NAME: &'static str = "CThostFtdcInvestorPositionField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "PosiDirection" => if let Some(x) = wire::get_char(f, bytes) { v.posi_direction = x },
                "HedgeFlag" => if let Some(x) = wire::get_char(f, bytes) { v.hedge_flag = x },
                "PositionDate" => if let Some(x) = wire::get_char(f, bytes) { v.position_date = x },
                "YdPosition" => if let Some(x) = wire::get_i32(f, bytes) { v.yd_position = x },
                "Position" => if let Some(x) = wire::get_i32(f, bytes) { v.position = x },
                "LongFrozen" => if let Some(x) = wire::get_i32(f, bytes) { v.long_frozen = x },
                "ShortFrozen" => if let Some(x) = wire::get_i32(f, bytes) { v.short_frozen = x },
                "LongFrozenAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.long_frozen_amount = x },
                "ShortFrozenAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.short_frozen_amount = x },
                "OpenVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.open_volume = x },
                "CloseVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.close_volume = x },
                "OpenAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.open_amount = x },
                "CloseAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.close_amount = x },
                "PositionCost" => if let Some(x) = wire::get_f64(f, bytes) { v.position_cost = x },
                "PreMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_margin = x },
                "UseMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.use_margin = x },
                "FrozenMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.frozen_margin = x },
                "FrozenCash" => if let Some(x) = wire::get_f64(f, bytes) { v.frozen_cash = x },
                "FrozenCommission" => if let Some(x) = wire::get_f64(f, bytes) { v.frozen_commission = x },
                "CashIn" => if let Some(x) = wire::get_f64(f, bytes) { v.cash_in = x },
                "Commission" => if let Some(x) = wire::get_f64(f, bytes) { v.commission = x },
                "CloseProfit" => if let Some(x) = wire::get_f64(f, bytes) { v.close_profit = x },
                "PositionProfit" => if let Some(x) = wire::get_f64(f, bytes) { v.position_profit = x },
                "PreSettlementPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_settlement_price = x },
                "SettlementPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.settlement_price = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "OpenCost" => if let Some(x) = wire::get_f64(f, bytes) { v.open_cost = x },
                "ExchangeMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.exchange_margin = x },
                "CombPosition" => if let Some(x) = wire::get_i32(f, bytes) { v.comb_position = x },
                "CombLongFrozen" => if let Some(x) = wire::get_i32(f, bytes) { v.comb_long_frozen = x },
                "CombShortFrozen" => if let Some(x) = wire::get_i32(f, bytes) { v.comb_short_frozen = x },
                "CloseProfitByDate" => if let Some(x) = wire::get_f64(f, bytes) { v.close_profit_by_date = x },
                "CloseProfitByTrade" => if let Some(x) = wire::get_f64(f, bytes) { v.close_profit_by_trade = x },
                "TodayPosition" => if let Some(x) = wire::get_i32(f, bytes) { v.today_position = x },
                "MarginRateByMoney" => if let Some(x) = wire::get_f64(f, bytes) { v.margin_rate_by_money = x },
                "MarginRateByVolume" => if let Some(x) = wire::get_f64(f, bytes) { v.margin_rate_by_volume = x },
                "StrikeFrozen" => if let Some(x) = wire::get_i32(f, bytes) { v.strike_frozen = x },
                "StrikeFrozenAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.strike_frozen_amount = x },
                "AbandonFrozen" => if let Some(x) = wire::get_i32(f, bytes) { v.abandon_frozen = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "YdStrikeFrozen" => if let Some(x) = wire::get_i32(f, bytes) { v.yd_strike_frozen = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "PositionCostOffset" => if let Some(x) = wire::get_f64(f, bytes) { v.position_cost_offset = x },
                "TasPosition" => if let Some(x) = wire::get_i32(f, bytes) { v.tas_position = x },
                "TasPositionCost" => if let Some(x) = wire::get_f64(f, bytes) { v.tas_position_cost = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "PosiDirection" => wire::put_char(f, out, self.posi_direction),
                "HedgeFlag" => wire::put_char(f, out, self.hedge_flag),
                "PositionDate" => wire::put_char(f, out, self.position_date),
                "YdPosition" => wire::put_i32(f, out, self.yd_position),
                "Position" => wire::put_i32(f, out, self.position),
                "LongFrozen" => wire::put_i32(f, out, self.long_frozen),
                "ShortFrozen" => wire::put_i32(f, out, self.short_frozen),
                "LongFrozenAmount" => wire::put_f64(f, out, self.long_frozen_amount),
                "ShortFrozenAmount" => wire::put_f64(f, out, self.short_frozen_amount),
                "OpenVolume" => wire::put_i32(f, out, self.open_volume),
                "CloseVolume" => wire::put_i32(f, out, self.close_volume),
                "OpenAmount" => wire::put_f64(f, out, self.open_amount),
                "CloseAmount" => wire::put_f64(f, out, self.close_amount),
                "PositionCost" => wire::put_f64(f, out, self.position_cost),
                "PreMargin" => wire::put_f64(f, out, self.pre_margin),
                "UseMargin" => wire::put_f64(f, out, self.use_margin),
                "FrozenMargin" => wire::put_f64(f, out, self.frozen_margin),
                "FrozenCash" => wire::put_f64(f, out, self.frozen_cash),
                "FrozenCommission" => wire::put_f64(f, out, self.frozen_commission),
                "CashIn" => wire::put_f64(f, out, self.cash_in),
                "Commission" => wire::put_f64(f, out, self.commission),
                "CloseProfit" => wire::put_f64(f, out, self.close_profit),
                "PositionProfit" => wire::put_f64(f, out, self.position_profit),
                "PreSettlementPrice" => wire::put_f64(f, out, self.pre_settlement_price),
                "SettlementPrice" => wire::put_f64(f, out, self.settlement_price),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "OpenCost" => wire::put_f64(f, out, self.open_cost),
                "ExchangeMargin" => wire::put_f64(f, out, self.exchange_margin),
                "CombPosition" => wire::put_i32(f, out, self.comb_position),
                "CombLongFrozen" => wire::put_i32(f, out, self.comb_long_frozen),
                "CombShortFrozen" => wire::put_i32(f, out, self.comb_short_frozen),
                "CloseProfitByDate" => wire::put_f64(f, out, self.close_profit_by_date),
                "CloseProfitByTrade" => wire::put_f64(f, out, self.close_profit_by_trade),
                "TodayPosition" => wire::put_i32(f, out, self.today_position),
                "MarginRateByMoney" => wire::put_f64(f, out, self.margin_rate_by_money),
                "MarginRateByVolume" => wire::put_f64(f, out, self.margin_rate_by_volume),
                "StrikeFrozen" => wire::put_i32(f, out, self.strike_frozen),
                "StrikeFrozenAmount" => wire::put_f64(f, out, self.strike_frozen_amount),
                "AbandonFrozen" => wire::put_i32(f, out, self.abandon_frozen),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "YdStrikeFrozen" => wire::put_i32(f, out, self.yd_strike_frozen),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "PositionCostOffset" => wire::put_f64(f, out, self.position_cost_offset),
                "TasPosition" => wire::put_i32(f, out, self.tas_position),
                "TasPositionCost" => wire::put_f64(f, out, self.tas_position_cost),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for InvestorPositionField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("reserve1", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("PosiDirection", FieldKind::Char),
        ("HedgeFlag", FieldKind::Char),
        ("PositionDate", FieldKind::Char),
        ("YdPosition", FieldKind::I32),
        ("Position", FieldKind::I32),
        ("LongFrozen", FieldKind::I32),
        ("ShortFrozen", FieldKind::I32),
        ("LongFrozenAmount", FieldKind::F64),
        ("ShortFrozenAmount", FieldKind::F64),
        ("OpenVolume", FieldKind::I32),
        ("CloseVolume", FieldKind::I32),
        ("OpenAmount", FieldKind::F64),
        ("CloseAmount", FieldKind::F64),
        ("PositionCost", FieldKind::F64),
        ("PreMargin", FieldKind::F64),
        ("UseMargin", FieldKind::F64),
        ("FrozenMargin", FieldKind::F64),
        ("FrozenCash", FieldKind::F64),
        ("FrozenCommission", FieldKind::F64),
        ("CashIn", FieldKind::F64),
        ("Commission", FieldKind::F64),
        ("CloseProfit", FieldKind::F64),
        ("PositionProfit", FieldKind::F64),
        ("PreSettlementPrice", FieldKind::F64),
        ("SettlementPrice", FieldKind::F64),
        ("TradingDay", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("OpenCost", FieldKind::F64),
        ("ExchangeMargin", FieldKind::F64),
        ("CombPosition", FieldKind::I32),
        ("CombLongFrozen", FieldKind::I32),
        ("CombShortFrozen", FieldKind::I32),
        ("CloseProfitByDate", FieldKind::F64),
        ("CloseProfitByTrade", FieldKind::F64),
        ("TodayPosition", FieldKind::I32),
        ("MarginRateByMoney", FieldKind::F64),
        ("MarginRateByVolume", FieldKind::F64),
        ("StrikeFrozen", FieldKind::I32),
        ("StrikeFrozenAmount", FieldKind::F64),
        ("AbandonFrozen", FieldKind::I32),
        ("ExchangeID", FieldKind::Bytes),
        ("YdStrikeFrozen", FieldKind::I32),
        ("InvestUnitID", FieldKind::Bytes),
        ("PositionCostOffset", FieldKind::F64),
        ("TasPosition", FieldKind::I32),
        ("TasPositionCost", FieldKind::F64),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "PosiDirection" => Some(FieldValue::Char(self.posi_direction)),
            "HedgeFlag" => Some(FieldValue::Char(self.hedge_flag)),
            "PositionDate" => Some(FieldValue::Char(self.position_date)),
            "YdPosition" => Some(FieldValue::I32(self.yd_position)),
            "Position" => Some(FieldValue::I32(self.position)),
            "LongFrozen" => Some(FieldValue::I32(self.long_frozen)),
            "ShortFrozen" => Some(FieldValue::I32(self.short_frozen)),
            "LongFrozenAmount" => Some(FieldValue::F64(self.long_frozen_amount)),
            "ShortFrozenAmount" => Some(FieldValue::F64(self.short_frozen_amount)),
            "OpenVolume" => Some(FieldValue::I32(self.open_volume)),
            "CloseVolume" => Some(FieldValue::I32(self.close_volume)),
            "OpenAmount" => Some(FieldValue::F64(self.open_amount)),
            "CloseAmount" => Some(FieldValue::F64(self.close_amount)),
            "PositionCost" => Some(FieldValue::F64(self.position_cost)),
            "PreMargin" => Some(FieldValue::F64(self.pre_margin)),
            "UseMargin" => Some(FieldValue::F64(self.use_margin)),
            "FrozenMargin" => Some(FieldValue::F64(self.frozen_margin)),
            "FrozenCash" => Some(FieldValue::F64(self.frozen_cash)),
            "FrozenCommission" => Some(FieldValue::F64(self.frozen_commission)),
            "CashIn" => Some(FieldValue::F64(self.cash_in)),
            "Commission" => Some(FieldValue::F64(self.commission)),
            "CloseProfit" => Some(FieldValue::F64(self.close_profit)),
            "PositionProfit" => Some(FieldValue::F64(self.position_profit)),
            "PreSettlementPrice" => Some(FieldValue::F64(self.pre_settlement_price)),
            "SettlementPrice" => Some(FieldValue::F64(self.settlement_price)),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "OpenCost" => Some(FieldValue::F64(self.open_cost)),
            "ExchangeMargin" => Some(FieldValue::F64(self.exchange_margin)),
            "CombPosition" => Some(FieldValue::I32(self.comb_position)),
            "CombLongFrozen" => Some(FieldValue::I32(self.comb_long_frozen)),
            "CombShortFrozen" => Some(FieldValue::I32(self.comb_short_frozen)),
            "CloseProfitByDate" => Some(FieldValue::F64(self.close_profit_by_date)),
            "CloseProfitByTrade" => Some(FieldValue::F64(self.close_profit_by_trade)),
            "TodayPosition" => Some(FieldValue::I32(self.today_position)),
            "MarginRateByMoney" => Some(FieldValue::F64(self.margin_rate_by_money)),
            "MarginRateByVolume" => Some(FieldValue::F64(self.margin_rate_by_volume)),
            "StrikeFrozen" => Some(FieldValue::I32(self.strike_frozen)),
            "StrikeFrozenAmount" => Some(FieldValue::F64(self.strike_frozen_amount)),
            "AbandonFrozen" => Some(FieldValue::I32(self.abandon_frozen)),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "YdStrikeFrozen" => Some(FieldValue::I32(self.yd_strike_frozen)),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "PositionCostOffset" => Some(FieldValue::F64(self.position_cost_offset)),
            "TasPosition" => Some(FieldValue::I32(self.tas_position)),
            "TasPositionCost" => Some(FieldValue::F64(self.tas_position_cost)),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("PosiDirection", FieldValue::Char(x)) => { self.posi_direction = x; true }
            ("HedgeFlag", FieldValue::Char(x)) => { self.hedge_flag = x; true }
            ("PositionDate", FieldValue::Char(x)) => { self.position_date = x; true }
            ("YdPosition", FieldValue::I32(x)) => { self.yd_position = x; true }
            ("Position", FieldValue::I32(x)) => { self.position = x; true }
            ("LongFrozen", FieldValue::I32(x)) => { self.long_frozen = x; true }
            ("ShortFrozen", FieldValue::I32(x)) => { self.short_frozen = x; true }
            ("LongFrozenAmount", FieldValue::F64(x)) => { self.long_frozen_amount = x; true }
            ("ShortFrozenAmount", FieldValue::F64(x)) => { self.short_frozen_amount = x; true }
            ("OpenVolume", FieldValue::I32(x)) => { self.open_volume = x; true }
            ("CloseVolume", FieldValue::I32(x)) => { self.close_volume = x; true }
            ("OpenAmount", FieldValue::F64(x)) => { self.open_amount = x; true }
            ("CloseAmount", FieldValue::F64(x)) => { self.close_amount = x; true }
            ("PositionCost", FieldValue::F64(x)) => { self.position_cost = x; true }
            ("PreMargin", FieldValue::F64(x)) => { self.pre_margin = x; true }
            ("UseMargin", FieldValue::F64(x)) => { self.use_margin = x; true }
            ("FrozenMargin", FieldValue::F64(x)) => { self.frozen_margin = x; true }
            ("FrozenCash", FieldValue::F64(x)) => { self.frozen_cash = x; true }
            ("FrozenCommission", FieldValue::F64(x)) => { self.frozen_commission = x; true }
            ("CashIn", FieldValue::F64(x)) => { self.cash_in = x; true }
            ("Commission", FieldValue::F64(x)) => { self.commission = x; true }
            ("CloseProfit", FieldValue::F64(x)) => { self.close_profit = x; true }
            ("PositionProfit", FieldValue::F64(x)) => { self.position_profit = x; true }
            ("PreSettlementPrice", FieldValue::F64(x)) => { self.pre_settlement_price = x; true }
            ("SettlementPrice", FieldValue::F64(x)) => { self.settlement_price = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("OpenCost", FieldValue::F64(x)) => { self.open_cost = x; true }
            ("ExchangeMargin", FieldValue::F64(x)) => { self.exchange_margin = x; true }
            ("CombPosition", FieldValue::I32(x)) => { self.comb_position = x; true }
            ("CombLongFrozen", FieldValue::I32(x)) => { self.comb_long_frozen = x; true }
            ("CombShortFrozen", FieldValue::I32(x)) => { self.comb_short_frozen = x; true }
            ("CloseProfitByDate", FieldValue::F64(x)) => { self.close_profit_by_date = x; true }
            ("CloseProfitByTrade", FieldValue::F64(x)) => { self.close_profit_by_trade = x; true }
            ("TodayPosition", FieldValue::I32(x)) => { self.today_position = x; true }
            ("MarginRateByMoney", FieldValue::F64(x)) => { self.margin_rate_by_money = x; true }
            ("MarginRateByVolume", FieldValue::F64(x)) => { self.margin_rate_by_volume = x; true }
            ("StrikeFrozen", FieldValue::I32(x)) => { self.strike_frozen = x; true }
            ("StrikeFrozenAmount", FieldValue::F64(x)) => { self.strike_frozen_amount = x; true }
            ("AbandonFrozen", FieldValue::I32(x)) => { self.abandon_frozen = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("YdStrikeFrozen", FieldValue::I32(x)) => { self.yd_strike_frozen = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("PositionCostOffset", FieldValue::F64(x)) => { self.position_cost_offset = x; true }
            ("TasPosition", FieldValue::I32(x)) => { self.tas_position = x; true }
            ("TasPositionCost", FieldValue::F64(x)) => { self.tas_position_cost = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcOrderActionField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrderActionField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `OrderActionRef` (I32).
    pub order_action_ref: i32,
    /// `OrderRef` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_ref: Text,
    /// `RequestID` (I32).
    pub request_id: i32,
    /// `FrontID` (I32).
    pub front_id: i32,
    /// `SessionID` (I32).
    pub session_id: i32,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `OrderSysID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub order_sys_id: Text,
    /// `ActionFlag` (Char).
    pub action_flag: u8,
    /// `LimitPrice` (F64).
    pub limit_price: f64,
    /// `VolumeChange` (I32).
    pub volume_change: i32,
    /// `ActionDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub action_date: Text,
    /// `ActionTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub action_time: Text,
    /// `TraderID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub trader_id: Text,
    /// `InstallID` (I32).
    pub install_id: i32,
    /// `OrderLocalID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_local_id: Text,
    /// `ActionLocalID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub action_local_id: Text,
    /// `ParticipantID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub participant_id: Text,
    /// `ClientID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub client_id: Text,
    /// `BusinessUnit` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub business_unit: Text,
    /// `OrderActionStatus` (Char).
    pub order_action_status: u8,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `StatusMsg` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 81.
    pub status_msg: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `BranchID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub branch_id: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 16.
    pub reserve2: Text,
    /// `MacAddress` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub mac_address: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `IPAddress` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 16.
    pub ip_address: Text,
    /// `OrderMemo` (Bytes). Only in: ctp-6.7.7-linux 13.
    pub order_memo: Text,
    /// `SessionReqSeq` (I32). Only in: ctp-6.7.7-linux.
    pub session_req_seq: i32,
}

impl Wire for OrderActionField {
    const C_NAME: &'static str = "CThostFtdcOrderActionField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "OrderActionRef" => if let Some(x) = wire::get_i32(f, bytes) { v.order_action_ref = x },
                "OrderRef" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_ref = x },
                "RequestID" => if let Some(x) = wire::get_i32(f, bytes) { v.request_id = x },
                "FrontID" => if let Some(x) = wire::get_i32(f, bytes) { v.front_id = x },
                "SessionID" => if let Some(x) = wire::get_i32(f, bytes) { v.session_id = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "OrderSysID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_sys_id = x },
                "ActionFlag" => if let Some(x) = wire::get_char(f, bytes) { v.action_flag = x },
                "LimitPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.limit_price = x },
                "VolumeChange" => if let Some(x) = wire::get_i32(f, bytes) { v.volume_change = x },
                "ActionDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.action_date = x },
                "ActionTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.action_time = x },
                "TraderID" => if let Some(x) = wire::get_bytes(f, bytes) { v.trader_id = x },
                "InstallID" => if let Some(x) = wire::get_i32(f, bytes) { v.install_id = x },
                "OrderLocalID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_local_id = x },
                "ActionLocalID" => if let Some(x) = wire::get_bytes(f, bytes) { v.action_local_id = x },
                "ParticipantID" => if let Some(x) = wire::get_bytes(f, bytes) { v.participant_id = x },
                "ClientID" => if let Some(x) = wire::get_bytes(f, bytes) { v.client_id = x },
                "BusinessUnit" => if let Some(x) = wire::get_bytes(f, bytes) { v.business_unit = x },
                "OrderActionStatus" => if let Some(x) = wire::get_char(f, bytes) { v.order_action_status = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "StatusMsg" => if let Some(x) = wire::get_bytes(f, bytes) { v.status_msg = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "BranchID" => if let Some(x) = wire::get_bytes(f, bytes) { v.branch_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "MacAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.mac_address = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "IPAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.ip_address = x },
                "OrderMemo" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_memo = x },
                "SessionReqSeq" => if let Some(x) = wire::get_i32(f, bytes) { v.session_req_seq = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "OrderActionRef" => wire::put_i32(f, out, self.order_action_ref),
                "OrderRef" => wire::put_bytes(f, out, &self.order_ref),
                "RequestID" => wire::put_i32(f, out, self.request_id),
                "FrontID" => wire::put_i32(f, out, self.front_id),
                "SessionID" => wire::put_i32(f, out, self.session_id),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "OrderSysID" => wire::put_bytes(f, out, &self.order_sys_id),
                "ActionFlag" => wire::put_char(f, out, self.action_flag),
                "LimitPrice" => wire::put_f64(f, out, self.limit_price),
                "VolumeChange" => wire::put_i32(f, out, self.volume_change),
                "ActionDate" => wire::put_bytes(f, out, &self.action_date),
                "ActionTime" => wire::put_bytes(f, out, &self.action_time),
                "TraderID" => wire::put_bytes(f, out, &self.trader_id),
                "InstallID" => wire::put_i32(f, out, self.install_id),
                "OrderLocalID" => wire::put_bytes(f, out, &self.order_local_id),
                "ActionLocalID" => wire::put_bytes(f, out, &self.action_local_id),
                "ParticipantID" => wire::put_bytes(f, out, &self.participant_id),
                "ClientID" => wire::put_bytes(f, out, &self.client_id),
                "BusinessUnit" => wire::put_bytes(f, out, &self.business_unit),
                "OrderActionStatus" => wire::put_char(f, out, self.order_action_status),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "StatusMsg" => wire::put_bytes(f, out, &self.status_msg),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "BranchID" => wire::put_bytes(f, out, &self.branch_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "MacAddress" => wire::put_bytes(f, out, &self.mac_address),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "IPAddress" => wire::put_bytes(f, out, &self.ip_address),
                "OrderMemo" => wire::put_bytes(f, out, &self.order_memo),
                "SessionReqSeq" => wire::put_i32(f, out, self.session_req_seq),
                _ => {}
            }
        }
    }
}

impl Fields for OrderActionField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("OrderActionRef", FieldKind::I32),
        ("OrderRef", FieldKind::Bytes),
        ("RequestID", FieldKind::I32),
        ("FrontID", FieldKind::I32),
        ("SessionID", FieldKind::I32),
        ("ExchangeID", FieldKind::Bytes),
        ("OrderSysID", FieldKind::Bytes),
        ("ActionFlag", FieldKind::Char),
        ("LimitPrice", FieldKind::F64),
        ("VolumeChange", FieldKind::I32),
        ("ActionDate", FieldKind::Bytes),
        ("ActionTime", FieldKind::Bytes),
        ("TraderID", FieldKind::Bytes),
        ("InstallID", FieldKind::I32),
        ("OrderLocalID", FieldKind::Bytes),
        ("ActionLocalID", FieldKind::Bytes),
        ("ParticipantID", FieldKind::Bytes),
        ("ClientID", FieldKind::Bytes),
        ("BusinessUnit", FieldKind::Bytes),
        ("OrderActionStatus", FieldKind::Char),
        ("UserID", FieldKind::Bytes),
        ("StatusMsg", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("BranchID", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("reserve2", FieldKind::Bytes),
        ("MacAddress", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
        ("IPAddress", FieldKind::Bytes),
        ("OrderMemo", FieldKind::Bytes),
        ("SessionReqSeq", FieldKind::I32),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "OrderActionRef" => Some(FieldValue::I32(self.order_action_ref)),
            "OrderRef" => Some(FieldValue::Bytes(self.order_ref.clone())),
            "RequestID" => Some(FieldValue::I32(self.request_id)),
            "FrontID" => Some(FieldValue::I32(self.front_id)),
            "SessionID" => Some(FieldValue::I32(self.session_id)),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "OrderSysID" => Some(FieldValue::Bytes(self.order_sys_id.clone())),
            "ActionFlag" => Some(FieldValue::Char(self.action_flag)),
            "LimitPrice" => Some(FieldValue::F64(self.limit_price)),
            "VolumeChange" => Some(FieldValue::I32(self.volume_change)),
            "ActionDate" => Some(FieldValue::Bytes(self.action_date.clone())),
            "ActionTime" => Some(FieldValue::Bytes(self.action_time.clone())),
            "TraderID" => Some(FieldValue::Bytes(self.trader_id.clone())),
            "InstallID" => Some(FieldValue::I32(self.install_id)),
            "OrderLocalID" => Some(FieldValue::Bytes(self.order_local_id.clone())),
            "ActionLocalID" => Some(FieldValue::Bytes(self.action_local_id.clone())),
            "ParticipantID" => Some(FieldValue::Bytes(self.participant_id.clone())),
            "ClientID" => Some(FieldValue::Bytes(self.client_id.clone())),
            "BusinessUnit" => Some(FieldValue::Bytes(self.business_unit.clone())),
            "OrderActionStatus" => Some(FieldValue::Char(self.order_action_status)),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "StatusMsg" => Some(FieldValue::Bytes(self.status_msg.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "BranchID" => Some(FieldValue::Bytes(self.branch_id.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "MacAddress" => Some(FieldValue::Bytes(self.mac_address.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "IPAddress" => Some(FieldValue::Bytes(self.ip_address.clone())),
            "OrderMemo" => Some(FieldValue::Bytes(self.order_memo.clone())),
            "SessionReqSeq" => Some(FieldValue::I32(self.session_req_seq)),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("OrderActionRef", FieldValue::I32(x)) => { self.order_action_ref = x; true }
            ("OrderRef", FieldValue::Bytes(x)) => { self.order_ref = x; true }
            ("RequestID", FieldValue::I32(x)) => { self.request_id = x; true }
            ("FrontID", FieldValue::I32(x)) => { self.front_id = x; true }
            ("SessionID", FieldValue::I32(x)) => { self.session_id = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("OrderSysID", FieldValue::Bytes(x)) => { self.order_sys_id = x; true }
            ("ActionFlag", FieldValue::Char(x)) => { self.action_flag = x; true }
            ("LimitPrice", FieldValue::F64(x)) => { self.limit_price = x; true }
            ("VolumeChange", FieldValue::I32(x)) => { self.volume_change = x; true }
            ("ActionDate", FieldValue::Bytes(x)) => { self.action_date = x; true }
            ("ActionTime", FieldValue::Bytes(x)) => { self.action_time = x; true }
            ("TraderID", FieldValue::Bytes(x)) => { self.trader_id = x; true }
            ("InstallID", FieldValue::I32(x)) => { self.install_id = x; true }
            ("OrderLocalID", FieldValue::Bytes(x)) => { self.order_local_id = x; true }
            ("ActionLocalID", FieldValue::Bytes(x)) => { self.action_local_id = x; true }
            ("ParticipantID", FieldValue::Bytes(x)) => { self.participant_id = x; true }
            ("ClientID", FieldValue::Bytes(x)) => { self.client_id = x; true }
            ("BusinessUnit", FieldValue::Bytes(x)) => { self.business_unit = x; true }
            ("OrderActionStatus", FieldValue::Char(x)) => { self.order_action_status = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("StatusMsg", FieldValue::Bytes(x)) => { self.status_msg = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("BranchID", FieldValue::Bytes(x)) => { self.branch_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("MacAddress", FieldValue::Bytes(x)) => { self.mac_address = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("IPAddress", FieldValue::Bytes(x)) => { self.ip_address = x; true }
            ("OrderMemo", FieldValue::Bytes(x)) => { self.order_memo = x; true }
            ("SessionReqSeq", FieldValue::I32(x)) => { self.session_req_seq = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcOrderField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrderField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `OrderRef` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_ref: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `OrderPriceType` (Char).
    pub order_price_type: u8,
    /// `Direction` (Char).
    pub direction: u8,
    /// `CombOffsetFlag` (Bytes). char[N]: ctp-6.7.7-linux 5, atp-6.3.15-linux 5.
    pub comb_offset_flag: Text,
    /// `CombHedgeFlag` (Bytes). char[N]: ctp-6.7.7-linux 5, atp-6.3.15-linux 5.
    pub comb_hedge_flag: Text,
    /// `LimitPrice` (F64).
    pub limit_price: f64,
    /// `VolumeTotalOriginal` (I32).
    pub volume_total_original: i32,
    /// `TimeCondition` (Char).
    pub time_condition: u8,
    /// `GTDDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub gtd_date: Text,
    /// `VolumeCondition` (Char).
    pub volume_condition: u8,
    /// `MinVolume` (I32).
    pub min_volume: i32,
    /// `ContingentCondition` (Char).
    pub contingent_condition: u8,
    /// `StopPrice` (F64).
    pub stop_price: f64,
    /// `ForceCloseReason` (Char).
    pub force_close_reason: u8,
    /// `IsAutoSuspend` (I32).
    pub is_auto_suspend: i32,
    /// `BusinessUnit` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub business_unit: Text,
    /// `RequestID` (I32).
    pub request_id: i32,
    /// `OrderLocalID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_local_id: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `ParticipantID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub participant_id: Text,
    /// `ClientID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub client_id: Text,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve2: Text,
    /// `TraderID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub trader_id: Text,
    /// `InstallID` (I32).
    pub install_id: i32,
    /// `OrderSubmitStatus` (Char).
    pub order_submit_status: u8,
    /// `NotifySequence` (I32).
    pub notify_sequence: i32,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `OrderSysID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub order_sys_id: Text,
    /// `OrderSource` (Char).
    pub order_source: u8,
    /// `OrderStatus` (Char).
    pub order_status: u8,
    /// `OrderType` (Char).
    pub order_type: u8,
    /// `VolumeTraded` (I32).
    pub volume_traded: i32,
    /// `VolumeTotal` (I32).
    pub volume_total: i32,
    /// `InsertDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub insert_date: Text,
    /// `InsertTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub insert_time: Text,
    /// `ActiveTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub active_time: Text,
    /// `SuspendTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub suspend_time: Text,
    /// `UpdateTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub update_time: Text,
    /// `CancelTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub cancel_time: Text,
    /// `ActiveTraderID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub active_trader_id: Text,
    /// `ClearingPartID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub clearing_part_id: Text,
    /// `SequenceNo` (I32).
    pub sequence_no: i32,
    /// `FrontID` (I32).
    pub front_id: i32,
    /// `SessionID` (I32).
    pub session_id: i32,
    /// `UserProductInfo` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub user_product_info: Text,
    /// `StatusMsg` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 81.
    pub status_msg: Text,
    /// `UserForceClose` (I32).
    pub user_force_close: i32,
    /// `ActiveUserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub active_user_id: Text,
    /// `BrokerOrderSeq` (I32).
    pub broker_order_seq: i32,
    /// `RelativeOrderSysID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub relative_order_sys_id: Text,
    /// `ZCETotalTradedVolume` (I32).
    pub zce_total_traded_volume: i32,
    /// `IsSwapOrder` (I32).
    pub is_swap_order: i32,
    /// `BranchID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub branch_id: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
    /// `reserve3` (Bytes). Only in: ctp-6.7.7-linux 16.
    pub reserve3: Text,
    /// `MacAddress` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub mac_address: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `ExchangeInstID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub exchange_inst_id: Text,
    /// `IPAddress` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 16.
    pub ip_address: Text,
    /// `OrderMemo` (Bytes). Only in: ctp-6.7.7-linux 13.
    pub order_memo: Text,
    /// `SessionReqSeq` (I32). Only in: ctp-6.7.7-linux.
    pub session_req_seq: i32,
}

impl Wire for OrderField {
    const C_NAME: &'static str = "CThostFtdcOrderField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "OrderRef" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_ref = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "OrderPriceType" => if let Some(x) = wire::get_char(f, bytes) { v.order_price_type = x },
                "Direction" => if let Some(x) = wire::get_char(f, bytes) { v.direction = x },
                "CombOffsetFlag" => if let Some(x) = wire::get_bytes(f, bytes) { v.comb_offset_flag = x },
                "CombHedgeFlag" => if let Some(x) = wire::get_bytes(f, bytes) { v.comb_hedge_flag = x },
                "LimitPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.limit_price = x },
                "VolumeTotalOriginal" => if let Some(x) = wire::get_i32(f, bytes) { v.volume_total_original = x },
                "TimeCondition" => if let Some(x) = wire::get_char(f, bytes) { v.time_condition = x },
                "GTDDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.gtd_date = x },
                "VolumeCondition" => if let Some(x) = wire::get_char(f, bytes) { v.volume_condition = x },
                "MinVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.min_volume = x },
                "ContingentCondition" => if let Some(x) = wire::get_char(f, bytes) { v.contingent_condition = x },
                "StopPrice" => if let Some(x) = wire::get_f64(f, bytes) { v.stop_price = x },
                "ForceCloseReason" => if let Some(x) = wire::get_char(f, bytes) { v.force_close_reason = x },
                "IsAutoSuspend" => if let Some(x) = wire::get_i32(f, bytes) { v.is_auto_suspend = x },
                "BusinessUnit" => if let Some(x) = wire::get_bytes(f, bytes) { v.business_unit = x },
                "RequestID" => if let Some(x) = wire::get_i32(f, bytes) { v.request_id = x },
                "OrderLocalID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_local_id = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "ParticipantID" => if let Some(x) = wire::get_bytes(f, bytes) { v.participant_id = x },
                "ClientID" => if let Some(x) = wire::get_bytes(f, bytes) { v.client_id = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "TraderID" => if let Some(x) = wire::get_bytes(f, bytes) { v.trader_id = x },
                "InstallID" => if let Some(x) = wire::get_i32(f, bytes) { v.install_id = x },
                "OrderSubmitStatus" => if let Some(x) = wire::get_char(f, bytes) { v.order_submit_status = x },
                "NotifySequence" => if let Some(x) = wire::get_i32(f, bytes) { v.notify_sequence = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "OrderSysID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_sys_id = x },
                "OrderSource" => if let Some(x) = wire::get_char(f, bytes) { v.order_source = x },
                "OrderStatus" => if let Some(x) = wire::get_char(f, bytes) { v.order_status = x },
                "OrderType" => if let Some(x) = wire::get_char(f, bytes) { v.order_type = x },
                "VolumeTraded" => if let Some(x) = wire::get_i32(f, bytes) { v.volume_traded = x },
                "VolumeTotal" => if let Some(x) = wire::get_i32(f, bytes) { v.volume_total = x },
                "InsertDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.insert_date = x },
                "InsertTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.insert_time = x },
                "ActiveTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.active_time = x },
                "SuspendTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.suspend_time = x },
                "UpdateTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.update_time = x },
                "CancelTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.cancel_time = x },
                "ActiveTraderID" => if let Some(x) = wire::get_bytes(f, bytes) { v.active_trader_id = x },
                "ClearingPartID" => if let Some(x) = wire::get_bytes(f, bytes) { v.clearing_part_id = x },
                "SequenceNo" => if let Some(x) = wire::get_i32(f, bytes) { v.sequence_no = x },
                "FrontID" => if let Some(x) = wire::get_i32(f, bytes) { v.front_id = x },
                "SessionID" => if let Some(x) = wire::get_i32(f, bytes) { v.session_id = x },
                "UserProductInfo" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_product_info = x },
                "StatusMsg" => if let Some(x) = wire::get_bytes(f, bytes) { v.status_msg = x },
                "UserForceClose" => if let Some(x) = wire::get_i32(f, bytes) { v.user_force_close = x },
                "ActiveUserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.active_user_id = x },
                "BrokerOrderSeq" => if let Some(x) = wire::get_i32(f, bytes) { v.broker_order_seq = x },
                "RelativeOrderSysID" => if let Some(x) = wire::get_bytes(f, bytes) { v.relative_order_sys_id = x },
                "ZCETotalTradedVolume" => if let Some(x) = wire::get_i32(f, bytes) { v.zce_total_traded_volume = x },
                "IsSwapOrder" => if let Some(x) = wire::get_i32(f, bytes) { v.is_swap_order = x },
                "BranchID" => if let Some(x) = wire::get_bytes(f, bytes) { v.branch_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                "reserve3" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve3 = x },
                "MacAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.mac_address = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "ExchangeInstID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_inst_id = x },
                "IPAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.ip_address = x },
                "OrderMemo" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_memo = x },
                "SessionReqSeq" => if let Some(x) = wire::get_i32(f, bytes) { v.session_req_seq = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "OrderRef" => wire::put_bytes(f, out, &self.order_ref),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "OrderPriceType" => wire::put_char(f, out, self.order_price_type),
                "Direction" => wire::put_char(f, out, self.direction),
                "CombOffsetFlag" => wire::put_bytes(f, out, &self.comb_offset_flag),
                "CombHedgeFlag" => wire::put_bytes(f, out, &self.comb_hedge_flag),
                "LimitPrice" => wire::put_f64(f, out, self.limit_price),
                "VolumeTotalOriginal" => wire::put_i32(f, out, self.volume_total_original),
                "TimeCondition" => wire::put_char(f, out, self.time_condition),
                "GTDDate" => wire::put_bytes(f, out, &self.gtd_date),
                "VolumeCondition" => wire::put_char(f, out, self.volume_condition),
                "MinVolume" => wire::put_i32(f, out, self.min_volume),
                "ContingentCondition" => wire::put_char(f, out, self.contingent_condition),
                "StopPrice" => wire::put_f64(f, out, self.stop_price),
                "ForceCloseReason" => wire::put_char(f, out, self.force_close_reason),
                "IsAutoSuspend" => wire::put_i32(f, out, self.is_auto_suspend),
                "BusinessUnit" => wire::put_bytes(f, out, &self.business_unit),
                "RequestID" => wire::put_i32(f, out, self.request_id),
                "OrderLocalID" => wire::put_bytes(f, out, &self.order_local_id),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "ParticipantID" => wire::put_bytes(f, out, &self.participant_id),
                "ClientID" => wire::put_bytes(f, out, &self.client_id),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "TraderID" => wire::put_bytes(f, out, &self.trader_id),
                "InstallID" => wire::put_i32(f, out, self.install_id),
                "OrderSubmitStatus" => wire::put_char(f, out, self.order_submit_status),
                "NotifySequence" => wire::put_i32(f, out, self.notify_sequence),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "OrderSysID" => wire::put_bytes(f, out, &self.order_sys_id),
                "OrderSource" => wire::put_char(f, out, self.order_source),
                "OrderStatus" => wire::put_char(f, out, self.order_status),
                "OrderType" => wire::put_char(f, out, self.order_type),
                "VolumeTraded" => wire::put_i32(f, out, self.volume_traded),
                "VolumeTotal" => wire::put_i32(f, out, self.volume_total),
                "InsertDate" => wire::put_bytes(f, out, &self.insert_date),
                "InsertTime" => wire::put_bytes(f, out, &self.insert_time),
                "ActiveTime" => wire::put_bytes(f, out, &self.active_time),
                "SuspendTime" => wire::put_bytes(f, out, &self.suspend_time),
                "UpdateTime" => wire::put_bytes(f, out, &self.update_time),
                "CancelTime" => wire::put_bytes(f, out, &self.cancel_time),
                "ActiveTraderID" => wire::put_bytes(f, out, &self.active_trader_id),
                "ClearingPartID" => wire::put_bytes(f, out, &self.clearing_part_id),
                "SequenceNo" => wire::put_i32(f, out, self.sequence_no),
                "FrontID" => wire::put_i32(f, out, self.front_id),
                "SessionID" => wire::put_i32(f, out, self.session_id),
                "UserProductInfo" => wire::put_bytes(f, out, &self.user_product_info),
                "StatusMsg" => wire::put_bytes(f, out, &self.status_msg),
                "UserForceClose" => wire::put_i32(f, out, self.user_force_close),
                "ActiveUserID" => wire::put_bytes(f, out, &self.active_user_id),
                "BrokerOrderSeq" => wire::put_i32(f, out, self.broker_order_seq),
                "RelativeOrderSysID" => wire::put_bytes(f, out, &self.relative_order_sys_id),
                "ZCETotalTradedVolume" => wire::put_i32(f, out, self.zce_total_traded_volume),
                "IsSwapOrder" => wire::put_i32(f, out, self.is_swap_order),
                "BranchID" => wire::put_bytes(f, out, &self.branch_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                "reserve3" => wire::put_bytes(f, out, &self.reserve3),
                "MacAddress" => wire::put_bytes(f, out, &self.mac_address),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "ExchangeInstID" => wire::put_bytes(f, out, &self.exchange_inst_id),
                "IPAddress" => wire::put_bytes(f, out, &self.ip_address),
                "OrderMemo" => wire::put_bytes(f, out, &self.order_memo),
                "SessionReqSeq" => wire::put_i32(f, out, self.session_req_seq),
                _ => {}
            }
        }
    }
}

impl Fields for OrderField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("OrderRef", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
        ("OrderPriceType", FieldKind::Char),
        ("Direction", FieldKind::Char),
        ("CombOffsetFlag", FieldKind::Bytes),
        ("CombHedgeFlag", FieldKind::Bytes),
        ("LimitPrice", FieldKind::F64),
        ("VolumeTotalOriginal", FieldKind::I32),
        ("TimeCondition", FieldKind::Char),
        ("GTDDate", FieldKind::Bytes),
        ("VolumeCondition", FieldKind::Char),
        ("MinVolume", FieldKind::I32),
        ("ContingentCondition", FieldKind::Char),
        ("StopPrice", FieldKind::F64),
        ("ForceCloseReason", FieldKind::Char),
        ("IsAutoSuspend", FieldKind::I32),
        ("BusinessUnit", FieldKind::Bytes),
        ("RequestID", FieldKind::I32),
        ("OrderLocalID", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("ParticipantID", FieldKind::Bytes),
        ("ClientID", FieldKind::Bytes),
        ("reserve2", FieldKind::Bytes),
        ("TraderID", FieldKind::Bytes),
        ("InstallID", FieldKind::I32),
        ("OrderSubmitStatus", FieldKind::Char),
        ("NotifySequence", FieldKind::I32),
        ("TradingDay", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("OrderSysID", FieldKind::Bytes),
        ("OrderSource", FieldKind::Char),
        ("OrderStatus", FieldKind::Char),
        ("OrderType", FieldKind::Char),
        ("VolumeTraded", FieldKind::I32),
        ("VolumeTotal", FieldKind::I32),
        ("InsertDate", FieldKind::Bytes),
        ("InsertTime", FieldKind::Bytes),
        ("ActiveTime", FieldKind::Bytes),
        ("SuspendTime", FieldKind::Bytes),
        ("UpdateTime", FieldKind::Bytes),
        ("CancelTime", FieldKind::Bytes),
        ("ActiveTraderID", FieldKind::Bytes),
        ("ClearingPartID", FieldKind::Bytes),
        ("SequenceNo", FieldKind::I32),
        ("FrontID", FieldKind::I32),
        ("SessionID", FieldKind::I32),
        ("UserProductInfo", FieldKind::Bytes),
        ("StatusMsg", FieldKind::Bytes),
        ("UserForceClose", FieldKind::I32),
        ("ActiveUserID", FieldKind::Bytes),
        ("BrokerOrderSeq", FieldKind::I32),
        ("RelativeOrderSysID", FieldKind::Bytes),
        ("ZCETotalTradedVolume", FieldKind::I32),
        ("IsSwapOrder", FieldKind::I32),
        ("BranchID", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("AccountID", FieldKind::Bytes),
        ("CurrencyID", FieldKind::Bytes),
        ("reserve3", FieldKind::Bytes),
        ("MacAddress", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
        ("ExchangeInstID", FieldKind::Bytes),
        ("IPAddress", FieldKind::Bytes),
        ("OrderMemo", FieldKind::Bytes),
        ("SessionReqSeq", FieldKind::I32),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "OrderRef" => Some(FieldValue::Bytes(self.order_ref.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "OrderPriceType" => Some(FieldValue::Char(self.order_price_type)),
            "Direction" => Some(FieldValue::Char(self.direction)),
            "CombOffsetFlag" => Some(FieldValue::Bytes(self.comb_offset_flag.clone())),
            "CombHedgeFlag" => Some(FieldValue::Bytes(self.comb_hedge_flag.clone())),
            "LimitPrice" => Some(FieldValue::F64(self.limit_price)),
            "VolumeTotalOriginal" => Some(FieldValue::I32(self.volume_total_original)),
            "TimeCondition" => Some(FieldValue::Char(self.time_condition)),
            "GTDDate" => Some(FieldValue::Bytes(self.gtd_date.clone())),
            "VolumeCondition" => Some(FieldValue::Char(self.volume_condition)),
            "MinVolume" => Some(FieldValue::I32(self.min_volume)),
            "ContingentCondition" => Some(FieldValue::Char(self.contingent_condition)),
            "StopPrice" => Some(FieldValue::F64(self.stop_price)),
            "ForceCloseReason" => Some(FieldValue::Char(self.force_close_reason)),
            "IsAutoSuspend" => Some(FieldValue::I32(self.is_auto_suspend)),
            "BusinessUnit" => Some(FieldValue::Bytes(self.business_unit.clone())),
            "RequestID" => Some(FieldValue::I32(self.request_id)),
            "OrderLocalID" => Some(FieldValue::Bytes(self.order_local_id.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "ParticipantID" => Some(FieldValue::Bytes(self.participant_id.clone())),
            "ClientID" => Some(FieldValue::Bytes(self.client_id.clone())),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "TraderID" => Some(FieldValue::Bytes(self.trader_id.clone())),
            "InstallID" => Some(FieldValue::I32(self.install_id)),
            "OrderSubmitStatus" => Some(FieldValue::Char(self.order_submit_status)),
            "NotifySequence" => Some(FieldValue::I32(self.notify_sequence)),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "OrderSysID" => Some(FieldValue::Bytes(self.order_sys_id.clone())),
            "OrderSource" => Some(FieldValue::Char(self.order_source)),
            "OrderStatus" => Some(FieldValue::Char(self.order_status)),
            "OrderType" => Some(FieldValue::Char(self.order_type)),
            "VolumeTraded" => Some(FieldValue::I32(self.volume_traded)),
            "VolumeTotal" => Some(FieldValue::I32(self.volume_total)),
            "InsertDate" => Some(FieldValue::Bytes(self.insert_date.clone())),
            "InsertTime" => Some(FieldValue::Bytes(self.insert_time.clone())),
            "ActiveTime" => Some(FieldValue::Bytes(self.active_time.clone())),
            "SuspendTime" => Some(FieldValue::Bytes(self.suspend_time.clone())),
            "UpdateTime" => Some(FieldValue::Bytes(self.update_time.clone())),
            "CancelTime" => Some(FieldValue::Bytes(self.cancel_time.clone())),
            "ActiveTraderID" => Some(FieldValue::Bytes(self.active_trader_id.clone())),
            "ClearingPartID" => Some(FieldValue::Bytes(self.clearing_part_id.clone())),
            "SequenceNo" => Some(FieldValue::I32(self.sequence_no)),
            "FrontID" => Some(FieldValue::I32(self.front_id)),
            "SessionID" => Some(FieldValue::I32(self.session_id)),
            "UserProductInfo" => Some(FieldValue::Bytes(self.user_product_info.clone())),
            "StatusMsg" => Some(FieldValue::Bytes(self.status_msg.clone())),
            "UserForceClose" => Some(FieldValue::I32(self.user_force_close)),
            "ActiveUserID" => Some(FieldValue::Bytes(self.active_user_id.clone())),
            "BrokerOrderSeq" => Some(FieldValue::I32(self.broker_order_seq)),
            "RelativeOrderSysID" => Some(FieldValue::Bytes(self.relative_order_sys_id.clone())),
            "ZCETotalTradedVolume" => Some(FieldValue::I32(self.zce_total_traded_volume)),
            "IsSwapOrder" => Some(FieldValue::I32(self.is_swap_order)),
            "BranchID" => Some(FieldValue::Bytes(self.branch_id.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            "reserve3" => Some(FieldValue::Bytes(self.reserve3.clone())),
            "MacAddress" => Some(FieldValue::Bytes(self.mac_address.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "ExchangeInstID" => Some(FieldValue::Bytes(self.exchange_inst_id.clone())),
            "IPAddress" => Some(FieldValue::Bytes(self.ip_address.clone())),
            "OrderMemo" => Some(FieldValue::Bytes(self.order_memo.clone())),
            "SessionReqSeq" => Some(FieldValue::I32(self.session_req_seq)),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("OrderRef", FieldValue::Bytes(x)) => { self.order_ref = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("OrderPriceType", FieldValue::Char(x)) => { self.order_price_type = x; true }
            ("Direction", FieldValue::Char(x)) => { self.direction = x; true }
            ("CombOffsetFlag", FieldValue::Bytes(x)) => { self.comb_offset_flag = x; true }
            ("CombHedgeFlag", FieldValue::Bytes(x)) => { self.comb_hedge_flag = x; true }
            ("LimitPrice", FieldValue::F64(x)) => { self.limit_price = x; true }
            ("VolumeTotalOriginal", FieldValue::I32(x)) => { self.volume_total_original = x; true }
            ("TimeCondition", FieldValue::Char(x)) => { self.time_condition = x; true }
            ("GTDDate", FieldValue::Bytes(x)) => { self.gtd_date = x; true }
            ("VolumeCondition", FieldValue::Char(x)) => { self.volume_condition = x; true }
            ("MinVolume", FieldValue::I32(x)) => { self.min_volume = x; true }
            ("ContingentCondition", FieldValue::Char(x)) => { self.contingent_condition = x; true }
            ("StopPrice", FieldValue::F64(x)) => { self.stop_price = x; true }
            ("ForceCloseReason", FieldValue::Char(x)) => { self.force_close_reason = x; true }
            ("IsAutoSuspend", FieldValue::I32(x)) => { self.is_auto_suspend = x; true }
            ("BusinessUnit", FieldValue::Bytes(x)) => { self.business_unit = x; true }
            ("RequestID", FieldValue::I32(x)) => { self.request_id = x; true }
            ("OrderLocalID", FieldValue::Bytes(x)) => { self.order_local_id = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("ParticipantID", FieldValue::Bytes(x)) => { self.participant_id = x; true }
            ("ClientID", FieldValue::Bytes(x)) => { self.client_id = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("TraderID", FieldValue::Bytes(x)) => { self.trader_id = x; true }
            ("InstallID", FieldValue::I32(x)) => { self.install_id = x; true }
            ("OrderSubmitStatus", FieldValue::Char(x)) => { self.order_submit_status = x; true }
            ("NotifySequence", FieldValue::I32(x)) => { self.notify_sequence = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("OrderSysID", FieldValue::Bytes(x)) => { self.order_sys_id = x; true }
            ("OrderSource", FieldValue::Char(x)) => { self.order_source = x; true }
            ("OrderStatus", FieldValue::Char(x)) => { self.order_status = x; true }
            ("OrderType", FieldValue::Char(x)) => { self.order_type = x; true }
            ("VolumeTraded", FieldValue::I32(x)) => { self.volume_traded = x; true }
            ("VolumeTotal", FieldValue::I32(x)) => { self.volume_total = x; true }
            ("InsertDate", FieldValue::Bytes(x)) => { self.insert_date = x; true }
            ("InsertTime", FieldValue::Bytes(x)) => { self.insert_time = x; true }
            ("ActiveTime", FieldValue::Bytes(x)) => { self.active_time = x; true }
            ("SuspendTime", FieldValue::Bytes(x)) => { self.suspend_time = x; true }
            ("UpdateTime", FieldValue::Bytes(x)) => { self.update_time = x; true }
            ("CancelTime", FieldValue::Bytes(x)) => { self.cancel_time = x; true }
            ("ActiveTraderID", FieldValue::Bytes(x)) => { self.active_trader_id = x; true }
            ("ClearingPartID", FieldValue::Bytes(x)) => { self.clearing_part_id = x; true }
            ("SequenceNo", FieldValue::I32(x)) => { self.sequence_no = x; true }
            ("FrontID", FieldValue::I32(x)) => { self.front_id = x; true }
            ("SessionID", FieldValue::I32(x)) => { self.session_id = x; true }
            ("UserProductInfo", FieldValue::Bytes(x)) => { self.user_product_info = x; true }
            ("StatusMsg", FieldValue::Bytes(x)) => { self.status_msg = x; true }
            ("UserForceClose", FieldValue::I32(x)) => { self.user_force_close = x; true }
            ("ActiveUserID", FieldValue::Bytes(x)) => { self.active_user_id = x; true }
            ("BrokerOrderSeq", FieldValue::I32(x)) => { self.broker_order_seq = x; true }
            ("RelativeOrderSysID", FieldValue::Bytes(x)) => { self.relative_order_sys_id = x; true }
            ("ZCETotalTradedVolume", FieldValue::I32(x)) => { self.zce_total_traded_volume = x; true }
            ("IsSwapOrder", FieldValue::I32(x)) => { self.is_swap_order = x; true }
            ("BranchID", FieldValue::Bytes(x)) => { self.branch_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            ("reserve3", FieldValue::Bytes(x)) => { self.reserve3 = x; true }
            ("MacAddress", FieldValue::Bytes(x)) => { self.mac_address = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("ExchangeInstID", FieldValue::Bytes(x)) => { self.exchange_inst_id = x; true }
            ("IPAddress", FieldValue::Bytes(x)) => { self.ip_address = x; true }
            ("OrderMemo", FieldValue::Bytes(x)) => { self.order_memo = x; true }
            ("SessionReqSeq", FieldValue::I32(x)) => { self.session_req_seq = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQryInstrumentCommissionRateField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QryInstrumentCommissionRateField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for QryInstrumentCommissionRateField {
    const C_NAME: &'static str = "CThostFtdcQryInstrumentCommissionRateField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for QryInstrumentCommissionRateField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQryInstrumentField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QryInstrumentField {
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve2: Text,
    /// `reserve3` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve3: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `ExchangeInstID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub exchange_inst_id: Text,
    /// `ProductID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub product_id: Text,
}

impl Wire for QryInstrumentField {
    const C_NAME: &'static str = "CThostFtdcQryInstrumentField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "reserve3" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve3 = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "ExchangeInstID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_inst_id = x },
                "ProductID" => if let Some(x) = wire::get_bytes(f, bytes) { v.product_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "reserve3" => wire::put_bytes(f, out, &self.reserve3),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "ExchangeInstID" => wire::put_bytes(f, out, &self.exchange_inst_id),
                "ProductID" => wire::put_bytes(f, out, &self.product_id),
                _ => {}
            }
        }
    }
}

impl Fields for QryInstrumentField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("reserve1", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("reserve2", FieldKind::Bytes),
        ("reserve3", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
        ("ExchangeInstID", FieldKind::Bytes),
        ("ProductID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "reserve3" => Some(FieldValue::Bytes(self.reserve3.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "ExchangeInstID" => Some(FieldValue::Bytes(self.exchange_inst_id.clone())),
            "ProductID" => Some(FieldValue::Bytes(self.product_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("reserve3", FieldValue::Bytes(x)) => { self.reserve3 = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("ExchangeInstID", FieldValue::Bytes(x)) => { self.exchange_inst_id = x; true }
            ("ProductID", FieldValue::Bytes(x)) => { self.product_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQryInstrumentMarginRateField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QryInstrumentMarginRateField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `HedgeFlag` (Char).
    pub hedge_flag: u8,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for QryInstrumentMarginRateField {
    const C_NAME: &'static str = "CThostFtdcQryInstrumentMarginRateField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "HedgeFlag" => if let Some(x) = wire::get_char(f, bytes) { v.hedge_flag = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "HedgeFlag" => wire::put_char(f, out, self.hedge_flag),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for QryInstrumentMarginRateField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("HedgeFlag", FieldKind::Char),
        ("ExchangeID", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "HedgeFlag" => Some(FieldValue::Char(self.hedge_flag)),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("HedgeFlag", FieldValue::Char(x)) => { self.hedge_flag = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQryInvestorPositionField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QryInvestorPositionField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for QryInvestorPositionField {
    const C_NAME: &'static str = "CThostFtdcQryInvestorPositionField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for QryInvestorPositionField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQryOrderField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QryOrderField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `OrderSysID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub order_sys_id: Text,
    /// `InsertTimeStart` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub insert_time_start: Text,
    /// `InsertTimeEnd` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub insert_time_end: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for QryOrderField {
    const C_NAME: &'static str = "CThostFtdcQryOrderField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "OrderSysID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_sys_id = x },
                "InsertTimeStart" => if let Some(x) = wire::get_bytes(f, bytes) { v.insert_time_start = x },
                "InsertTimeEnd" => if let Some(x) = wire::get_bytes(f, bytes) { v.insert_time_end = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "OrderSysID" => wire::put_bytes(f, out, &self.order_sys_id),
                "InsertTimeStart" => wire::put_bytes(f, out, &self.insert_time_start),
                "InsertTimeEnd" => wire::put_bytes(f, out, &self.insert_time_end),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for QryOrderField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("OrderSysID", FieldKind::Bytes),
        ("InsertTimeStart", FieldKind::Bytes),
        ("InsertTimeEnd", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "OrderSysID" => Some(FieldValue::Bytes(self.order_sys_id.clone())),
            "InsertTimeStart" => Some(FieldValue::Bytes(self.insert_time_start.clone())),
            "InsertTimeEnd" => Some(FieldValue::Bytes(self.insert_time_end.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("OrderSysID", FieldValue::Bytes(x)) => { self.order_sys_id = x; true }
            ("InsertTimeStart", FieldValue::Bytes(x)) => { self.insert_time_start = x; true }
            ("InsertTimeEnd", FieldValue::Bytes(x)) => { self.insert_time_end = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQrySettlementInfoField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QrySettlementInfoField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
}

impl Wire for QrySettlementInfoField {
    const C_NAME: &'static str = "CThostFtdcQrySettlementInfoField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                _ => {}
            }
        }
    }
}

impl Fields for QrySettlementInfoField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("TradingDay", FieldKind::Bytes),
        ("AccountID", FieldKind::Bytes),
        ("CurrencyID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQryTradeField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QryTradeField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `TradeID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub trade_id: Text,
    /// `TradeTimeStart` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_time_start: Text,
    /// `TradeTimeEnd` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_time_end: Text,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
}

impl Wire for QryTradeField {
    const C_NAME: &'static str = "CThostFtdcQryTradeField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "TradeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_id = x },
                "TradeTimeStart" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_time_start = x },
                "TradeTimeEnd" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_time_end = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "TradeID" => wire::put_bytes(f, out, &self.trade_id),
                "TradeTimeStart" => wire::put_bytes(f, out, &self.trade_time_start),
                "TradeTimeEnd" => wire::put_bytes(f, out, &self.trade_time_end),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                _ => {}
            }
        }
    }
}

impl Fields for QryTradeField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("TradeID", FieldKind::Bytes),
        ("TradeTimeStart", FieldKind::Bytes),
        ("TradeTimeEnd", FieldKind::Bytes),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "TradeID" => Some(FieldValue::Bytes(self.trade_id.clone())),
            "TradeTimeStart" => Some(FieldValue::Bytes(self.trade_time_start.clone())),
            "TradeTimeEnd" => Some(FieldValue::Bytes(self.trade_time_end.clone())),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("TradeID", FieldValue::Bytes(x)) => { self.trade_id = x; true }
            ("TradeTimeStart", FieldValue::Bytes(x)) => { self.trade_time_start = x; true }
            ("TradeTimeEnd", FieldValue::Bytes(x)) => { self.trade_time_end = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcQryTradingAccountField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QryTradingAccountField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
    /// `BizType` (Char).
    pub biz_type: u8,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
}

impl Wire for QryTradingAccountField {
    const C_NAME: &'static str = "CThostFtdcQryTradingAccountField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                "BizType" => if let Some(x) = wire::get_char(f, bytes) { v.biz_type = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                "BizType" => wire::put_char(f, out, self.biz_type),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                _ => {}
            }
        }
    }
}

impl Fields for QryTradingAccountField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("CurrencyID", FieldKind::Bytes),
        ("BizType", FieldKind::Char),
        ("AccountID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            "BizType" => Some(FieldValue::Char(self.biz_type)),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            ("BizType", FieldValue::Char(x)) => { self.biz_type = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcReqAuthenticateField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReqAuthenticateField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `UserProductInfo` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub user_product_info: Text,
    /// `AuthCode` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub auth_code: Text,
    /// `AppID` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 33.
    pub app_id: Text,
}

impl Wire for ReqAuthenticateField {
    const C_NAME: &'static str = "CThostFtdcReqAuthenticateField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "UserProductInfo" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_product_info = x },
                "AuthCode" => if let Some(x) = wire::get_bytes(f, bytes) { v.auth_code = x },
                "AppID" => if let Some(x) = wire::get_bytes(f, bytes) { v.app_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "UserProductInfo" => wire::put_bytes(f, out, &self.user_product_info),
                "AuthCode" => wire::put_bytes(f, out, &self.auth_code),
                "AppID" => wire::put_bytes(f, out, &self.app_id),
                _ => {}
            }
        }
    }
}

impl Fields for ReqAuthenticateField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
        ("UserProductInfo", FieldKind::Bytes),
        ("AuthCode", FieldKind::Bytes),
        ("AppID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "UserProductInfo" => Some(FieldValue::Bytes(self.user_product_info.clone())),
            "AuthCode" => Some(FieldValue::Bytes(self.auth_code.clone())),
            "AppID" => Some(FieldValue::Bytes(self.app_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("UserProductInfo", FieldValue::Bytes(x)) => { self.user_product_info = x; true }
            ("AuthCode", FieldValue::Bytes(x)) => { self.auth_code = x; true }
            ("AppID", FieldValue::Bytes(x)) => { self.app_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcReqUserLoginField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReqUserLoginField {
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `Password` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub password: Text,
    /// `UserProductInfo` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub user_product_info: Text,
    /// `InterfaceProductInfo` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub interface_product_info: Text,
    /// `ProtocolInfo` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub protocol_info: Text,
    /// `MacAddress` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub mac_address: Text,
    /// `OneTimePassword` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub one_time_password: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 16.
    pub reserve1: Text,
    /// `LoginRemark` (Bytes). char[N]: ctp-6.7.7-linux 36, atp-6.3.15-linux 36.
    pub login_remark: Text,
    /// `ClientIPPort` (I32).
    pub client_ip_port: i32,
    /// `ClientIPAddress` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 16.
    pub client_ip_address: Text,
}

impl Wire for ReqUserLoginField {
    const C_NAME: &'static str = "CThostFtdcReqUserLoginField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "Password" => if let Some(x) = wire::get_bytes(f, bytes) { v.password = x },
                "UserProductInfo" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_product_info = x },
                "InterfaceProductInfo" => if let Some(x) = wire::get_bytes(f, bytes) { v.interface_product_info = x },
                "ProtocolInfo" => if let Some(x) = wire::get_bytes(f, bytes) { v.protocol_info = x },
                "MacAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.mac_address = x },
                "OneTimePassword" => if let Some(x) = wire::get_bytes(f, bytes) { v.one_time_password = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "LoginRemark" => if let Some(x) = wire::get_bytes(f, bytes) { v.login_remark = x },
                "ClientIPPort" => if let Some(x) = wire::get_i32(f, bytes) { v.client_ip_port = x },
                "ClientIPAddress" => if let Some(x) = wire::get_bytes(f, bytes) { v.client_ip_address = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "Password" => wire::put_bytes(f, out, &self.password),
                "UserProductInfo" => wire::put_bytes(f, out, &self.user_product_info),
                "InterfaceProductInfo" => wire::put_bytes(f, out, &self.interface_product_info),
                "ProtocolInfo" => wire::put_bytes(f, out, &self.protocol_info),
                "MacAddress" => wire::put_bytes(f, out, &self.mac_address),
                "OneTimePassword" => wire::put_bytes(f, out, &self.one_time_password),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "LoginRemark" => wire::put_bytes(f, out, &self.login_remark),
                "ClientIPPort" => wire::put_i32(f, out, self.client_ip_port),
                "ClientIPAddress" => wire::put_bytes(f, out, &self.client_ip_address),
                _ => {}
            }
        }
    }
}

impl Fields for ReqUserLoginField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("TradingDay", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
        ("Password", FieldKind::Bytes),
        ("UserProductInfo", FieldKind::Bytes),
        ("InterfaceProductInfo", FieldKind::Bytes),
        ("ProtocolInfo", FieldKind::Bytes),
        ("MacAddress", FieldKind::Bytes),
        ("OneTimePassword", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("LoginRemark", FieldKind::Bytes),
        ("ClientIPPort", FieldKind::I32),
        ("ClientIPAddress", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "Password" => Some(FieldValue::Bytes(self.password.clone())),
            "UserProductInfo" => Some(FieldValue::Bytes(self.user_product_info.clone())),
            "InterfaceProductInfo" => Some(FieldValue::Bytes(self.interface_product_info.clone())),
            "ProtocolInfo" => Some(FieldValue::Bytes(self.protocol_info.clone())),
            "MacAddress" => Some(FieldValue::Bytes(self.mac_address.clone())),
            "OneTimePassword" => Some(FieldValue::Bytes(self.one_time_password.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "LoginRemark" => Some(FieldValue::Bytes(self.login_remark.clone())),
            "ClientIPPort" => Some(FieldValue::I32(self.client_ip_port)),
            "ClientIPAddress" => Some(FieldValue::Bytes(self.client_ip_address.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("Password", FieldValue::Bytes(x)) => { self.password = x; true }
            ("UserProductInfo", FieldValue::Bytes(x)) => { self.user_product_info = x; true }
            ("InterfaceProductInfo", FieldValue::Bytes(x)) => { self.interface_product_info = x; true }
            ("ProtocolInfo", FieldValue::Bytes(x)) => { self.protocol_info = x; true }
            ("MacAddress", FieldValue::Bytes(x)) => { self.mac_address = x; true }
            ("OneTimePassword", FieldValue::Bytes(x)) => { self.one_time_password = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("LoginRemark", FieldValue::Bytes(x)) => { self.login_remark = x; true }
            ("ClientIPPort", FieldValue::I32(x)) => { self.client_ip_port = x; true }
            ("ClientIPAddress", FieldValue::Bytes(x)) => { self.client_ip_address = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcRspAuthenticateField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RspAuthenticateField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `UserProductInfo` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub user_product_info: Text,
    /// `AppID` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 33.
    pub app_id: Text,
    /// `AppType` (Char).
    pub app_type: u8,
}

impl Wire for RspAuthenticateField {
    const C_NAME: &'static str = "CThostFtdcRspAuthenticateField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "UserProductInfo" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_product_info = x },
                "AppID" => if let Some(x) = wire::get_bytes(f, bytes) { v.app_id = x },
                "AppType" => if let Some(x) = wire::get_char(f, bytes) { v.app_type = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "UserProductInfo" => wire::put_bytes(f, out, &self.user_product_info),
                "AppID" => wire::put_bytes(f, out, &self.app_id),
                "AppType" => wire::put_char(f, out, self.app_type),
                _ => {}
            }
        }
    }
}

impl Fields for RspAuthenticateField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
        ("UserProductInfo", FieldKind::Bytes),
        ("AppID", FieldKind::Bytes),
        ("AppType", FieldKind::Char),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "UserProductInfo" => Some(FieldValue::Bytes(self.user_product_info.clone())),
            "AppID" => Some(FieldValue::Bytes(self.app_id.clone())),
            "AppType" => Some(FieldValue::Char(self.app_type)),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("UserProductInfo", FieldValue::Bytes(x)) => { self.user_product_info = x; true }
            ("AppID", FieldValue::Bytes(x)) => { self.app_id = x; true }
            ("AppType", FieldValue::Char(x)) => { self.app_type = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcRspInfoField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RspInfoField {
    /// `ErrorID` (I32).
    pub error_id: i32,
    /// `ErrorMsg` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 81.
    pub error_msg: Text,
}

impl Wire for RspInfoField {
    const C_NAME: &'static str = "CThostFtdcRspInfoField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "ErrorID" => if let Some(x) = wire::get_i32(f, bytes) { v.error_id = x },
                "ErrorMsg" => if let Some(x) = wire::get_bytes(f, bytes) { v.error_msg = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "ErrorID" => wire::put_i32(f, out, self.error_id),
                "ErrorMsg" => wire::put_bytes(f, out, &self.error_msg),
                _ => {}
            }
        }
    }
}

impl Fields for RspInfoField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("ErrorID", FieldKind::I32),
        ("ErrorMsg", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "ErrorID" => Some(FieldValue::I32(self.error_id)),
            "ErrorMsg" => Some(FieldValue::Bytes(self.error_msg.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("ErrorID", FieldValue::I32(x)) => { self.error_id = x; true }
            ("ErrorMsg", FieldValue::Bytes(x)) => { self.error_msg = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcRspRepealField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RspRepealField {
    /// `RepealTimeInterval` (I32).
    pub repeal_time_interval: i32,
    /// `RepealedTimes` (I32).
    pub repealed_times: i32,
    /// `BankRepealFlag` (Char).
    pub bank_repeal_flag: u8,
    /// `BrokerRepealFlag` (Char).
    pub broker_repeal_flag: u8,
    /// `PlateRepealSerial` (I32).
    pub plate_repeal_serial: i32,
    /// `BankRepealSerial` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub bank_repeal_serial: Text,
    /// `FutureRepealSerial` (I32).
    pub future_repeal_serial: i32,
    /// `TradeCode` (Bytes). char[N]: ctp-6.7.7-linux 7, atp-6.3.15-linux 7.
    pub trade_code: Text,
    /// `BankID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub bank_id: Text,
    /// `BankBranchID` (Bytes). char[N]: ctp-6.7.7-linux 5, atp-6.3.15-linux 5.
    pub bank_branch_id: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `BrokerBranchID` (Bytes). char[N]: ctp-6.7.7-linux 31, atp-6.3.15-linux 31.
    pub broker_branch_id: Text,
    /// `TradeDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_date: Text,
    /// `TradeTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_time: Text,
    /// `BankSerial` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub bank_serial: Text,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `PlateSerial` (I32).
    pub plate_serial: i32,
    /// `LastFragment` (Char).
    pub last_fragment: u8,
    /// `SessionID` (I32).
    pub session_id: i32,
    /// `CustomerName` (Bytes). char[N]: ctp-6.7.7-linux 51, atp-6.3.15-linux 51.
    pub customer_name: Text,
    /// `IdCardType` (Char).
    pub id_card_type: u8,
    /// `IdentifiedCardNo` (Bytes). char[N]: ctp-6.7.7-linux 51, atp-6.3.15-linux 51.
    pub identified_card_no: Text,
    /// `CustType` (Char).
    pub cust_type: u8,
    /// `BankAccount` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub bank_account: Text,
    /// `BankPassWord` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub bank_pass_word: Text,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `Password` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub password: Text,
    /// `InstallID` (I32).
    pub install_id: i32,
    /// `FutureSerial` (I32).
    pub future_serial: i32,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `VerifyCertNoFlag` (Char).
    pub verify_cert_no_flag: u8,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
    /// `TradeAmount` (F64).
    pub trade_amount: f64,
    /// `FutureFetchAmount` (F64).
    pub future_fetch_amount: f64,
    /// `FeePayFlag` (Char).
    pub fee_pay_flag: u8,
    /// `CustFee` (F64).
    pub cust_fee: f64,
    /// `BrokerFee` (F64).
    pub broker_fee: f64,
    /// `Message` (Bytes). char[N]: ctp-6.7.7-linux 129, atp-6.3.15-linux 129.
    pub message: Text,
    /// `Digest` (Bytes). char[N]: ctp-6.7.7-linux 36, atp-6.3.15-linux 36.
    pub digest: Text,
    /// `BankAccType` (Char).
    pub bank_acc_type: u8,
    /// `DeviceID` (Bytes). char[N]: ctp-6.7.7-linux 3, atp-6.3.15-linux 3.
    pub device_id: Text,
    /// `BankSecuAccType` (Char).
    pub bank_secu_acc_type: u8,
    /// `BrokerIDByBank` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 33.
    pub broker_id_by_bank: Text,
    /// `BankSecuAcc` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub bank_secu_acc: Text,
    /// `BankPwdFlag` (Char).
    pub bank_pwd_flag: u8,
    /// `SecuPwdFlag` (Char).
    pub secu_pwd_flag: u8,
    /// `OperNo` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub oper_no: Text,
    /// `RequestID` (I32).
    pub request_id: i32,
    /// `TID` (I32).
    pub tid: i32,
    /// `TransferStatus` (Char).
    pub transfer_status: u8,
    /// `ErrorID` (I32).
    pub error_id: i32,
    /// `ErrorMsg` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 81.
    pub error_msg: Text,
    /// `LongCustomerName` (Bytes). char[N]: ctp-6.7.7-linux 161, atp-6.3.15-linux 161.
    pub long_customer_name: Text,
}

impl Wire for RspRepealField {
    const C_NAME: &'static str = "CThostFtdcRspRepealField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "RepealTimeInterval" => if let Some(x) = wire::get_i32(f, bytes) { v.repeal_time_interval = x },
                "RepealedTimes" => if let Some(x) = wire::get_i32(f, bytes) { v.repealed_times = x },
                "BankRepealFlag" => if let Some(x) = wire::get_char(f, bytes) { v.bank_repeal_flag = x },
                "BrokerRepealFlag" => if let Some(x) = wire::get_char(f, bytes) { v.broker_repeal_flag = x },
                "PlateRepealSerial" => if let Some(x) = wire::get_i32(f, bytes) { v.plate_repeal_serial = x },
                "BankRepealSerial" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_repeal_serial = x },
                "FutureRepealSerial" => if let Some(x) = wire::get_i32(f, bytes) { v.future_repeal_serial = x },
                "TradeCode" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_code = x },
                "BankID" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_id = x },
                "BankBranchID" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_branch_id = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "BrokerBranchID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_branch_id = x },
                "TradeDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_date = x },
                "TradeTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_time = x },
                "BankSerial" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_serial = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "PlateSerial" => if let Some(x) = wire::get_i32(f, bytes) { v.plate_serial = x },
                "LastFragment" => if let Some(x) = wire::get_char(f, bytes) { v.last_fragment = x },
                "SessionID" => if let Some(x) = wire::get_i32(f, bytes) { v.session_id = x },
                "CustomerName" => if let Some(x) = wire::get_bytes(f, bytes) { v.customer_name = x },
                "IdCardType" => if let Some(x) = wire::get_char(f, bytes) { v.id_card_type = x },
                "IdentifiedCardNo" => if let Some(x) = wire::get_bytes(f, bytes) { v.identified_card_no = x },
                "CustType" => if let Some(x) = wire::get_char(f, bytes) { v.cust_type = x },
                "BankAccount" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_account = x },
                "BankPassWord" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_pass_word = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "Password" => if let Some(x) = wire::get_bytes(f, bytes) { v.password = x },
                "InstallID" => if let Some(x) = wire::get_i32(f, bytes) { v.install_id = x },
                "FutureSerial" => if let Some(x) = wire::get_i32(f, bytes) { v.future_serial = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "VerifyCertNoFlag" => if let Some(x) = wire::get_char(f, bytes) { v.verify_cert_no_flag = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                "TradeAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.trade_amount = x },
                "FutureFetchAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.future_fetch_amount = x },
                "FeePayFlag" => if let Some(x) = wire::get_char(f, bytes) { v.fee_pay_flag = x },
                "CustFee" => if let Some(x) = wire::get_f64(f, bytes) { v.cust_fee = x },
                "BrokerFee" => if let Some(x) = wire::get_f64(f, bytes) { v.broker_fee = x },
                "Message" => if let Some(x) = wire::get_bytes(f, bytes) { v.message = x },
                "Digest" => if let Some(x) = wire::get_bytes(f, bytes) { v.digest = x },
                "BankAccType" => if let Some(x) = wire::get_char(f, bytes) { v.bank_acc_type = x },
                "DeviceID" => if let Some(x) = wire::get_bytes(f, bytes) { v.device_id = x },
                "BankSecuAccType" => if let Some(x) = wire::get_char(f, bytes) { v.bank_secu_acc_type = x },
                "BrokerIDByBank" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id_by_bank = x },
                "BankSecuAcc" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_secu_acc = x },
                "BankPwdFlag" => if let Some(x) = wire::get_char(f, bytes) { v.bank_pwd_flag = x },
                "SecuPwdFlag" => if let Some(x) = wire::get_char(f, bytes) { v.secu_pwd_flag = x },
                "OperNo" => if let Some(x) = wire::get_bytes(f, bytes) { v.oper_no = x },
                "RequestID" => if let Some(x) = wire::get_i32(f, bytes) { v.request_id = x },
                "TID" => if let Some(x) = wire::get_i32(f, bytes) { v.tid = x },
                "TransferStatus" => if let Some(x) = wire::get_char(f, bytes) { v.transfer_status = x },
                "ErrorID" => if let Some(x) = wire::get_i32(f, bytes) { v.error_id = x },
                "ErrorMsg" => if let Some(x) = wire::get_bytes(f, bytes) { v.error_msg = x },
                "LongCustomerName" => if let Some(x) = wire::get_bytes(f, bytes) { v.long_customer_name = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "RepealTimeInterval" => wire::put_i32(f, out, self.repeal_time_interval),
                "RepealedTimes" => wire::put_i32(f, out, self.repealed_times),
                "BankRepealFlag" => wire::put_char(f, out, self.bank_repeal_flag),
                "BrokerRepealFlag" => wire::put_char(f, out, self.broker_repeal_flag),
                "PlateRepealSerial" => wire::put_i32(f, out, self.plate_repeal_serial),
                "BankRepealSerial" => wire::put_bytes(f, out, &self.bank_repeal_serial),
                "FutureRepealSerial" => wire::put_i32(f, out, self.future_repeal_serial),
                "TradeCode" => wire::put_bytes(f, out, &self.trade_code),
                "BankID" => wire::put_bytes(f, out, &self.bank_id),
                "BankBranchID" => wire::put_bytes(f, out, &self.bank_branch_id),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "BrokerBranchID" => wire::put_bytes(f, out, &self.broker_branch_id),
                "TradeDate" => wire::put_bytes(f, out, &self.trade_date),
                "TradeTime" => wire::put_bytes(f, out, &self.trade_time),
                "BankSerial" => wire::put_bytes(f, out, &self.bank_serial),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "PlateSerial" => wire::put_i32(f, out, self.plate_serial),
                "LastFragment" => wire::put_char(f, out, self.last_fragment),
                "SessionID" => wire::put_i32(f, out, self.session_id),
                "CustomerName" => wire::put_bytes(f, out, &self.customer_name),
                "IdCardType" => wire::put_char(f, out, self.id_card_type),
                "IdentifiedCardNo" => wire::put_bytes(f, out, &self.identified_card_no),
                "CustType" => wire::put_char(f, out, self.cust_type),
                "BankAccount" => wire::put_bytes(f, out, &self.bank_account),
                "BankPassWord" => wire::put_bytes(f, out, &self.bank_pass_word),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "Password" => wire::put_bytes(f, out, &self.password),
                "InstallID" => wire::put_i32(f, out, self.install_id),
                "FutureSerial" => wire::put_i32(f, out, self.future_serial),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "VerifyCertNoFlag" => wire::put_char(f, out, self.verify_cert_no_flag),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                "TradeAmount" => wire::put_f64(f, out, self.trade_amount),
                "FutureFetchAmount" => wire::put_f64(f, out, self.future_fetch_amount),
                "FeePayFlag" => wire::put_char(f, out, self.fee_pay_flag),
                "CustFee" => wire::put_f64(f, out, self.cust_fee),
                "BrokerFee" => wire::put_f64(f, out, self.broker_fee),
                "Message" => wire::put_bytes(f, out, &self.message),
                "Digest" => wire::put_bytes(f, out, &self.digest),
                "BankAccType" => wire::put_char(f, out, self.bank_acc_type),
                "DeviceID" => wire::put_bytes(f, out, &self.device_id),
                "BankSecuAccType" => wire::put_char(f, out, self.bank_secu_acc_type),
                "BrokerIDByBank" => wire::put_bytes(f, out, &self.broker_id_by_bank),
                "BankSecuAcc" => wire::put_bytes(f, out, &self.bank_secu_acc),
                "BankPwdFlag" => wire::put_char(f, out, self.bank_pwd_flag),
                "SecuPwdFlag" => wire::put_char(f, out, self.secu_pwd_flag),
                "OperNo" => wire::put_bytes(f, out, &self.oper_no),
                "RequestID" => wire::put_i32(f, out, self.request_id),
                "TID" => wire::put_i32(f, out, self.tid),
                "TransferStatus" => wire::put_char(f, out, self.transfer_status),
                "ErrorID" => wire::put_i32(f, out, self.error_id),
                "ErrorMsg" => wire::put_bytes(f, out, &self.error_msg),
                "LongCustomerName" => wire::put_bytes(f, out, &self.long_customer_name),
                _ => {}
            }
        }
    }
}

impl Fields for RspRepealField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("RepealTimeInterval", FieldKind::I32),
        ("RepealedTimes", FieldKind::I32),
        ("BankRepealFlag", FieldKind::Char),
        ("BrokerRepealFlag", FieldKind::Char),
        ("PlateRepealSerial", FieldKind::I32),
        ("BankRepealSerial", FieldKind::Bytes),
        ("FutureRepealSerial", FieldKind::I32),
        ("TradeCode", FieldKind::Bytes),
        ("BankID", FieldKind::Bytes),
        ("BankBranchID", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("BrokerBranchID", FieldKind::Bytes),
        ("TradeDate", FieldKind::Bytes),
        ("TradeTime", FieldKind::Bytes),
        ("BankSerial", FieldKind::Bytes),
        ("TradingDay", FieldKind::Bytes),
        ("PlateSerial", FieldKind::I32),
        ("LastFragment", FieldKind::Char),
        ("SessionID", FieldKind::I32),
        ("CustomerName", FieldKind::Bytes),
        ("IdCardType", FieldKind::Char),
        ("IdentifiedCardNo", FieldKind::Bytes),
        ("CustType", FieldKind::Char),
        ("BankAccount", FieldKind::Bytes),
        ("BankPassWord", FieldKind::Bytes),
        ("AccountID", FieldKind::Bytes),
        ("Password", FieldKind::Bytes),
        ("InstallID", FieldKind::I32),
        ("FutureSerial", FieldKind::I32),
        ("UserID", FieldKind::Bytes),
        ("VerifyCertNoFlag", FieldKind::Char),
        ("CurrencyID", FieldKind::Bytes),
        ("TradeAmount", FieldKind::F64),
        ("FutureFetchAmount", FieldKind::F64),
        ("FeePayFlag", FieldKind::Char),
        ("CustFee", FieldKind::F64),
        ("BrokerFee", FieldKind::F64),
        ("Message", FieldKind::Bytes),
        ("Digest", FieldKind::Bytes),
        ("BankAccType", FieldKind::Char),
        ("DeviceID", FieldKind::Bytes),
        ("BankSecuAccType", FieldKind::Char),
        ("BrokerIDByBank", FieldKind::Bytes),
        ("BankSecuAcc", FieldKind::Bytes),
        ("BankPwdFlag", FieldKind::Char),
        ("SecuPwdFlag", FieldKind::Char),
        ("OperNo", FieldKind::Bytes),
        ("RequestID", FieldKind::I32),
        ("TID", FieldKind::I32),
        ("TransferStatus", FieldKind::Char),
        ("ErrorID", FieldKind::I32),
        ("ErrorMsg", FieldKind::Bytes),
        ("LongCustomerName", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "RepealTimeInterval" => Some(FieldValue::I32(self.repeal_time_interval)),
            "RepealedTimes" => Some(FieldValue::I32(self.repealed_times)),
            "BankRepealFlag" => Some(FieldValue::Char(self.bank_repeal_flag)),
            "BrokerRepealFlag" => Some(FieldValue::Char(self.broker_repeal_flag)),
            "PlateRepealSerial" => Some(FieldValue::I32(self.plate_repeal_serial)),
            "BankRepealSerial" => Some(FieldValue::Bytes(self.bank_repeal_serial.clone())),
            "FutureRepealSerial" => Some(FieldValue::I32(self.future_repeal_serial)),
            "TradeCode" => Some(FieldValue::Bytes(self.trade_code.clone())),
            "BankID" => Some(FieldValue::Bytes(self.bank_id.clone())),
            "BankBranchID" => Some(FieldValue::Bytes(self.bank_branch_id.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "BrokerBranchID" => Some(FieldValue::Bytes(self.broker_branch_id.clone())),
            "TradeDate" => Some(FieldValue::Bytes(self.trade_date.clone())),
            "TradeTime" => Some(FieldValue::Bytes(self.trade_time.clone())),
            "BankSerial" => Some(FieldValue::Bytes(self.bank_serial.clone())),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "PlateSerial" => Some(FieldValue::I32(self.plate_serial)),
            "LastFragment" => Some(FieldValue::Char(self.last_fragment)),
            "SessionID" => Some(FieldValue::I32(self.session_id)),
            "CustomerName" => Some(FieldValue::Bytes(self.customer_name.clone())),
            "IdCardType" => Some(FieldValue::Char(self.id_card_type)),
            "IdentifiedCardNo" => Some(FieldValue::Bytes(self.identified_card_no.clone())),
            "CustType" => Some(FieldValue::Char(self.cust_type)),
            "BankAccount" => Some(FieldValue::Bytes(self.bank_account.clone())),
            "BankPassWord" => Some(FieldValue::Bytes(self.bank_pass_word.clone())),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "Password" => Some(FieldValue::Bytes(self.password.clone())),
            "InstallID" => Some(FieldValue::I32(self.install_id)),
            "FutureSerial" => Some(FieldValue::I32(self.future_serial)),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "VerifyCertNoFlag" => Some(FieldValue::Char(self.verify_cert_no_flag)),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            "TradeAmount" => Some(FieldValue::F64(self.trade_amount)),
            "FutureFetchAmount" => Some(FieldValue::F64(self.future_fetch_amount)),
            "FeePayFlag" => Some(FieldValue::Char(self.fee_pay_flag)),
            "CustFee" => Some(FieldValue::F64(self.cust_fee)),
            "BrokerFee" => Some(FieldValue::F64(self.broker_fee)),
            "Message" => Some(FieldValue::Bytes(self.message.clone())),
            "Digest" => Some(FieldValue::Bytes(self.digest.clone())),
            "BankAccType" => Some(FieldValue::Char(self.bank_acc_type)),
            "DeviceID" => Some(FieldValue::Bytes(self.device_id.clone())),
            "BankSecuAccType" => Some(FieldValue::Char(self.bank_secu_acc_type)),
            "BrokerIDByBank" => Some(FieldValue::Bytes(self.broker_id_by_bank.clone())),
            "BankSecuAcc" => Some(FieldValue::Bytes(self.bank_secu_acc.clone())),
            "BankPwdFlag" => Some(FieldValue::Char(self.bank_pwd_flag)),
            "SecuPwdFlag" => Some(FieldValue::Char(self.secu_pwd_flag)),
            "OperNo" => Some(FieldValue::Bytes(self.oper_no.clone())),
            "RequestID" => Some(FieldValue::I32(self.request_id)),
            "TID" => Some(FieldValue::I32(self.tid)),
            "TransferStatus" => Some(FieldValue::Char(self.transfer_status)),
            "ErrorID" => Some(FieldValue::I32(self.error_id)),
            "ErrorMsg" => Some(FieldValue::Bytes(self.error_msg.clone())),
            "LongCustomerName" => Some(FieldValue::Bytes(self.long_customer_name.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("RepealTimeInterval", FieldValue::I32(x)) => { self.repeal_time_interval = x; true }
            ("RepealedTimes", FieldValue::I32(x)) => { self.repealed_times = x; true }
            ("BankRepealFlag", FieldValue::Char(x)) => { self.bank_repeal_flag = x; true }
            ("BrokerRepealFlag", FieldValue::Char(x)) => { self.broker_repeal_flag = x; true }
            ("PlateRepealSerial", FieldValue::I32(x)) => { self.plate_repeal_serial = x; true }
            ("BankRepealSerial", FieldValue::Bytes(x)) => { self.bank_repeal_serial = x; true }
            ("FutureRepealSerial", FieldValue::I32(x)) => { self.future_repeal_serial = x; true }
            ("TradeCode", FieldValue::Bytes(x)) => { self.trade_code = x; true }
            ("BankID", FieldValue::Bytes(x)) => { self.bank_id = x; true }
            ("BankBranchID", FieldValue::Bytes(x)) => { self.bank_branch_id = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("BrokerBranchID", FieldValue::Bytes(x)) => { self.broker_branch_id = x; true }
            ("TradeDate", FieldValue::Bytes(x)) => { self.trade_date = x; true }
            ("TradeTime", FieldValue::Bytes(x)) => { self.trade_time = x; true }
            ("BankSerial", FieldValue::Bytes(x)) => { self.bank_serial = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("PlateSerial", FieldValue::I32(x)) => { self.plate_serial = x; true }
            ("LastFragment", FieldValue::Char(x)) => { self.last_fragment = x; true }
            ("SessionID", FieldValue::I32(x)) => { self.session_id = x; true }
            ("CustomerName", FieldValue::Bytes(x)) => { self.customer_name = x; true }
            ("IdCardType", FieldValue::Char(x)) => { self.id_card_type = x; true }
            ("IdentifiedCardNo", FieldValue::Bytes(x)) => { self.identified_card_no = x; true }
            ("CustType", FieldValue::Char(x)) => { self.cust_type = x; true }
            ("BankAccount", FieldValue::Bytes(x)) => { self.bank_account = x; true }
            ("BankPassWord", FieldValue::Bytes(x)) => { self.bank_pass_word = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("Password", FieldValue::Bytes(x)) => { self.password = x; true }
            ("InstallID", FieldValue::I32(x)) => { self.install_id = x; true }
            ("FutureSerial", FieldValue::I32(x)) => { self.future_serial = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("VerifyCertNoFlag", FieldValue::Char(x)) => { self.verify_cert_no_flag = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            ("TradeAmount", FieldValue::F64(x)) => { self.trade_amount = x; true }
            ("FutureFetchAmount", FieldValue::F64(x)) => { self.future_fetch_amount = x; true }
            ("FeePayFlag", FieldValue::Char(x)) => { self.fee_pay_flag = x; true }
            ("CustFee", FieldValue::F64(x)) => { self.cust_fee = x; true }
            ("BrokerFee", FieldValue::F64(x)) => { self.broker_fee = x; true }
            ("Message", FieldValue::Bytes(x)) => { self.message = x; true }
            ("Digest", FieldValue::Bytes(x)) => { self.digest = x; true }
            ("BankAccType", FieldValue::Char(x)) => { self.bank_acc_type = x; true }
            ("DeviceID", FieldValue::Bytes(x)) => { self.device_id = x; true }
            ("BankSecuAccType", FieldValue::Char(x)) => { self.bank_secu_acc_type = x; true }
            ("BrokerIDByBank", FieldValue::Bytes(x)) => { self.broker_id_by_bank = x; true }
            ("BankSecuAcc", FieldValue::Bytes(x)) => { self.bank_secu_acc = x; true }
            ("BankPwdFlag", FieldValue::Char(x)) => { self.bank_pwd_flag = x; true }
            ("SecuPwdFlag", FieldValue::Char(x)) => { self.secu_pwd_flag = x; true }
            ("OperNo", FieldValue::Bytes(x)) => { self.oper_no = x; true }
            ("RequestID", FieldValue::I32(x)) => { self.request_id = x; true }
            ("TID", FieldValue::I32(x)) => { self.tid = x; true }
            ("TransferStatus", FieldValue::Char(x)) => { self.transfer_status = x; true }
            ("ErrorID", FieldValue::I32(x)) => { self.error_id = x; true }
            ("ErrorMsg", FieldValue::Bytes(x)) => { self.error_msg = x; true }
            ("LongCustomerName", FieldValue::Bytes(x)) => { self.long_customer_name = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcRspTransferField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RspTransferField {
    /// `TradeCode` (Bytes). char[N]: ctp-6.7.7-linux 7, atp-6.3.15-linux 7.
    pub trade_code: Text,
    /// `BankID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub bank_id: Text,
    /// `BankBranchID` (Bytes). char[N]: ctp-6.7.7-linux 5, atp-6.3.15-linux 5.
    pub bank_branch_id: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `BrokerBranchID` (Bytes). char[N]: ctp-6.7.7-linux 31, atp-6.3.15-linux 31.
    pub broker_branch_id: Text,
    /// `TradeDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_date: Text,
    /// `TradeTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_time: Text,
    /// `BankSerial` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub bank_serial: Text,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `PlateSerial` (I32).
    pub plate_serial: i32,
    /// `LastFragment` (Char).
    pub last_fragment: u8,
    /// `SessionID` (I32).
    pub session_id: i32,
    /// `CustomerName` (Bytes). char[N]: ctp-6.7.7-linux 51, atp-6.3.15-linux 51.
    pub customer_name: Text,
    /// `IdCardType` (Char).
    pub id_card_type: u8,
    /// `IdentifiedCardNo` (Bytes). char[N]: ctp-6.7.7-linux 51, atp-6.3.15-linux 51.
    pub identified_card_no: Text,
    /// `CustType` (Char).
    pub cust_type: u8,
    /// `BankAccount` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub bank_account: Text,
    /// `BankPassWord` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub bank_pass_word: Text,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `Password` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub password: Text,
    /// `InstallID` (I32).
    pub install_id: i32,
    /// `FutureSerial` (I32).
    pub future_serial: i32,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `VerifyCertNoFlag` (Char).
    pub verify_cert_no_flag: u8,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
    /// `TradeAmount` (F64).
    pub trade_amount: f64,
    /// `FutureFetchAmount` (F64).
    pub future_fetch_amount: f64,
    /// `FeePayFlag` (Char).
    pub fee_pay_flag: u8,
    /// `CustFee` (F64).
    pub cust_fee: f64,
    /// `BrokerFee` (F64).
    pub broker_fee: f64,
    /// `Message` (Bytes). char[N]: ctp-6.7.7-linux 129, atp-6.3.15-linux 129.
    pub message: Text,
    /// `Digest` (Bytes). char[N]: ctp-6.7.7-linux 36, atp-6.3.15-linux 36.
    pub digest: Text,
    /// `BankAccType` (Char).
    pub bank_acc_type: u8,
    /// `DeviceID` (Bytes). char[N]: ctp-6.7.7-linux 3, atp-6.3.15-linux 3.
    pub device_id: Text,
    /// `BankSecuAccType` (Char).
    pub bank_secu_acc_type: u8,
    /// `BrokerIDByBank` (Bytes). char[N]: ctp-6.7.7-linux 33, atp-6.3.15-linux 33.
    pub broker_id_by_bank: Text,
    /// `BankSecuAcc` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub bank_secu_acc: Text,
    /// `BankPwdFlag` (Char).
    pub bank_pwd_flag: u8,
    /// `SecuPwdFlag` (Char).
    pub secu_pwd_flag: u8,
    /// `OperNo` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub oper_no: Text,
    /// `RequestID` (I32).
    pub request_id: i32,
    /// `TID` (I32).
    pub tid: i32,
    /// `TransferStatus` (Char).
    pub transfer_status: u8,
    /// `ErrorID` (I32).
    pub error_id: i32,
    /// `ErrorMsg` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 81.
    pub error_msg: Text,
    /// `LongCustomerName` (Bytes). char[N]: ctp-6.7.7-linux 161, atp-6.3.15-linux 161.
    pub long_customer_name: Text,
}

impl Wire for RspTransferField {
    const C_NAME: &'static str = "CThostFtdcRspTransferField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "TradeCode" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_code = x },
                "BankID" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_id = x },
                "BankBranchID" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_branch_id = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "BrokerBranchID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_branch_id = x },
                "TradeDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_date = x },
                "TradeTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_time = x },
                "BankSerial" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_serial = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "PlateSerial" => if let Some(x) = wire::get_i32(f, bytes) { v.plate_serial = x },
                "LastFragment" => if let Some(x) = wire::get_char(f, bytes) { v.last_fragment = x },
                "SessionID" => if let Some(x) = wire::get_i32(f, bytes) { v.session_id = x },
                "CustomerName" => if let Some(x) = wire::get_bytes(f, bytes) { v.customer_name = x },
                "IdCardType" => if let Some(x) = wire::get_char(f, bytes) { v.id_card_type = x },
                "IdentifiedCardNo" => if let Some(x) = wire::get_bytes(f, bytes) { v.identified_card_no = x },
                "CustType" => if let Some(x) = wire::get_char(f, bytes) { v.cust_type = x },
                "BankAccount" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_account = x },
                "BankPassWord" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_pass_word = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "Password" => if let Some(x) = wire::get_bytes(f, bytes) { v.password = x },
                "InstallID" => if let Some(x) = wire::get_i32(f, bytes) { v.install_id = x },
                "FutureSerial" => if let Some(x) = wire::get_i32(f, bytes) { v.future_serial = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "VerifyCertNoFlag" => if let Some(x) = wire::get_char(f, bytes) { v.verify_cert_no_flag = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                "TradeAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.trade_amount = x },
                "FutureFetchAmount" => if let Some(x) = wire::get_f64(f, bytes) { v.future_fetch_amount = x },
                "FeePayFlag" => if let Some(x) = wire::get_char(f, bytes) { v.fee_pay_flag = x },
                "CustFee" => if let Some(x) = wire::get_f64(f, bytes) { v.cust_fee = x },
                "BrokerFee" => if let Some(x) = wire::get_f64(f, bytes) { v.broker_fee = x },
                "Message" => if let Some(x) = wire::get_bytes(f, bytes) { v.message = x },
                "Digest" => if let Some(x) = wire::get_bytes(f, bytes) { v.digest = x },
                "BankAccType" => if let Some(x) = wire::get_char(f, bytes) { v.bank_acc_type = x },
                "DeviceID" => if let Some(x) = wire::get_bytes(f, bytes) { v.device_id = x },
                "BankSecuAccType" => if let Some(x) = wire::get_char(f, bytes) { v.bank_secu_acc_type = x },
                "BrokerIDByBank" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id_by_bank = x },
                "BankSecuAcc" => if let Some(x) = wire::get_bytes(f, bytes) { v.bank_secu_acc = x },
                "BankPwdFlag" => if let Some(x) = wire::get_char(f, bytes) { v.bank_pwd_flag = x },
                "SecuPwdFlag" => if let Some(x) = wire::get_char(f, bytes) { v.secu_pwd_flag = x },
                "OperNo" => if let Some(x) = wire::get_bytes(f, bytes) { v.oper_no = x },
                "RequestID" => if let Some(x) = wire::get_i32(f, bytes) { v.request_id = x },
                "TID" => if let Some(x) = wire::get_i32(f, bytes) { v.tid = x },
                "TransferStatus" => if let Some(x) = wire::get_char(f, bytes) { v.transfer_status = x },
                "ErrorID" => if let Some(x) = wire::get_i32(f, bytes) { v.error_id = x },
                "ErrorMsg" => if let Some(x) = wire::get_bytes(f, bytes) { v.error_msg = x },
                "LongCustomerName" => if let Some(x) = wire::get_bytes(f, bytes) { v.long_customer_name = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "TradeCode" => wire::put_bytes(f, out, &self.trade_code),
                "BankID" => wire::put_bytes(f, out, &self.bank_id),
                "BankBranchID" => wire::put_bytes(f, out, &self.bank_branch_id),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "BrokerBranchID" => wire::put_bytes(f, out, &self.broker_branch_id),
                "TradeDate" => wire::put_bytes(f, out, &self.trade_date),
                "TradeTime" => wire::put_bytes(f, out, &self.trade_time),
                "BankSerial" => wire::put_bytes(f, out, &self.bank_serial),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "PlateSerial" => wire::put_i32(f, out, self.plate_serial),
                "LastFragment" => wire::put_char(f, out, self.last_fragment),
                "SessionID" => wire::put_i32(f, out, self.session_id),
                "CustomerName" => wire::put_bytes(f, out, &self.customer_name),
                "IdCardType" => wire::put_char(f, out, self.id_card_type),
                "IdentifiedCardNo" => wire::put_bytes(f, out, &self.identified_card_no),
                "CustType" => wire::put_char(f, out, self.cust_type),
                "BankAccount" => wire::put_bytes(f, out, &self.bank_account),
                "BankPassWord" => wire::put_bytes(f, out, &self.bank_pass_word),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "Password" => wire::put_bytes(f, out, &self.password),
                "InstallID" => wire::put_i32(f, out, self.install_id),
                "FutureSerial" => wire::put_i32(f, out, self.future_serial),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "VerifyCertNoFlag" => wire::put_char(f, out, self.verify_cert_no_flag),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                "TradeAmount" => wire::put_f64(f, out, self.trade_amount),
                "FutureFetchAmount" => wire::put_f64(f, out, self.future_fetch_amount),
                "FeePayFlag" => wire::put_char(f, out, self.fee_pay_flag),
                "CustFee" => wire::put_f64(f, out, self.cust_fee),
                "BrokerFee" => wire::put_f64(f, out, self.broker_fee),
                "Message" => wire::put_bytes(f, out, &self.message),
                "Digest" => wire::put_bytes(f, out, &self.digest),
                "BankAccType" => wire::put_char(f, out, self.bank_acc_type),
                "DeviceID" => wire::put_bytes(f, out, &self.device_id),
                "BankSecuAccType" => wire::put_char(f, out, self.bank_secu_acc_type),
                "BrokerIDByBank" => wire::put_bytes(f, out, &self.broker_id_by_bank),
                "BankSecuAcc" => wire::put_bytes(f, out, &self.bank_secu_acc),
                "BankPwdFlag" => wire::put_char(f, out, self.bank_pwd_flag),
                "SecuPwdFlag" => wire::put_char(f, out, self.secu_pwd_flag),
                "OperNo" => wire::put_bytes(f, out, &self.oper_no),
                "RequestID" => wire::put_i32(f, out, self.request_id),
                "TID" => wire::put_i32(f, out, self.tid),
                "TransferStatus" => wire::put_char(f, out, self.transfer_status),
                "ErrorID" => wire::put_i32(f, out, self.error_id),
                "ErrorMsg" => wire::put_bytes(f, out, &self.error_msg),
                "LongCustomerName" => wire::put_bytes(f, out, &self.long_customer_name),
                _ => {}
            }
        }
    }
}

impl Fields for RspTransferField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("TradeCode", FieldKind::Bytes),
        ("BankID", FieldKind::Bytes),
        ("BankBranchID", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("BrokerBranchID", FieldKind::Bytes),
        ("TradeDate", FieldKind::Bytes),
        ("TradeTime", FieldKind::Bytes),
        ("BankSerial", FieldKind::Bytes),
        ("TradingDay", FieldKind::Bytes),
        ("PlateSerial", FieldKind::I32),
        ("LastFragment", FieldKind::Char),
        ("SessionID", FieldKind::I32),
        ("CustomerName", FieldKind::Bytes),
        ("IdCardType", FieldKind::Char),
        ("IdentifiedCardNo", FieldKind::Bytes),
        ("CustType", FieldKind::Char),
        ("BankAccount", FieldKind::Bytes),
        ("BankPassWord", FieldKind::Bytes),
        ("AccountID", FieldKind::Bytes),
        ("Password", FieldKind::Bytes),
        ("InstallID", FieldKind::I32),
        ("FutureSerial", FieldKind::I32),
        ("UserID", FieldKind::Bytes),
        ("VerifyCertNoFlag", FieldKind::Char),
        ("CurrencyID", FieldKind::Bytes),
        ("TradeAmount", FieldKind::F64),
        ("FutureFetchAmount", FieldKind::F64),
        ("FeePayFlag", FieldKind::Char),
        ("CustFee", FieldKind::F64),
        ("BrokerFee", FieldKind::F64),
        ("Message", FieldKind::Bytes),
        ("Digest", FieldKind::Bytes),
        ("BankAccType", FieldKind::Char),
        ("DeviceID", FieldKind::Bytes),
        ("BankSecuAccType", FieldKind::Char),
        ("BrokerIDByBank", FieldKind::Bytes),
        ("BankSecuAcc", FieldKind::Bytes),
        ("BankPwdFlag", FieldKind::Char),
        ("SecuPwdFlag", FieldKind::Char),
        ("OperNo", FieldKind::Bytes),
        ("RequestID", FieldKind::I32),
        ("TID", FieldKind::I32),
        ("TransferStatus", FieldKind::Char),
        ("ErrorID", FieldKind::I32),
        ("ErrorMsg", FieldKind::Bytes),
        ("LongCustomerName", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "TradeCode" => Some(FieldValue::Bytes(self.trade_code.clone())),
            "BankID" => Some(FieldValue::Bytes(self.bank_id.clone())),
            "BankBranchID" => Some(FieldValue::Bytes(self.bank_branch_id.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "BrokerBranchID" => Some(FieldValue::Bytes(self.broker_branch_id.clone())),
            "TradeDate" => Some(FieldValue::Bytes(self.trade_date.clone())),
            "TradeTime" => Some(FieldValue::Bytes(self.trade_time.clone())),
            "BankSerial" => Some(FieldValue::Bytes(self.bank_serial.clone())),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "PlateSerial" => Some(FieldValue::I32(self.plate_serial)),
            "LastFragment" => Some(FieldValue::Char(self.last_fragment)),
            "SessionID" => Some(FieldValue::I32(self.session_id)),
            "CustomerName" => Some(FieldValue::Bytes(self.customer_name.clone())),
            "IdCardType" => Some(FieldValue::Char(self.id_card_type)),
            "IdentifiedCardNo" => Some(FieldValue::Bytes(self.identified_card_no.clone())),
            "CustType" => Some(FieldValue::Char(self.cust_type)),
            "BankAccount" => Some(FieldValue::Bytes(self.bank_account.clone())),
            "BankPassWord" => Some(FieldValue::Bytes(self.bank_pass_word.clone())),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "Password" => Some(FieldValue::Bytes(self.password.clone())),
            "InstallID" => Some(FieldValue::I32(self.install_id)),
            "FutureSerial" => Some(FieldValue::I32(self.future_serial)),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "VerifyCertNoFlag" => Some(FieldValue::Char(self.verify_cert_no_flag)),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            "TradeAmount" => Some(FieldValue::F64(self.trade_amount)),
            "FutureFetchAmount" => Some(FieldValue::F64(self.future_fetch_amount)),
            "FeePayFlag" => Some(FieldValue::Char(self.fee_pay_flag)),
            "CustFee" => Some(FieldValue::F64(self.cust_fee)),
            "BrokerFee" => Some(FieldValue::F64(self.broker_fee)),
            "Message" => Some(FieldValue::Bytes(self.message.clone())),
            "Digest" => Some(FieldValue::Bytes(self.digest.clone())),
            "BankAccType" => Some(FieldValue::Char(self.bank_acc_type)),
            "DeviceID" => Some(FieldValue::Bytes(self.device_id.clone())),
            "BankSecuAccType" => Some(FieldValue::Char(self.bank_secu_acc_type)),
            "BrokerIDByBank" => Some(FieldValue::Bytes(self.broker_id_by_bank.clone())),
            "BankSecuAcc" => Some(FieldValue::Bytes(self.bank_secu_acc.clone())),
            "BankPwdFlag" => Some(FieldValue::Char(self.bank_pwd_flag)),
            "SecuPwdFlag" => Some(FieldValue::Char(self.secu_pwd_flag)),
            "OperNo" => Some(FieldValue::Bytes(self.oper_no.clone())),
            "RequestID" => Some(FieldValue::I32(self.request_id)),
            "TID" => Some(FieldValue::I32(self.tid)),
            "TransferStatus" => Some(FieldValue::Char(self.transfer_status)),
            "ErrorID" => Some(FieldValue::I32(self.error_id)),
            "ErrorMsg" => Some(FieldValue::Bytes(self.error_msg.clone())),
            "LongCustomerName" => Some(FieldValue::Bytes(self.long_customer_name.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("TradeCode", FieldValue::Bytes(x)) => { self.trade_code = x; true }
            ("BankID", FieldValue::Bytes(x)) => { self.bank_id = x; true }
            ("BankBranchID", FieldValue::Bytes(x)) => { self.bank_branch_id = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("BrokerBranchID", FieldValue::Bytes(x)) => { self.broker_branch_id = x; true }
            ("TradeDate", FieldValue::Bytes(x)) => { self.trade_date = x; true }
            ("TradeTime", FieldValue::Bytes(x)) => { self.trade_time = x; true }
            ("BankSerial", FieldValue::Bytes(x)) => { self.bank_serial = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("PlateSerial", FieldValue::I32(x)) => { self.plate_serial = x; true }
            ("LastFragment", FieldValue::Char(x)) => { self.last_fragment = x; true }
            ("SessionID", FieldValue::I32(x)) => { self.session_id = x; true }
            ("CustomerName", FieldValue::Bytes(x)) => { self.customer_name = x; true }
            ("IdCardType", FieldValue::Char(x)) => { self.id_card_type = x; true }
            ("IdentifiedCardNo", FieldValue::Bytes(x)) => { self.identified_card_no = x; true }
            ("CustType", FieldValue::Char(x)) => { self.cust_type = x; true }
            ("BankAccount", FieldValue::Bytes(x)) => { self.bank_account = x; true }
            ("BankPassWord", FieldValue::Bytes(x)) => { self.bank_pass_word = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("Password", FieldValue::Bytes(x)) => { self.password = x; true }
            ("InstallID", FieldValue::I32(x)) => { self.install_id = x; true }
            ("FutureSerial", FieldValue::I32(x)) => { self.future_serial = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("VerifyCertNoFlag", FieldValue::Char(x)) => { self.verify_cert_no_flag = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            ("TradeAmount", FieldValue::F64(x)) => { self.trade_amount = x; true }
            ("FutureFetchAmount", FieldValue::F64(x)) => { self.future_fetch_amount = x; true }
            ("FeePayFlag", FieldValue::Char(x)) => { self.fee_pay_flag = x; true }
            ("CustFee", FieldValue::F64(x)) => { self.cust_fee = x; true }
            ("BrokerFee", FieldValue::F64(x)) => { self.broker_fee = x; true }
            ("Message", FieldValue::Bytes(x)) => { self.message = x; true }
            ("Digest", FieldValue::Bytes(x)) => { self.digest = x; true }
            ("BankAccType", FieldValue::Char(x)) => { self.bank_acc_type = x; true }
            ("DeviceID", FieldValue::Bytes(x)) => { self.device_id = x; true }
            ("BankSecuAccType", FieldValue::Char(x)) => { self.bank_secu_acc_type = x; true }
            ("BrokerIDByBank", FieldValue::Bytes(x)) => { self.broker_id_by_bank = x; true }
            ("BankSecuAcc", FieldValue::Bytes(x)) => { self.bank_secu_acc = x; true }
            ("BankPwdFlag", FieldValue::Char(x)) => { self.bank_pwd_flag = x; true }
            ("SecuPwdFlag", FieldValue::Char(x)) => { self.secu_pwd_flag = x; true }
            ("OperNo", FieldValue::Bytes(x)) => { self.oper_no = x; true }
            ("RequestID", FieldValue::I32(x)) => { self.request_id = x; true }
            ("TID", FieldValue::I32(x)) => { self.tid = x; true }
            ("TransferStatus", FieldValue::Char(x)) => { self.transfer_status = x; true }
            ("ErrorID", FieldValue::I32(x)) => { self.error_id = x; true }
            ("ErrorMsg", FieldValue::Bytes(x)) => { self.error_msg = x; true }
            ("LongCustomerName", FieldValue::Bytes(x)) => { self.long_customer_name = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcRspUserLoginField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RspUserLoginField {
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `LoginTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub login_time: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `SystemName` (Bytes). char[N]: ctp-6.7.7-linux 41, atp-6.3.15-linux 41.
    pub system_name: Text,
    /// `FrontID` (I32).
    pub front_id: i32,
    /// `SessionID` (I32).
    pub session_id: i32,
    /// `MaxOrderRef` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub max_order_ref: Text,
    /// `SHFETime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub shfe_time: Text,
    /// `DCETime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub dce_time: Text,
    /// `CZCETime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub czce_time: Text,
    /// `FFEXTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub ffex_time: Text,
    /// `INETime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub ine_time: Text,
    /// `SysVersion` (Bytes). Only in: ctp-6.7.7-linux 41.
    pub sys_version: Text,
    /// `GFEXTime` (Bytes). Only in: ctp-6.7.7-linux 9.
    pub gfex_time: Text,
}

impl Wire for RspUserLoginField {
    const C_NAME: &'static str = "CThostFtdcRspUserLoginField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "LoginTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.login_time = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "SystemName" => if let Some(x) = wire::get_bytes(f, bytes) { v.system_name = x },
                "FrontID" => if let Some(x) = wire::get_i32(f, bytes) { v.front_id = x },
                "SessionID" => if let Some(x) = wire::get_i32(f, bytes) { v.session_id = x },
                "MaxOrderRef" => if let Some(x) = wire::get_bytes(f, bytes) { v.max_order_ref = x },
                "SHFETime" => if let Some(x) = wire::get_bytes(f, bytes) { v.shfe_time = x },
                "DCETime" => if let Some(x) = wire::get_bytes(f, bytes) { v.dce_time = x },
                "CZCETime" => if let Some(x) = wire::get_bytes(f, bytes) { v.czce_time = x },
                "FFEXTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.ffex_time = x },
                "INETime" => if let Some(x) = wire::get_bytes(f, bytes) { v.ine_time = x },
                "SysVersion" => if let Some(x) = wire::get_bytes(f, bytes) { v.sys_version = x },
                "GFEXTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.gfex_time = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "LoginTime" => wire::put_bytes(f, out, &self.login_time),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "SystemName" => wire::put_bytes(f, out, &self.system_name),
                "FrontID" => wire::put_i32(f, out, self.front_id),
                "SessionID" => wire::put_i32(f, out, self.session_id),
                "MaxOrderRef" => wire::put_bytes(f, out, &self.max_order_ref),
                "SHFETime" => wire::put_bytes(f, out, &self.shfe_time),
                "DCETime" => wire::put_bytes(f, out, &self.dce_time),
                "CZCETime" => wire::put_bytes(f, out, &self.czce_time),
                "FFEXTime" => wire::put_bytes(f, out, &self.ffex_time),
                "INETime" => wire::put_bytes(f, out, &self.ine_time),
                "SysVersion" => wire::put_bytes(f, out, &self.sys_version),
                "GFEXTime" => wire::put_bytes(f, out, &self.gfex_time),
                _ => {}
            }
        }
    }
}

impl Fields for RspUserLoginField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("TradingDay", FieldKind::Bytes),
        ("LoginTime", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
        ("SystemName", FieldKind::Bytes),
        ("FrontID", FieldKind::I32),
        ("SessionID", FieldKind::I32),
        ("MaxOrderRef", FieldKind::Bytes),
        ("SHFETime", FieldKind::Bytes),
        ("DCETime", FieldKind::Bytes),
        ("CZCETime", FieldKind::Bytes),
        ("FFEXTime", FieldKind::Bytes),
        ("INETime", FieldKind::Bytes),
        ("SysVersion", FieldKind::Bytes),
        ("GFEXTime", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "LoginTime" => Some(FieldValue::Bytes(self.login_time.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "SystemName" => Some(FieldValue::Bytes(self.system_name.clone())),
            "FrontID" => Some(FieldValue::I32(self.front_id)),
            "SessionID" => Some(FieldValue::I32(self.session_id)),
            "MaxOrderRef" => Some(FieldValue::Bytes(self.max_order_ref.clone())),
            "SHFETime" => Some(FieldValue::Bytes(self.shfe_time.clone())),
            "DCETime" => Some(FieldValue::Bytes(self.dce_time.clone())),
            "CZCETime" => Some(FieldValue::Bytes(self.czce_time.clone())),
            "FFEXTime" => Some(FieldValue::Bytes(self.ffex_time.clone())),
            "INETime" => Some(FieldValue::Bytes(self.ine_time.clone())),
            "SysVersion" => Some(FieldValue::Bytes(self.sys_version.clone())),
            "GFEXTime" => Some(FieldValue::Bytes(self.gfex_time.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("LoginTime", FieldValue::Bytes(x)) => { self.login_time = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("SystemName", FieldValue::Bytes(x)) => { self.system_name = x; true }
            ("FrontID", FieldValue::I32(x)) => { self.front_id = x; true }
            ("SessionID", FieldValue::I32(x)) => { self.session_id = x; true }
            ("MaxOrderRef", FieldValue::Bytes(x)) => { self.max_order_ref = x; true }
            ("SHFETime", FieldValue::Bytes(x)) => { self.shfe_time = x; true }
            ("DCETime", FieldValue::Bytes(x)) => { self.dce_time = x; true }
            ("CZCETime", FieldValue::Bytes(x)) => { self.czce_time = x; true }
            ("FFEXTime", FieldValue::Bytes(x)) => { self.ffex_time = x; true }
            ("INETime", FieldValue::Bytes(x)) => { self.ine_time = x; true }
            ("SysVersion", FieldValue::Bytes(x)) => { self.sys_version = x; true }
            ("GFEXTime", FieldValue::Bytes(x)) => { self.gfex_time = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcSettlementInfoConfirmField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlementInfoConfirmField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `ConfirmDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub confirm_date: Text,
    /// `ConfirmTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub confirm_time: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
}

impl Wire for SettlementInfoConfirmField {
    const C_NAME: &'static str = "CThostFtdcSettlementInfoConfirmField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "ConfirmDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.confirm_date = x },
                "ConfirmTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.confirm_time = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "ConfirmDate" => wire::put_bytes(f, out, &self.confirm_date),
                "ConfirmTime" => wire::put_bytes(f, out, &self.confirm_time),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                _ => {}
            }
        }
    }
}

impl Fields for SettlementInfoConfirmField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("ConfirmDate", FieldKind::Bytes),
        ("ConfirmTime", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("AccountID", FieldKind::Bytes),
        ("CurrencyID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "ConfirmDate" => Some(FieldValue::Bytes(self.confirm_date.clone())),
            "ConfirmTime" => Some(FieldValue::Bytes(self.confirm_time.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("ConfirmDate", FieldValue::Bytes(x)) => { self.confirm_date = x; true }
            ("ConfirmTime", FieldValue::Bytes(x)) => { self.confirm_time = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcSettlementInfoField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlementInfoField {
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `SequenceNo` (I32).
    pub sequence_no: i32,
    /// `Content` (Bytes). char[N]: ctp-6.7.7-linux 501, atp-6.3.15-linux 501.
    pub content: Text,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
}

impl Wire for SettlementInfoField {
    const C_NAME: &'static str = "CThostFtdcSettlementInfoField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "SequenceNo" => if let Some(x) = wire::get_i32(f, bytes) { v.sequence_no = x },
                "Content" => if let Some(x) = wire::get_bytes(f, bytes) { v.content = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "SequenceNo" => wire::put_i32(f, out, self.sequence_no),
                "Content" => wire::put_bytes(f, out, &self.content),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                _ => {}
            }
        }
    }
}

impl Fields for SettlementInfoField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("TradingDay", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("SequenceNo", FieldKind::I32),
        ("Content", FieldKind::Bytes),
        ("AccountID", FieldKind::Bytes),
        ("CurrencyID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "SequenceNo" => Some(FieldValue::I32(self.sequence_no)),
            "Content" => Some(FieldValue::Bytes(self.content.clone())),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("SequenceNo", FieldValue::I32(x)) => { self.sequence_no = x; true }
            ("Content", FieldValue::Bytes(x)) => { self.content = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcTradeField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `reserve1` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve1: Text,
    /// `OrderRef` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_ref: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `TradeID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub trade_id: Text,
    /// `Direction` (Char).
    pub direction: u8,
    /// `OrderSysID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub order_sys_id: Text,
    /// `ParticipantID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub participant_id: Text,
    /// `ClientID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub client_id: Text,
    /// `TradingRole` (Char).
    pub trading_role: u8,
    /// `reserve2` (Bytes). Only in: ctp-6.7.7-linux 31.
    pub reserve2: Text,
    /// `OffsetFlag` (Char).
    pub offset_flag: u8,
    /// `HedgeFlag` (Char).
    pub hedge_flag: u8,
    /// `Price` (F64).
    pub price: f64,
    /// `Volume` (I32).
    pub volume: i32,
    /// `TradeDate` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_date: Text,
    /// `TradeTime` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trade_time: Text,
    /// `TradeType` (Char).
    pub trade_type: u8,
    /// `PriceSource` (Char).
    pub price_source: u8,
    /// `TraderID` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub trader_id: Text,
    /// `OrderLocalID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub order_local_id: Text,
    /// `ClearingPartID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub clearing_part_id: Text,
    /// `BusinessUnit` (Bytes). char[N]: ctp-6.7.7-linux 21, atp-6.3.15-linux 21.
    pub business_unit: Text,
    /// `SequenceNo` (I32).
    pub sequence_no: i32,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `BrokerOrderSeq` (I32).
    pub broker_order_seq: i32,
    /// `TradeSource` (Char).
    pub trade_source: u8,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
    /// `InstrumentID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub instrument_id: Text,
    /// `ExchangeInstID` (Bytes). char[N]: ctp-6.7.7-linux 81, atp-6.3.15-linux 31.
    pub exchange_inst_id: Text,
}

impl Wire for TradeField {
    const C_NAME: &'static str = "CThostFtdcTradeField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "reserve1" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve1 = x },
                "OrderRef" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_ref = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "TradeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_id = x },
                "Direction" => if let Some(x) = wire::get_char(f, bytes) { v.direction = x },
                "OrderSysID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_sys_id = x },
                "ParticipantID" => if let Some(x) = wire::get_bytes(f, bytes) { v.participant_id = x },
                "ClientID" => if let Some(x) = wire::get_bytes(f, bytes) { v.client_id = x },
                "TradingRole" => if let Some(x) = wire::get_char(f, bytes) { v.trading_role = x },
                "reserve2" => if let Some(x) = wire::get_bytes(f, bytes) { v.reserve2 = x },
                "OffsetFlag" => if let Some(x) = wire::get_char(f, bytes) { v.offset_flag = x },
                "HedgeFlag" => if let Some(x) = wire::get_char(f, bytes) { v.hedge_flag = x },
                "Price" => if let Some(x) = wire::get_f64(f, bytes) { v.price = x },
                "Volume" => if let Some(x) = wire::get_i32(f, bytes) { v.volume = x },
                "TradeDate" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_date = x },
                "TradeTime" => if let Some(x) = wire::get_bytes(f, bytes) { v.trade_time = x },
                "TradeType" => if let Some(x) = wire::get_char(f, bytes) { v.trade_type = x },
                "PriceSource" => if let Some(x) = wire::get_char(f, bytes) { v.price_source = x },
                "TraderID" => if let Some(x) = wire::get_bytes(f, bytes) { v.trader_id = x },
                "OrderLocalID" => if let Some(x) = wire::get_bytes(f, bytes) { v.order_local_id = x },
                "ClearingPartID" => if let Some(x) = wire::get_bytes(f, bytes) { v.clearing_part_id = x },
                "BusinessUnit" => if let Some(x) = wire::get_bytes(f, bytes) { v.business_unit = x },
                "SequenceNo" => if let Some(x) = wire::get_i32(f, bytes) { v.sequence_no = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "BrokerOrderSeq" => if let Some(x) = wire::get_i32(f, bytes) { v.broker_order_seq = x },
                "TradeSource" => if let Some(x) = wire::get_char(f, bytes) { v.trade_source = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                "InstrumentID" => if let Some(x) = wire::get_bytes(f, bytes) { v.instrument_id = x },
                "ExchangeInstID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_inst_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "reserve1" => wire::put_bytes(f, out, &self.reserve1),
                "OrderRef" => wire::put_bytes(f, out, &self.order_ref),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "TradeID" => wire::put_bytes(f, out, &self.trade_id),
                "Direction" => wire::put_char(f, out, self.direction),
                "OrderSysID" => wire::put_bytes(f, out, &self.order_sys_id),
                "ParticipantID" => wire::put_bytes(f, out, &self.participant_id),
                "ClientID" => wire::put_bytes(f, out, &self.client_id),
                "TradingRole" => wire::put_char(f, out, self.trading_role),
                "reserve2" => wire::put_bytes(f, out, &self.reserve2),
                "OffsetFlag" => wire::put_char(f, out, self.offset_flag),
                "HedgeFlag" => wire::put_char(f, out, self.hedge_flag),
                "Price" => wire::put_f64(f, out, self.price),
                "Volume" => wire::put_i32(f, out, self.volume),
                "TradeDate" => wire::put_bytes(f, out, &self.trade_date),
                "TradeTime" => wire::put_bytes(f, out, &self.trade_time),
                "TradeType" => wire::put_char(f, out, self.trade_type),
                "PriceSource" => wire::put_char(f, out, self.price_source),
                "TraderID" => wire::put_bytes(f, out, &self.trader_id),
                "OrderLocalID" => wire::put_bytes(f, out, &self.order_local_id),
                "ClearingPartID" => wire::put_bytes(f, out, &self.clearing_part_id),
                "BusinessUnit" => wire::put_bytes(f, out, &self.business_unit),
                "SequenceNo" => wire::put_i32(f, out, self.sequence_no),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "BrokerOrderSeq" => wire::put_i32(f, out, self.broker_order_seq),
                "TradeSource" => wire::put_char(f, out, self.trade_source),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                "InstrumentID" => wire::put_bytes(f, out, &self.instrument_id),
                "ExchangeInstID" => wire::put_bytes(f, out, &self.exchange_inst_id),
                _ => {}
            }
        }
    }
}

impl Fields for TradeField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("InvestorID", FieldKind::Bytes),
        ("reserve1", FieldKind::Bytes),
        ("OrderRef", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("TradeID", FieldKind::Bytes),
        ("Direction", FieldKind::Char),
        ("OrderSysID", FieldKind::Bytes),
        ("ParticipantID", FieldKind::Bytes),
        ("ClientID", FieldKind::Bytes),
        ("TradingRole", FieldKind::Char),
        ("reserve2", FieldKind::Bytes),
        ("OffsetFlag", FieldKind::Char),
        ("HedgeFlag", FieldKind::Char),
        ("Price", FieldKind::F64),
        ("Volume", FieldKind::I32),
        ("TradeDate", FieldKind::Bytes),
        ("TradeTime", FieldKind::Bytes),
        ("TradeType", FieldKind::Char),
        ("PriceSource", FieldKind::Char),
        ("TraderID", FieldKind::Bytes),
        ("OrderLocalID", FieldKind::Bytes),
        ("ClearingPartID", FieldKind::Bytes),
        ("BusinessUnit", FieldKind::Bytes),
        ("SequenceNo", FieldKind::I32),
        ("TradingDay", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("BrokerOrderSeq", FieldKind::I32),
        ("TradeSource", FieldKind::Char),
        ("InvestUnitID", FieldKind::Bytes),
        ("InstrumentID", FieldKind::Bytes),
        ("ExchangeInstID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "reserve1" => Some(FieldValue::Bytes(self.reserve1.clone())),
            "OrderRef" => Some(FieldValue::Bytes(self.order_ref.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "TradeID" => Some(FieldValue::Bytes(self.trade_id.clone())),
            "Direction" => Some(FieldValue::Char(self.direction)),
            "OrderSysID" => Some(FieldValue::Bytes(self.order_sys_id.clone())),
            "ParticipantID" => Some(FieldValue::Bytes(self.participant_id.clone())),
            "ClientID" => Some(FieldValue::Bytes(self.client_id.clone())),
            "TradingRole" => Some(FieldValue::Char(self.trading_role)),
            "reserve2" => Some(FieldValue::Bytes(self.reserve2.clone())),
            "OffsetFlag" => Some(FieldValue::Char(self.offset_flag)),
            "HedgeFlag" => Some(FieldValue::Char(self.hedge_flag)),
            "Price" => Some(FieldValue::F64(self.price)),
            "Volume" => Some(FieldValue::I32(self.volume)),
            "TradeDate" => Some(FieldValue::Bytes(self.trade_date.clone())),
            "TradeTime" => Some(FieldValue::Bytes(self.trade_time.clone())),
            "TradeType" => Some(FieldValue::Char(self.trade_type)),
            "PriceSource" => Some(FieldValue::Char(self.price_source)),
            "TraderID" => Some(FieldValue::Bytes(self.trader_id.clone())),
            "OrderLocalID" => Some(FieldValue::Bytes(self.order_local_id.clone())),
            "ClearingPartID" => Some(FieldValue::Bytes(self.clearing_part_id.clone())),
            "BusinessUnit" => Some(FieldValue::Bytes(self.business_unit.clone())),
            "SequenceNo" => Some(FieldValue::I32(self.sequence_no)),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "BrokerOrderSeq" => Some(FieldValue::I32(self.broker_order_seq)),
            "TradeSource" => Some(FieldValue::Char(self.trade_source)),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            "InstrumentID" => Some(FieldValue::Bytes(self.instrument_id.clone())),
            "ExchangeInstID" => Some(FieldValue::Bytes(self.exchange_inst_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("reserve1", FieldValue::Bytes(x)) => { self.reserve1 = x; true }
            ("OrderRef", FieldValue::Bytes(x)) => { self.order_ref = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("TradeID", FieldValue::Bytes(x)) => { self.trade_id = x; true }
            ("Direction", FieldValue::Char(x)) => { self.direction = x; true }
            ("OrderSysID", FieldValue::Bytes(x)) => { self.order_sys_id = x; true }
            ("ParticipantID", FieldValue::Bytes(x)) => { self.participant_id = x; true }
            ("ClientID", FieldValue::Bytes(x)) => { self.client_id = x; true }
            ("TradingRole", FieldValue::Char(x)) => { self.trading_role = x; true }
            ("reserve2", FieldValue::Bytes(x)) => { self.reserve2 = x; true }
            ("OffsetFlag", FieldValue::Char(x)) => { self.offset_flag = x; true }
            ("HedgeFlag", FieldValue::Char(x)) => { self.hedge_flag = x; true }
            ("Price", FieldValue::F64(x)) => { self.price = x; true }
            ("Volume", FieldValue::I32(x)) => { self.volume = x; true }
            ("TradeDate", FieldValue::Bytes(x)) => { self.trade_date = x; true }
            ("TradeTime", FieldValue::Bytes(x)) => { self.trade_time = x; true }
            ("TradeType", FieldValue::Char(x)) => { self.trade_type = x; true }
            ("PriceSource", FieldValue::Char(x)) => { self.price_source = x; true }
            ("TraderID", FieldValue::Bytes(x)) => { self.trader_id = x; true }
            ("OrderLocalID", FieldValue::Bytes(x)) => { self.order_local_id = x; true }
            ("ClearingPartID", FieldValue::Bytes(x)) => { self.clearing_part_id = x; true }
            ("BusinessUnit", FieldValue::Bytes(x)) => { self.business_unit = x; true }
            ("SequenceNo", FieldValue::I32(x)) => { self.sequence_no = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("BrokerOrderSeq", FieldValue::I32(x)) => { self.broker_order_seq = x; true }
            ("TradeSource", FieldValue::Char(x)) => { self.trade_source = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            ("InstrumentID", FieldValue::Bytes(x)) => { self.instrument_id = x; true }
            ("ExchangeInstID", FieldValue::Bytes(x)) => { self.exchange_inst_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcTradingAccountField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradingAccountField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `AccountID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub account_id: Text,
    /// `PreMortgage` (F64).
    pub pre_mortgage: f64,
    /// `PreCredit` (F64).
    pub pre_credit: f64,
    /// `PreDeposit` (F64).
    pub pre_deposit: f64,
    /// `PreBalance` (F64).
    pub pre_balance: f64,
    /// `PreMargin` (F64).
    pub pre_margin: f64,
    /// `InterestBase` (F64).
    pub interest_base: f64,
    /// `Interest` (F64).
    pub interest: f64,
    /// `Deposit` (F64).
    pub deposit: f64,
    /// `Withdraw` (F64).
    pub withdraw: f64,
    /// `FrozenMargin` (F64).
    pub frozen_margin: f64,
    /// `FrozenCash` (F64).
    pub frozen_cash: f64,
    /// `FrozenCommission` (F64).
    pub frozen_commission: f64,
    /// `CurrMargin` (F64).
    pub curr_margin: f64,
    /// `CashIn` (F64).
    pub cash_in: f64,
    /// `Commission` (F64).
    pub commission: f64,
    /// `CloseProfit` (F64).
    pub close_profit: f64,
    /// `PositionProfit` (F64).
    pub position_profit: f64,
    /// `Balance` (F64).
    pub balance: f64,
    /// `Available` (F64).
    pub available: f64,
    /// `WithdrawQuota` (F64).
    pub withdraw_quota: f64,
    /// `Reserve` (F64).
    pub reserve: f64,
    /// `TradingDay` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub trading_day: Text,
    /// `SettlementID` (I32).
    pub settlement_id: i32,
    /// `Credit` (F64).
    pub credit: f64,
    /// `Mortgage` (F64).
    pub mortgage: f64,
    /// `ExchangeMargin` (F64).
    pub exchange_margin: f64,
    /// `DeliveryMargin` (F64).
    pub delivery_margin: f64,
    /// `ExchangeDeliveryMargin` (F64).
    pub exchange_delivery_margin: f64,
    /// `ReserveBalance` (F64).
    pub reserve_balance: f64,
    /// `CurrencyID` (Bytes). char[N]: ctp-6.7.7-linux 4, atp-6.3.15-linux 4.
    pub currency_id: Text,
    /// `PreFundMortgageIn` (F64).
    pub pre_fund_mortgage_in: f64,
    /// `PreFundMortgageOut` (F64).
    pub pre_fund_mortgage_out: f64,
    /// `FundMortgageIn` (F64).
    pub fund_mortgage_in: f64,
    /// `FundMortgageOut` (F64).
    pub fund_mortgage_out: f64,
    /// `FundMortgageAvailable` (F64).
    pub fund_mortgage_available: f64,
    /// `MortgageableFund` (F64).
    pub mortgageable_fund: f64,
    /// `SpecProductMargin` (F64).
    pub spec_product_margin: f64,
    /// `SpecProductFrozenMargin` (F64).
    pub spec_product_frozen_margin: f64,
    /// `SpecProductCommission` (F64).
    pub spec_product_commission: f64,
    /// `SpecProductFrozenCommission` (F64).
    pub spec_product_frozen_commission: f64,
    /// `SpecProductPositionProfit` (F64).
    pub spec_product_position_profit: f64,
    /// `SpecProductCloseProfit` (F64).
    pub spec_product_close_profit: f64,
    /// `SpecProductPositionProfitByAlg` (F64).
    pub spec_product_position_profit_by_alg: f64,
    /// `SpecProductExchangeMargin` (F64).
    pub spec_product_exchange_margin: f64,
    /// `BizType` (Char).
    pub biz_type: u8,
    /// `FrozenSwap` (F64).
    pub frozen_swap: f64,
    /// `RemainSwap` (F64).
    pub remain_swap: f64,
}

impl Wire for TradingAccountField {
    const C_NAME: &'static str = "CThostFtdcTradingAccountField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "AccountID" => if let Some(x) = wire::get_bytes(f, bytes) { v.account_id = x },
                "PreMortgage" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_mortgage = x },
                "PreCredit" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_credit = x },
                "PreDeposit" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_deposit = x },
                "PreBalance" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_balance = x },
                "PreMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_margin = x },
                "InterestBase" => if let Some(x) = wire::get_f64(f, bytes) { v.interest_base = x },
                "Interest" => if let Some(x) = wire::get_f64(f, bytes) { v.interest = x },
                "Deposit" => if let Some(x) = wire::get_f64(f, bytes) { v.deposit = x },
                "Withdraw" => if let Some(x) = wire::get_f64(f, bytes) { v.withdraw = x },
                "FrozenMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.frozen_margin = x },
                "FrozenCash" => if let Some(x) = wire::get_f64(f, bytes) { v.frozen_cash = x },
                "FrozenCommission" => if let Some(x) = wire::get_f64(f, bytes) { v.frozen_commission = x },
                "CurrMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.curr_margin = x },
                "CashIn" => if let Some(x) = wire::get_f64(f, bytes) { v.cash_in = x },
                "Commission" => if let Some(x) = wire::get_f64(f, bytes) { v.commission = x },
                "CloseProfit" => if let Some(x) = wire::get_f64(f, bytes) { v.close_profit = x },
                "PositionProfit" => if let Some(x) = wire::get_f64(f, bytes) { v.position_profit = x },
                "Balance" => if let Some(x) = wire::get_f64(f, bytes) { v.balance = x },
                "Available" => if let Some(x) = wire::get_f64(f, bytes) { v.available = x },
                "WithdrawQuota" => if let Some(x) = wire::get_f64(f, bytes) { v.withdraw_quota = x },
                "Reserve" => if let Some(x) = wire::get_f64(f, bytes) { v.reserve = x },
                "TradingDay" => if let Some(x) = wire::get_bytes(f, bytes) { v.trading_day = x },
                "SettlementID" => if let Some(x) = wire::get_i32(f, bytes) { v.settlement_id = x },
                "Credit" => if let Some(x) = wire::get_f64(f, bytes) { v.credit = x },
                "Mortgage" => if let Some(x) = wire::get_f64(f, bytes) { v.mortgage = x },
                "ExchangeMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.exchange_margin = x },
                "DeliveryMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.delivery_margin = x },
                "ExchangeDeliveryMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.exchange_delivery_margin = x },
                "ReserveBalance" => if let Some(x) = wire::get_f64(f, bytes) { v.reserve_balance = x },
                "CurrencyID" => if let Some(x) = wire::get_bytes(f, bytes) { v.currency_id = x },
                "PreFundMortgageIn" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_fund_mortgage_in = x },
                "PreFundMortgageOut" => if let Some(x) = wire::get_f64(f, bytes) { v.pre_fund_mortgage_out = x },
                "FundMortgageIn" => if let Some(x) = wire::get_f64(f, bytes) { v.fund_mortgage_in = x },
                "FundMortgageOut" => if let Some(x) = wire::get_f64(f, bytes) { v.fund_mortgage_out = x },
                "FundMortgageAvailable" => if let Some(x) = wire::get_f64(f, bytes) { v.fund_mortgage_available = x },
                "MortgageableFund" => if let Some(x) = wire::get_f64(f, bytes) { v.mortgageable_fund = x },
                "SpecProductMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_margin = x },
                "SpecProductFrozenMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_frozen_margin = x },
                "SpecProductCommission" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_commission = x },
                "SpecProductFrozenCommission" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_frozen_commission = x },
                "SpecProductPositionProfit" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_position_profit = x },
                "SpecProductCloseProfit" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_close_profit = x },
                "SpecProductPositionProfitByAlg" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_position_profit_by_alg = x },
                "SpecProductExchangeMargin" => if let Some(x) = wire::get_f64(f, bytes) { v.spec_product_exchange_margin = x },
                "BizType" => if let Some(x) = wire::get_char(f, bytes) { v.biz_type = x },
                "FrozenSwap" => if let Some(x) = wire::get_f64(f, bytes) { v.frozen_swap = x },
                "RemainSwap" => if let Some(x) = wire::get_f64(f, bytes) { v.remain_swap = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "AccountID" => wire::put_bytes(f, out, &self.account_id),
                "PreMortgage" => wire::put_f64(f, out, self.pre_mortgage),
                "PreCredit" => wire::put_f64(f, out, self.pre_credit),
                "PreDeposit" => wire::put_f64(f, out, self.pre_deposit),
                "PreBalance" => wire::put_f64(f, out, self.pre_balance),
                "PreMargin" => wire::put_f64(f, out, self.pre_margin),
                "InterestBase" => wire::put_f64(f, out, self.interest_base),
                "Interest" => wire::put_f64(f, out, self.interest),
                "Deposit" => wire::put_f64(f, out, self.deposit),
                "Withdraw" => wire::put_f64(f, out, self.withdraw),
                "FrozenMargin" => wire::put_f64(f, out, self.frozen_margin),
                "FrozenCash" => wire::put_f64(f, out, self.frozen_cash),
                "FrozenCommission" => wire::put_f64(f, out, self.frozen_commission),
                "CurrMargin" => wire::put_f64(f, out, self.curr_margin),
                "CashIn" => wire::put_f64(f, out, self.cash_in),
                "Commission" => wire::put_f64(f, out, self.commission),
                "CloseProfit" => wire::put_f64(f, out, self.close_profit),
                "PositionProfit" => wire::put_f64(f, out, self.position_profit),
                "Balance" => wire::put_f64(f, out, self.balance),
                "Available" => wire::put_f64(f, out, self.available),
                "WithdrawQuota" => wire::put_f64(f, out, self.withdraw_quota),
                "Reserve" => wire::put_f64(f, out, self.reserve),
                "TradingDay" => wire::put_bytes(f, out, &self.trading_day),
                "SettlementID" => wire::put_i32(f, out, self.settlement_id),
                "Credit" => wire::put_f64(f, out, self.credit),
                "Mortgage" => wire::put_f64(f, out, self.mortgage),
                "ExchangeMargin" => wire::put_f64(f, out, self.exchange_margin),
                "DeliveryMargin" => wire::put_f64(f, out, self.delivery_margin),
                "ExchangeDeliveryMargin" => wire::put_f64(f, out, self.exchange_delivery_margin),
                "ReserveBalance" => wire::put_f64(f, out, self.reserve_balance),
                "CurrencyID" => wire::put_bytes(f, out, &self.currency_id),
                "PreFundMortgageIn" => wire::put_f64(f, out, self.pre_fund_mortgage_in),
                "PreFundMortgageOut" => wire::put_f64(f, out, self.pre_fund_mortgage_out),
                "FundMortgageIn" => wire::put_f64(f, out, self.fund_mortgage_in),
                "FundMortgageOut" => wire::put_f64(f, out, self.fund_mortgage_out),
                "FundMortgageAvailable" => wire::put_f64(f, out, self.fund_mortgage_available),
                "MortgageableFund" => wire::put_f64(f, out, self.mortgageable_fund),
                "SpecProductMargin" => wire::put_f64(f, out, self.spec_product_margin),
                "SpecProductFrozenMargin" => wire::put_f64(f, out, self.spec_product_frozen_margin),
                "SpecProductCommission" => wire::put_f64(f, out, self.spec_product_commission),
                "SpecProductFrozenCommission" => wire::put_f64(f, out, self.spec_product_frozen_commission),
                "SpecProductPositionProfit" => wire::put_f64(f, out, self.spec_product_position_profit),
                "SpecProductCloseProfit" => wire::put_f64(f, out, self.spec_product_close_profit),
                "SpecProductPositionProfitByAlg" => wire::put_f64(f, out, self.spec_product_position_profit_by_alg),
                "SpecProductExchangeMargin" => wire::put_f64(f, out, self.spec_product_exchange_margin),
                "BizType" => wire::put_char(f, out, self.biz_type),
                "FrozenSwap" => wire::put_f64(f, out, self.frozen_swap),
                "RemainSwap" => wire::put_f64(f, out, self.remain_swap),
                _ => {}
            }
        }
    }
}

impl Fields for TradingAccountField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("AccountID", FieldKind::Bytes),
        ("PreMortgage", FieldKind::F64),
        ("PreCredit", FieldKind::F64),
        ("PreDeposit", FieldKind::F64),
        ("PreBalance", FieldKind::F64),
        ("PreMargin", FieldKind::F64),
        ("InterestBase", FieldKind::F64),
        ("Interest", FieldKind::F64),
        ("Deposit", FieldKind::F64),
        ("Withdraw", FieldKind::F64),
        ("FrozenMargin", FieldKind::F64),
        ("FrozenCash", FieldKind::F64),
        ("FrozenCommission", FieldKind::F64),
        ("CurrMargin", FieldKind::F64),
        ("CashIn", FieldKind::F64),
        ("Commission", FieldKind::F64),
        ("CloseProfit", FieldKind::F64),
        ("PositionProfit", FieldKind::F64),
        ("Balance", FieldKind::F64),
        ("Available", FieldKind::F64),
        ("WithdrawQuota", FieldKind::F64),
        ("Reserve", FieldKind::F64),
        ("TradingDay", FieldKind::Bytes),
        ("SettlementID", FieldKind::I32),
        ("Credit", FieldKind::F64),
        ("Mortgage", FieldKind::F64),
        ("ExchangeMargin", FieldKind::F64),
        ("DeliveryMargin", FieldKind::F64),
        ("ExchangeDeliveryMargin", FieldKind::F64),
        ("ReserveBalance", FieldKind::F64),
        ("CurrencyID", FieldKind::Bytes),
        ("PreFundMortgageIn", FieldKind::F64),
        ("PreFundMortgageOut", FieldKind::F64),
        ("FundMortgageIn", FieldKind::F64),
        ("FundMortgageOut", FieldKind::F64),
        ("FundMortgageAvailable", FieldKind::F64),
        ("MortgageableFund", FieldKind::F64),
        ("SpecProductMargin", FieldKind::F64),
        ("SpecProductFrozenMargin", FieldKind::F64),
        ("SpecProductCommission", FieldKind::F64),
        ("SpecProductFrozenCommission", FieldKind::F64),
        ("SpecProductPositionProfit", FieldKind::F64),
        ("SpecProductCloseProfit", FieldKind::F64),
        ("SpecProductPositionProfitByAlg", FieldKind::F64),
        ("SpecProductExchangeMargin", FieldKind::F64),
        ("BizType", FieldKind::Char),
        ("FrozenSwap", FieldKind::F64),
        ("RemainSwap", FieldKind::F64),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "AccountID" => Some(FieldValue::Bytes(self.account_id.clone())),
            "PreMortgage" => Some(FieldValue::F64(self.pre_mortgage)),
            "PreCredit" => Some(FieldValue::F64(self.pre_credit)),
            "PreDeposit" => Some(FieldValue::F64(self.pre_deposit)),
            "PreBalance" => Some(FieldValue::F64(self.pre_balance)),
            "PreMargin" => Some(FieldValue::F64(self.pre_margin)),
            "InterestBase" => Some(FieldValue::F64(self.interest_base)),
            "Interest" => Some(FieldValue::F64(self.interest)),
            "Deposit" => Some(FieldValue::F64(self.deposit)),
            "Withdraw" => Some(FieldValue::F64(self.withdraw)),
            "FrozenMargin" => Some(FieldValue::F64(self.frozen_margin)),
            "FrozenCash" => Some(FieldValue::F64(self.frozen_cash)),
            "FrozenCommission" => Some(FieldValue::F64(self.frozen_commission)),
            "CurrMargin" => Some(FieldValue::F64(self.curr_margin)),
            "CashIn" => Some(FieldValue::F64(self.cash_in)),
            "Commission" => Some(FieldValue::F64(self.commission)),
            "CloseProfit" => Some(FieldValue::F64(self.close_profit)),
            "PositionProfit" => Some(FieldValue::F64(self.position_profit)),
            "Balance" => Some(FieldValue::F64(self.balance)),
            "Available" => Some(FieldValue::F64(self.available)),
            "WithdrawQuota" => Some(FieldValue::F64(self.withdraw_quota)),
            "Reserve" => Some(FieldValue::F64(self.reserve)),
            "TradingDay" => Some(FieldValue::Bytes(self.trading_day.clone())),
            "SettlementID" => Some(FieldValue::I32(self.settlement_id)),
            "Credit" => Some(FieldValue::F64(self.credit)),
            "Mortgage" => Some(FieldValue::F64(self.mortgage)),
            "ExchangeMargin" => Some(FieldValue::F64(self.exchange_margin)),
            "DeliveryMargin" => Some(FieldValue::F64(self.delivery_margin)),
            "ExchangeDeliveryMargin" => Some(FieldValue::F64(self.exchange_delivery_margin)),
            "ReserveBalance" => Some(FieldValue::F64(self.reserve_balance)),
            "CurrencyID" => Some(FieldValue::Bytes(self.currency_id.clone())),
            "PreFundMortgageIn" => Some(FieldValue::F64(self.pre_fund_mortgage_in)),
            "PreFundMortgageOut" => Some(FieldValue::F64(self.pre_fund_mortgage_out)),
            "FundMortgageIn" => Some(FieldValue::F64(self.fund_mortgage_in)),
            "FundMortgageOut" => Some(FieldValue::F64(self.fund_mortgage_out)),
            "FundMortgageAvailable" => Some(FieldValue::F64(self.fund_mortgage_available)),
            "MortgageableFund" => Some(FieldValue::F64(self.mortgageable_fund)),
            "SpecProductMargin" => Some(FieldValue::F64(self.spec_product_margin)),
            "SpecProductFrozenMargin" => Some(FieldValue::F64(self.spec_product_frozen_margin)),
            "SpecProductCommission" => Some(FieldValue::F64(self.spec_product_commission)),
            "SpecProductFrozenCommission" => Some(FieldValue::F64(self.spec_product_frozen_commission)),
            "SpecProductPositionProfit" => Some(FieldValue::F64(self.spec_product_position_profit)),
            "SpecProductCloseProfit" => Some(FieldValue::F64(self.spec_product_close_profit)),
            "SpecProductPositionProfitByAlg" => Some(FieldValue::F64(self.spec_product_position_profit_by_alg)),
            "SpecProductExchangeMargin" => Some(FieldValue::F64(self.spec_product_exchange_margin)),
            "BizType" => Some(FieldValue::Char(self.biz_type)),
            "FrozenSwap" => Some(FieldValue::F64(self.frozen_swap)),
            "RemainSwap" => Some(FieldValue::F64(self.remain_swap)),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("AccountID", FieldValue::Bytes(x)) => { self.account_id = x; true }
            ("PreMortgage", FieldValue::F64(x)) => { self.pre_mortgage = x; true }
            ("PreCredit", FieldValue::F64(x)) => { self.pre_credit = x; true }
            ("PreDeposit", FieldValue::F64(x)) => { self.pre_deposit = x; true }
            ("PreBalance", FieldValue::F64(x)) => { self.pre_balance = x; true }
            ("PreMargin", FieldValue::F64(x)) => { self.pre_margin = x; true }
            ("InterestBase", FieldValue::F64(x)) => { self.interest_base = x; true }
            ("Interest", FieldValue::F64(x)) => { self.interest = x; true }
            ("Deposit", FieldValue::F64(x)) => { self.deposit = x; true }
            ("Withdraw", FieldValue::F64(x)) => { self.withdraw = x; true }
            ("FrozenMargin", FieldValue::F64(x)) => { self.frozen_margin = x; true }
            ("FrozenCash", FieldValue::F64(x)) => { self.frozen_cash = x; true }
            ("FrozenCommission", FieldValue::F64(x)) => { self.frozen_commission = x; true }
            ("CurrMargin", FieldValue::F64(x)) => { self.curr_margin = x; true }
            ("CashIn", FieldValue::F64(x)) => { self.cash_in = x; true }
            ("Commission", FieldValue::F64(x)) => { self.commission = x; true }
            ("CloseProfit", FieldValue::F64(x)) => { self.close_profit = x; true }
            ("PositionProfit", FieldValue::F64(x)) => { self.position_profit = x; true }
            ("Balance", FieldValue::F64(x)) => { self.balance = x; true }
            ("Available", FieldValue::F64(x)) => { self.available = x; true }
            ("WithdrawQuota", FieldValue::F64(x)) => { self.withdraw_quota = x; true }
            ("Reserve", FieldValue::F64(x)) => { self.reserve = x; true }
            ("TradingDay", FieldValue::Bytes(x)) => { self.trading_day = x; true }
            ("SettlementID", FieldValue::I32(x)) => { self.settlement_id = x; true }
            ("Credit", FieldValue::F64(x)) => { self.credit = x; true }
            ("Mortgage", FieldValue::F64(x)) => { self.mortgage = x; true }
            ("ExchangeMargin", FieldValue::F64(x)) => { self.exchange_margin = x; true }
            ("DeliveryMargin", FieldValue::F64(x)) => { self.delivery_margin = x; true }
            ("ExchangeDeliveryMargin", FieldValue::F64(x)) => { self.exchange_delivery_margin = x; true }
            ("ReserveBalance", FieldValue::F64(x)) => { self.reserve_balance = x; true }
            ("CurrencyID", FieldValue::Bytes(x)) => { self.currency_id = x; true }
            ("PreFundMortgageIn", FieldValue::F64(x)) => { self.pre_fund_mortgage_in = x; true }
            ("PreFundMortgageOut", FieldValue::F64(x)) => { self.pre_fund_mortgage_out = x; true }
            ("FundMortgageIn", FieldValue::F64(x)) => { self.fund_mortgage_in = x; true }
            ("FundMortgageOut", FieldValue::F64(x)) => { self.fund_mortgage_out = x; true }
            ("FundMortgageAvailable", FieldValue::F64(x)) => { self.fund_mortgage_available = x; true }
            ("MortgageableFund", FieldValue::F64(x)) => { self.mortgageable_fund = x; true }
            ("SpecProductMargin", FieldValue::F64(x)) => { self.spec_product_margin = x; true }
            ("SpecProductFrozenMargin", FieldValue::F64(x)) => { self.spec_product_frozen_margin = x; true }
            ("SpecProductCommission", FieldValue::F64(x)) => { self.spec_product_commission = x; true }
            ("SpecProductFrozenCommission", FieldValue::F64(x)) => { self.spec_product_frozen_commission = x; true }
            ("SpecProductPositionProfit", FieldValue::F64(x)) => { self.spec_product_position_profit = x; true }
            ("SpecProductCloseProfit", FieldValue::F64(x)) => { self.spec_product_close_profit = x; true }
            ("SpecProductPositionProfitByAlg", FieldValue::F64(x)) => { self.spec_product_position_profit_by_alg = x; true }
            ("SpecProductExchangeMargin", FieldValue::F64(x)) => { self.spec_product_exchange_margin = x; true }
            ("BizType", FieldValue::Char(x)) => { self.biz_type = x; true }
            ("FrozenSwap", FieldValue::F64(x)) => { self.frozen_swap = x; true }
            ("RemainSwap", FieldValue::F64(x)) => { self.remain_swap = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcTradingCodeField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradingCodeField {
    /// `InvestorID` (Bytes). char[N]: ctp-6.7.7-linux 13, atp-6.3.15-linux 13.
    pub investor_id: Text,
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `ExchangeID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub exchange_id: Text,
    /// `ClientID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub client_id: Text,
    /// `IsActive` (I32).
    pub is_active: i32,
    /// `ClientIDType` (Char).
    pub client_id_type: u8,
    /// `BranchID` (Bytes). char[N]: ctp-6.7.7-linux 9, atp-6.3.15-linux 9.
    pub branch_id: Text,
    /// `BizType` (Char).
    pub biz_type: u8,
    /// `InvestUnitID` (Bytes). char[N]: ctp-6.7.7-linux 17, atp-6.3.15-linux 17.
    pub invest_unit_id: Text,
}

impl Wire for TradingCodeField {
    const C_NAME: &'static str = "CThostFtdcTradingCodeField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "InvestorID" => if let Some(x) = wire::get_bytes(f, bytes) { v.investor_id = x },
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "ExchangeID" => if let Some(x) = wire::get_bytes(f, bytes) { v.exchange_id = x },
                "ClientID" => if let Some(x) = wire::get_bytes(f, bytes) { v.client_id = x },
                "IsActive" => if let Some(x) = wire::get_i32(f, bytes) { v.is_active = x },
                "ClientIDType" => if let Some(x) = wire::get_char(f, bytes) { v.client_id_type = x },
                "BranchID" => if let Some(x) = wire::get_bytes(f, bytes) { v.branch_id = x },
                "BizType" => if let Some(x) = wire::get_char(f, bytes) { v.biz_type = x },
                "InvestUnitID" => if let Some(x) = wire::get_bytes(f, bytes) { v.invest_unit_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "InvestorID" => wire::put_bytes(f, out, &self.investor_id),
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "ExchangeID" => wire::put_bytes(f, out, &self.exchange_id),
                "ClientID" => wire::put_bytes(f, out, &self.client_id),
                "IsActive" => wire::put_i32(f, out, self.is_active),
                "ClientIDType" => wire::put_char(f, out, self.client_id_type),
                "BranchID" => wire::put_bytes(f, out, &self.branch_id),
                "BizType" => wire::put_char(f, out, self.biz_type),
                "InvestUnitID" => wire::put_bytes(f, out, &self.invest_unit_id),
                _ => {}
            }
        }
    }
}

impl Fields for TradingCodeField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("InvestorID", FieldKind::Bytes),
        ("BrokerID", FieldKind::Bytes),
        ("ExchangeID", FieldKind::Bytes),
        ("ClientID", FieldKind::Bytes),
        ("IsActive", FieldKind::I32),
        ("ClientIDType", FieldKind::Char),
        ("BranchID", FieldKind::Bytes),
        ("BizType", FieldKind::Char),
        ("InvestUnitID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "InvestorID" => Some(FieldValue::Bytes(self.investor_id.clone())),
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "ExchangeID" => Some(FieldValue::Bytes(self.exchange_id.clone())),
            "ClientID" => Some(FieldValue::Bytes(self.client_id.clone())),
            "IsActive" => Some(FieldValue::I32(self.is_active)),
            "ClientIDType" => Some(FieldValue::Char(self.client_id_type)),
            "BranchID" => Some(FieldValue::Bytes(self.branch_id.clone())),
            "BizType" => Some(FieldValue::Char(self.biz_type)),
            "InvestUnitID" => Some(FieldValue::Bytes(self.invest_unit_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("InvestorID", FieldValue::Bytes(x)) => { self.investor_id = x; true }
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("ExchangeID", FieldValue::Bytes(x)) => { self.exchange_id = x; true }
            ("ClientID", FieldValue::Bytes(x)) => { self.client_id = x; true }
            ("IsActive", FieldValue::I32(x)) => { self.is_active = x; true }
            ("ClientIDType", FieldValue::Char(x)) => { self.client_id_type = x; true }
            ("BranchID", FieldValue::Bytes(x)) => { self.branch_id = x; true }
            ("BizType", FieldValue::Char(x)) => { self.biz_type = x; true }
            ("InvestUnitID", FieldValue::Bytes(x)) => { self.invest_unit_id = x; true }
            _ => false,
        }
    }
}

/// `CThostFtdcUserLogoutField`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UserLogoutField {
    /// `BrokerID` (Bytes). char[N]: ctp-6.7.7-linux 11, atp-6.3.15-linux 11.
    pub broker_id: Text,
    /// `UserID` (Bytes). char[N]: ctp-6.7.7-linux 16, atp-6.3.15-linux 16.
    pub user_id: Text,
}

impl Wire for UserLogoutField {
    const C_NAME: &'static str = "CThostFtdcUserLogoutField";
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self {
        let mut v = Self::default();
        for f in layout.fields {
            match f.name {
                "BrokerID" => if let Some(x) = wire::get_bytes(f, bytes) { v.broker_id = x },
                "UserID" => if let Some(x) = wire::get_bytes(f, bytes) { v.user_id = x },
                _ => {}
            }
        }
        v
    }
    fn encode(&self, layout: &StructLayout, out: &mut [u8]) {
        for f in layout.fields {
            match f.name {
                "BrokerID" => wire::put_bytes(f, out, &self.broker_id),
                "UserID" => wire::put_bytes(f, out, &self.user_id),
                _ => {}
            }
        }
    }
}

impl Fields for UserLogoutField {
    const FIELDS: &'static [(&'static str, FieldKind)] = &[
        ("BrokerID", FieldKind::Bytes),
        ("UserID", FieldKind::Bytes),
    ];
    fn get(&self, c_name: &str) -> Option<FieldValue> {
        match c_name {
            "BrokerID" => Some(FieldValue::Bytes(self.broker_id.clone())),
            "UserID" => Some(FieldValue::Bytes(self.user_id.clone())),
            _ => None,
        }
    }
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool {
        match (c_name, value) {
            ("BrokerID", FieldValue::Bytes(x)) => { self.broker_id = x; true }
            ("UserID", FieldValue::Bytes(x)) => { self.user_id = x; true }
            _ => false,
        }
    }
}
