//! Texts the app translates: a key of src/lang/<code>.json with its parameters.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamValue {
    Text(String),
    // None is what JSON.stringify writes for a number that is not one.
    Number(Option<f64>),
}

impl From<f64> for ParamValue {
    fn from(value: f64) -> Self {
        ParamValue::Number(Some(value))
    }
}

impl From<&str> for ParamValue {
    fn from(value: &str) -> Self {
        ParamValue::Text(value.to_string())
    }
}

pub type Params = IndexMap<String, ParamValue>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextKey {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Params>,
}

impl TextKey {
    pub fn new(key: impl Into<String>) -> Self {
        TextKey { key: key.into(), params: None }
    }

    pub fn with<const N: usize>(key: impl Into<String>, params: [(&str, ParamValue); N]) -> Self {
        TextKey { key: key.into(), params: Some(params_of(params)) }
    }
}

pub(crate) fn params_of<const N: usize>(params: [(&str, ParamValue); N]) -> Params {
    params.into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}

/// A counter-pick reason; delta is the score change it brought.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Reason {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub delta: Option<f64>,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional, type = "Record<string, string | number>"))]
    pub params: Option<Params>,
}

impl Reason {
    pub fn new(delta: f64, key: &str) -> Self {
        Reason { delta: Some(delta), key: key.to_string(), params: None }
    }

    pub fn with<const N: usize>(delta: f64, key: &str, params: [(&str, ParamValue); N]) -> Self {
        Reason { params: Some(params_of(params)), ..Reason::new(delta, key) }
    }
}
