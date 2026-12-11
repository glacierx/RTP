//! Value types shared by the request / callback layer.

use std::fmt;

use super::RspInfoField;

/// The raw bytes of a vendor string field, up to (not including) the first NUL. rtpx does no
/// character-set conversion: a vendor's text (often GBK) is handed over byte for byte.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Text(pub Vec<u8>);

impl Text {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The text as `&str` when every byte is ASCII.
    pub fn as_ascii(&self) -> Option<&str> {
        if self.0.is_ascii() {
            std::str::from_utf8(&self.0).ok()
        } else {
            None
        }
    }
}

impl From<&str> for Text {
    fn from(s: &str) -> Text {
        Text(s.as_bytes().to_vec())
    }
}

impl From<&[u8]> for Text {
    fn from(b: &[u8]) -> Text {
        Text(b.to_vec())
    }
}

impl From<Vec<u8>> for Text {
    fn from(b: Vec<u8>) -> Text {
        Text(b)
    }
}

impl fmt::Debug for Text {
    /// ASCII as a quoted string; anything else as hex bytes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.as_ascii() {
            Some(s) => write!(f, "Text({:?})", s),
            None => {
                write!(f, "Text(0x")?;
                for b in &self.0 {
                    write!(f, "{:02x}", b)?;
                }
                write!(f, ")")
            }
        }
    }
}

/// How the private / public flow is resumed after connecting (`THOST_TE_RESUME_TYPE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeType {
    /// From the start of the trading day.
    Restart,
    /// From where the previous connection left off.
    Resume,
    /// Only what is sent after logging in.
    Quick,
}

/// A response callback (`OnRsp…`): its data (None when the vendor passed a null pointer), its
/// `CThostFtdcRspInfoField` (None when null), the request id and whether it is the last of the
/// response.
#[derive(Debug, Clone, PartialEq)]
pub struct Rsp<T> {
    pub data: Option<T>,
    pub error: Option<RspInfoField>,
    pub request_id: i32,
    pub is_last: bool,
}

/// An error-return callback (`OnErrRtn…`): its data and its `CThostFtdcRspInfoField` (None when the
/// vendor passed a null pointer).
#[derive(Debug, Clone, PartialEq)]
pub struct ErrRtn<T> {
    pub data: Option<T>,
    pub error: Option<RspInfoField>,
}
