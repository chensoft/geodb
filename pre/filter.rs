use tera::{Value, Result};
use std::collections::HashMap;

pub fn languages(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    let val = val.as_str().unwrap_or("");
    let mut ret = "&[".to_string();

    for lang in val.split(",") {
        ret += format!("crate::Language::{},", lang.replace("-", "_").to_ascii_uppercase()).as_str();
    }

    ret += "]";

    Ok(Value::String(ret))
}

pub fn subdivisions(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    let val = val.as_str().unwrap_or("");
    let mut ret = "&[".to_string();

    for sub in val.split(",") {
        if sub.is_empty() {
            continue;
        }

        ret += format!("crate::Subdivision::{},", sub.replace("-", "_").to_ascii_uppercase()).as_str();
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

pub fn langtag(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    let val = val.as_str().unwrap_or("");
    match val.split_once("-") {
        Some((lang, _)) => Ok(Value::String(lang.to_ascii_uppercase())),
        None => Ok(Value::String(val.to_ascii_uppercase())),
    }
}

pub fn region(val: &Value, _: &HashMap<String, Value>) -> Result<Value> {
    let val = val.as_str().unwrap_or("");
    match val.split_once("-") {
        Some((_, code)) => Ok(Value::String(format!("Some(crate::Country::{code})"))),
        None => Ok(Value::String("None".to_string())),
    }
}