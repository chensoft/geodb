use tera::{Tera, Context};
use anyhow::Result;
use indexmap::IndexMap;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Continent {
    /// e.g., "NA"
    pub code: String,

    /// e.g., "North America"
    pub name: String,
}

fn import() -> Result<IndexMap<String, Continent>> {
    let mut csv = csv::Reader::from_path("res/continent.csv")?;
    let mut map = IndexMap::new();

    for val in csv.deserialize() {
        let val: Continent = val?;
        map.insert(val.code.clone(), val);
    }

    Ok(map)
}

pub fn codegen() -> Result<()> {
    let map = import()?;
    let vec = map.values().collect::<Vec<_>>();
    let tpl = Tera::new("pre/*.j2")?;

    let mut ctx = Context::new();
    ctx.insert("vec", &vec);

    std::fs::write("target/autogen/continent.rs", tpl.render("continent.j2", &ctx)?)?;

    Ok(())
}