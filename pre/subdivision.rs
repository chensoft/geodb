use tera::{Tera, Context};
use anyhow::Result;
use indexmap::IndexSet;

use super::filter;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Subdivision {
    /// e.g., "CN-SH"
    pub code: String,

    /// e.g., "CN"
    pub country: String,

    /// e.g., "Municipality"
    pub category: String,

    /// e.g., ""
    pub parent: String,

    /// e.g., "Shanghai"
    pub name: String,

    /// e.g., "上海市"
    pub native: String,
}

pub fn import() -> Result<Vec<Subdivision>> {
    let mut csv = csv::Reader::from_path("res/subdivision.csv")?;
    let mut vec = vec![];

    for val in csv.deserialize() {
        vec.push(val?);
    }

    Ok(vec)
}

pub fn codegen() -> Result<()> {
    let vec = import()?;
    let mut ctx = Context::new();

    let mut tpl = Tera::new("pre/*.j2")?;
    tpl.register_filter("underscore", filter::underscore);
    tpl.register_filter("category", filter::category);
    tpl.register_filter("parent", filter::parent);

    let categories = vec.iter().map(|v| v.category.clone()).collect::<IndexSet<_>>();

    ctx.insert("subdivisions", &vec);
    ctx.insert("categories", &categories);

    std::fs::write("target/autogen/subdivision.rs", tpl.render("subdivision.j2", &ctx)?)?;

    Ok(())
}