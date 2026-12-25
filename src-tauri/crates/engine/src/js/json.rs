//! `JSON.stringify(value)`.

use std::io;

use serde::ser::{Error, Serialize};
use serde_json::ser::{Formatter, Serializer};

/// serde_json's compact output, except for numbers: it would write 5.0 where JavaScript writes
/// 5. NaN and the infinities never get here: both write them as null.
struct JsNumbers;

impl Formatter for JsNumbers {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        writer.write_all(super::number_to_string(value).as_bytes())
    }
}

/// The text JavaScript would write the answer as, numbers included.
pub fn to_json<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let mut bytes = Vec::new();
    value.serialize(&mut Serializer::with_formatter(&mut bytes, JsNumbers))?;
    String::from_utf8(bytes).map_err(serde_json::Error::custom)
}
