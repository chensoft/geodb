#![deny(clippy::unwrap_used,clippy::expect_used,clippy::let_underscore_future)]

mod pre;
use pre::*;

#[macro_use] extern crate serde;
#[macro_use] extern crate anyhow;

fn main() -> anyhow::Result<()> {
    println!("cargo::rerun-if-changed=pre");
    println!("cargo::rerun-if-changed=res");

    std::fs::create_dir_all("target/autogen")?;

    continent::codegen()?;
    country::codegen()?;
    currency::codegen()?;
    language::codegen()?;
    rir::codegen()?;
    subdivision::codegen()?;

    Ok(())
}