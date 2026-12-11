//! Reading and writing one struct member by its layout, and the traits the generated vendor types
//! (`generated/types.rs`) implement.
//!
//! Native byte order (x86-64: little-endian). A reader returns None, and a writer writes nothing, when the
//! member's kind is not the one asked for or the member does not fit in the buffer; a generated type
//! then treats the member as absent (decode: default value; encode: not written).

use super::layout::{FieldKind, FieldLayout, StructLayout};
use super::types::Text;

/// A vendor struct type: decoded from / encoded into the bytes of a C struct laid out by a
/// `StructLayout` of the adapter in use.
pub trait Wire: Sized {
    /// The C struct name, e.g. "CThostFtdcOrderField".
    const C_NAME: &'static str;
    /// Every member of `layout` this type has is read from `bytes` (at least `layout.size` long); a
    /// member of this type that `layout` does not have keeps its default value.
    fn decode(layout: &StructLayout, bytes: &[u8]) -> Self;
    /// Every member of `layout` this type has is written into `out` (zeroed by the caller, at least
    /// `layout.size` long); a member of this type that `layout` does not have is dropped.
    fn encode(&self, layout: &StructLayout, out: &mut [u8]);
}

/// One member's value, by kind.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    Char(u8),
    Bytes(Text),
    I16(i16),
    I32(i32),
    F64(f64),
}

/// The member table of a generated vendor type, addressed by C member name.
pub trait Fields: Wire + Default {
    /// (C member name, kind) of every member of the type, in declaration order.
    const FIELDS: &'static [(&'static str, FieldKind)];
    /// The value of the member named `c_name`; None if the type has no such member.
    fn get(&self, c_name: &str) -> Option<FieldValue>;
    /// Set the member named `c_name`; false (nothing set) if the type has no such member or `value`
    /// is of another kind.
    fn set(&mut self, c_name: &str, value: FieldValue) -> bool;
}

fn span<'a>(f: &FieldLayout, kind: FieldKind, size: Option<usize>, bytes: &'a [u8]) -> Option<&'a [u8]> {
    if f.kind != kind || matches!(size, Some(s) if s != f.size) {
        return None;
    }
    bytes.get(f.offset..f.offset.checked_add(f.size)?)
}

fn span_mut<'a>(f: &FieldLayout, kind: FieldKind, size: Option<usize>, out: &'a mut [u8]) -> Option<&'a mut [u8]> {
    if f.kind != kind || matches!(size, Some(s) if s != f.size) {
        return None;
    }
    out.get_mut(f.offset..f.offset.checked_add(f.size)?)
}

pub fn get_char(f: &FieldLayout, bytes: &[u8]) -> Option<u8> {
    span(f, FieldKind::Char, Some(1), bytes).map(|b| b[0])
}

/// The bytes up to the first NUL (all N bytes if there is none).
pub fn get_bytes(f: &FieldLayout, bytes: &[u8]) -> Option<Text> {
    span(f, FieldKind::Bytes, None, bytes).map(|b| {
        let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        Text(b[..n].to_vec())
    })
}

pub fn get_i16(f: &FieldLayout, bytes: &[u8]) -> Option<i16> {
    span(f, FieldKind::I16, Some(2), bytes).map(|b| i16::from_ne_bytes([b[0], b[1]]))
}

pub fn get_i32(f: &FieldLayout, bytes: &[u8]) -> Option<i32> {
    span(f, FieldKind::I32, Some(4), bytes).map(|b| i32::from_ne_bytes([b[0], b[1], b[2], b[3]]))
}

pub fn get_f64(f: &FieldLayout, bytes: &[u8]) -> Option<f64> {
    span(f, FieldKind::F64, Some(8), bytes).map(|b| {
        let mut a = [0u8; 8];
        a.copy_from_slice(b);
        f64::from_ne_bytes(a)
    })
}

pub fn put_char(f: &FieldLayout, out: &mut [u8], v: u8) {
    if let Some(b) = span_mut(f, FieldKind::Char, Some(1), out) {
        b[0] = v;
    }
}

/// At most N-1 bytes of `v` (longer text is cut), then NUL up to N.
pub fn put_bytes(f: &FieldLayout, out: &mut [u8], v: &Text) {
    if let Some(b) = span_mut(f, FieldKind::Bytes, None, out) {
        if b.is_empty() {
            return;
        }
        let n = v.0.len().min(b.len() - 1);
        b[..n].copy_from_slice(&v.0[..n]);
        b[n..].fill(0);
    }
}

pub fn put_i16(f: &FieldLayout, out: &mut [u8], v: i16) {
    if let Some(b) = span_mut(f, FieldKind::I16, Some(2), out) {
        b.copy_from_slice(&v.to_ne_bytes());
    }
}

pub fn put_i32(f: &FieldLayout, out: &mut [u8], v: i32) {
    if let Some(b) = span_mut(f, FieldKind::I32, Some(4), out) {
        b.copy_from_slice(&v.to_ne_bytes());
    }
}

pub fn put_f64(f: &FieldLayout, out: &mut [u8], v: f64) {
    if let Some(b) = span_mut(f, FieldKind::F64, Some(8), out) {
        b.copy_from_slice(&v.to_ne_bytes());
    }
}
