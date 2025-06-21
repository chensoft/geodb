#![allow(clippy::upper_case_acronyms)]

use tera::{Tera, Context};
use anyhow::Result;
use indexmap::IndexMap;

use super::country;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RIR {
    /// e.g., "ARIN"
    pub code: String,

    /// e.g., "American Registry for Internet Numbers"
    pub name: String,

    /// e.g., "US"
    pub countries: Vec<String>,
}

pub fn import() -> Result<IndexMap<String, RIR>> {
    let mut csv = csv::Reader::from_path("res/rir.csv")?;
    let mut map = IndexMap::new();

    for val in csv.deserialize() {
        let val: RIR = val?;
        map.insert(val.code.clone(), val);
    }

    Ok(map)
}

pub fn codegen() -> Result<()> {
    let mut rirs = import()?;
    let countries = country::import()?;

    for val in countries.into_values() {
        rirs[val.rir.as_str()].countries.push(val.code2.clone());
    }

    let mut context = Context::new();
    context.insert("rirs", &rirs.values().collect::<Vec<_>>());

    let template = Tera::new("pre/*.j2")?;
    std::fs::write("target/autogen/rir.rs", template.render("rir.j2", &context)?)?;

    Ok(())
}