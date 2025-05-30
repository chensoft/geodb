use tera::{Tera, Context};
use anyhow::Result;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Continent {
    /// e.g., "NA"
    pub code: String,

    /// e.g., "North America"
    pub name: String,
}

fn import() -> Result<Vec<Continent>> {
    let mut csv = csv::Reader::from_path("res/continent.csv")?;
    let mut vec = vec![];

    for val in csv.deserialize() {
        vec.push(val?);
    }

    Ok(vec)
}

pub fn codegen() -> Result<()> {
    let vec = import()?;
    let tpl = Tera::new("pre/*.j2")?;

    let mut ctx = Context::new();
    ctx.insert("vec", &vec);

    std::fs::write("target/autogen/continent.rs", tpl.render("continent.j2", &ctx)?)?;

    Ok(())
}