use tera::{Tera, Context};
use anyhow::Result;
use indexmap::{IndexMap, IndexSet};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Currency {
    /// e.g., "USD"
    pub code: String,

    /// e.g., 840
    pub numeric: i32,

    /// e.g., 2
    pub minor: i32,

    /// e.g., "$"
    pub symbol: String,

    /// e.g., "Dollar"
    pub unit: String,

    /// e.g., "US Dollar"
    pub name: String,

    /// e.g., "US Dollars"
    pub plural: String,
}

fn import() -> Result<IndexMap<String, Currency>> {
    let mut csv = csv::Reader::from_path("res/currency.csv")?;
    let mut map = IndexMap::new();

    for val in csv.deserialize() {
        let val: Currency = val?;
        map.insert(val.code.clone(), val);
    }

    Ok(map)
}

pub fn codegen() -> Result<()> {
    let map = import()?;
    let tpl = Tera::new("pre/*.j2")?;
    let mut ctx = Context::new();

    let currencies = map.values().collect::<Vec<_>>();
    let units = map.values().map(|v| v.unit.clone()).collect::<IndexSet<_>>();

    ctx.insert("currencies", &currencies);
    ctx.insert("units", &units);

    std::fs::write("target/autogen/currency.rs", tpl.render("currency.j2", &ctx)?)?;

    Ok(())
}