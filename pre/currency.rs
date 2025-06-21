use tera::{Tera, Context};
use anyhow::Result;
use indexmap::IndexSet;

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

fn import() -> Result<Vec<Currency>> {
    let mut csv = csv::Reader::from_path("res/currency.csv")?;
    let mut vec = vec![];

    for val in csv.deserialize() {
        vec.push(val?);
    }

    Ok(vec)
}

pub fn codegen() -> Result<()> {
    let currencies = import()?;
    let units = currencies.iter().map(|v| v.unit.clone()).collect::<IndexSet<_>>();

    let mut context = Context::new();
    context.insert("currencies", &currencies);
    context.insert("units", &units);

    let template = Tera::new("pre/*.j2")?;
    std::fs::write("target/autogen/currency.rs", template.render("currency.j2", &context)?)?;

    Ok(())
}