use tera::{Tera, Context};
use anyhow::Result;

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

fn import() -> Result<Vec<Language>> {
    let mut csv = csv::Reader::from_path("res/language.csv")?;
    let mut vec = vec![];

    let countries = country::import()?;

    for val in csv.deserialize() {
        let val: Language = val?;
        let code = val.code.clone();
        let name = val.name.clone();
        vec.push(val);

        // validate country code and name
        let Some((_, code)) = code.split_once("-") else {
            continue;
        };

        let country = countries.get(code).ok_or(anyhow!("language '{code}' code illegal"))?;
        let (name, _) = name.split_once('(').and_then(|s| s.1.rsplit_once(')')).ok_or(anyhow!("language '{code}' name empty"))?;

        assert_eq!(name, country.name, "language '{code}' '{}' '{}' name mismatch", name, country.name);
    }

    Ok(vec)
}

pub fn codegen() -> Result<()> {
    let languages = import()?;

    let mut ctx = Context::new();
    ctx.insert("languages", &languages);

    let mut template = Tera::new("pre/*.j2")?;
    template.register_filter("langtag", filter::langtag);
    template.register_filter("region", filter::region);
    template.register_filter("underscore", filter::underscore);
    std::fs::write("target/autogen/language.rs", template.render("language.j2", &ctx)?)?;

    Ok(())
}