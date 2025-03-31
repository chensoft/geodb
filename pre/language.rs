use tera::{Tera, Context};
use anyhow::Result;
use indexmap::IndexMap;

use super::filter;
use super::country;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Language {
    /// e.g., "ja-JP"
    pub code: String,

    /// e.g., "Japanese (Japan)"
    pub name: String,

    /// e.g., "日本語 (日本)"
    pub native: String,
}

fn import() -> Result<IndexMap<String, Language>> {
    let mut csv = csv::Reader::from_path("res/language.csv")?;
    let mut map = IndexMap::new();

    let countries = country::import()?;

    for val in csv.deserialize() {
        let val: Language = val?;
        let code = val.code.clone();
        let name = val.name.clone();
        map.insert(val.code.clone(), val);

        // validate country code and name
        let Some((_, code)) = code.split_once("-") else {
            continue;
        };

        let country = countries.get(code).ok_or(anyhow!("language '{code}' code illegal"))?;
        let (name, _) = name.split_once('(').and_then(|s| s.1.rsplit_once(')')).ok_or(anyhow!("language '{code}' name empty"))?;

        assert_eq!(name, country.name, "language '{code}' '{}' '{}' name mismatch", name, country.name);
    }

    Ok(map)
}

pub fn codegen() -> Result<()> {
    let map = import()?;
    let vec = map.values().collect::<Vec<_>>();

    let mut tpl = Tera::new("pre/*.j2")?;
    tpl.register_filter("langtag", filter::langtag);
    tpl.register_filter("region", filter::region);
    tpl.register_filter("underscore", filter::underscore);

    let mut ctx = Context::new();
    ctx.insert("vec", &vec);

    std::fs::write("target/autogen/language.rs", tpl.render("language.j2", &ctx)?)?;

    Ok(())
}