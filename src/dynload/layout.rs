//! Struct layout tables: how a vendor struct of `ThostFtdcUserApiStruct.h` is laid out in memory, as
//! computed by `dynload/tools/gen_adapter.py` (x86-64 C rules) and carried by every adapter (`Adapter::structs`).

/// What a struct member holds. Every member of a vendor struct is declared with a data-type typedef of
/// one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// `char`.
    Char,
    /// `char[N]` (a NUL-terminated string field; `size` = N).
    Bytes,
    /// `short`.
    I16,
    /// `int`.
    I32,
    /// `double`.
    F64,
}

/// One member of a vendor struct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldLayout {
    /// The C member name, e.g. "BrokerID".
    pub name: &'static str,
    /// Byte offset from the start of the struct.
    pub offset: usize,
    /// Byte size (N for `Bytes`).
    pub size: usize,
    pub kind: FieldKind,
}

/// One vendor struct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructLayout {
    /// The C struct name, e.g. "CThostFtdcOrderField".
    pub name: &'static str,
    /// `sizeof`.
    pub size: usize,
    /// `alignof`.
    pub align: usize,
    /// Members in declaration order.
    pub fields: &'static [FieldLayout],
}

impl StructLayout {
    /// The member named `name`, if this layout has one.
    pub fn field(&self, name: &str) -> Option<&'static FieldLayout> {
        self.fields.iter().find(|f| f.name == name)
    }
}

/// The struct named `name` in `structs`, if any.
pub fn find_struct(structs: &'static [StructLayout], name: &str) -> Option<&'static StructLayout> {
    structs.iter().find(|s| s.name == name)
}
