use tera::{Tera, Context};
use anyhow::Result;
use indexmap::IndexMap;

use super::filter;
use super::subdivision;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Country {
    /// e.g., "US"
    pub code2: String,

    /// e.g., "USA"
    pub code3: String,

    /// e.g., 840
    pub numeric: i32,

    /// e.g., "NA"
    pub continent: String,

    /// e.g., "ARIN"
    pub rir: String,

    /// e.g., false
    pub is_eu: bool,

    /// e.g., false
    pub is_eea: bool,

    /// e.g., true
    pub is_un: bool,

    /// e.g., "en-US,en-GB"
    pub languages: String,

    /// e.g., "USD"
    pub currency: String,

    /// e.g., "+1"
    pub dial: String,

    /// e.g., ".us"
    pub tld: String,

    /// e.g., "🇺🇸"
    pub flag: String,

    /// e.g., "United States"
    pub name: String,

    /// e.g., "United States of America"
    pub official: String,

    /// e.g., "Washington, D.C."
    pub capital: String,

    /// e.g., "US-NY"
    pub subdivisions: Vec<String>,
}

pub fn import() -> Result<IndexMap<String, Country>> {
    let mut csv = csv::Reader::from_path("res/country.csv")?;
    let mut map = IndexMap::new();

    for val in csv.deserialize() {
        let val: Country = val?;
        map.insert(val.code2.clone(), val);
    }

    Ok(map)
}

pub fn codegen() -> Result<()> {
    let mut countries = import()?;
    let subdivisions = subdivision::import()?;

    for val in subdivisions.into_iter() {
        countries[val.country.as_str()].subdivisions.push(val.code);
    }

    let mut context = Context::new();
    context.insert("countries", &countries.values().collect::<Vec<_>>());

    let mut template = Tera::new("pre/*.j2")?;
    template.register_filter("languages", filter::languages);
    template.register_filter("underscore", filter::underscore);
    std::fs::write("target/autogen/country.rs", template.render("country.j2", &context)?)?;

    Ok(())
}