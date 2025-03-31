#![doc = include_str!("../README.md")]
#![allow(non_camel_case_types,clippy::needless_doctest_main)]
#![deny(clippy::unwrap_used,clippy::expect_used,clippy::let_underscore_future)]

#[macro_use] extern crate serde;
#[macro_use] extern crate strum;

include!("../target/autogen/continent.rs");
include!("../target/autogen/country.rs");
include!("../target/autogen/currency.rs");
include!("../target/autogen/language.rs");
include!("../target/autogen/subdivision.rs");