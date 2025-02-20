#![deny(clippy::unwrap_used,clippy::expect_used,clippy::let_underscore_future)]

mod gen;
use gen::*;

#[macro_use] extern crate serde;
#[macro_use] extern crate anyhow;

fn main() -> anyhow::Result<()> {
    println!("cargo::rerun-if-changed=gen");
    println!("cargo::rerun-if-changed=res");

    std::fs::create_dir_all("out")?;

    continent::codegen()?;
    country::codegen()?;
    currency::codegen()?;
    language::codegen()?;
    subdivision::codegen()?;

    Ok(())
}