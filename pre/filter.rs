use tera::{Value, Result};
use std::collections::HashMap;

pub fn languages(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    let val = val.as_str().unwrap_or("");
    let mut ret = "&[".to_string();

    for lan in val.split(",") {
        ret += format!("crate::Language::{}, ", lan.replace("-", "_").to_ascii_uppercase()).as_str();
    }

    ret += "]";

    Ok(Value::String(ret))
}

pub fn underscore(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    Ok(Value::String(val.as_str().unwrap_or("").replace("-", "_")))
}

pub fn category(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    Ok(Value::String(val.as_str().unwrap_or("").replace(['-', ' '], "")))
}

pub fn parent(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    let val = val.as_str().unwrap_or("");
    match val.is_empty() {
        true => Ok(Value::String("None".into())),
        false => Ok(Value::String(format!("Some(Self::{})", val.replace("-", "_")))),
    }
}