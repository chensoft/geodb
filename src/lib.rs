#![doc = include_str!("../README.md")]
#![deny(clippy::unwrap_used,clippy::expect_used,clippy::let_underscore_future)]
#![allow(non_camel_case_types,clippy::needless_doctest_main,clippy::upper_case_acronyms)]

#[macro_use] extern crate strum;

include!("../target/autogen/continent.rs");
include!("../target/autogen/country.rs");
include!("../target/autogen/currency.rs");
include!("../target/autogen/language.rs");
include!("../target/autogen/rir.rs");
include!("../target/autogen/subdivision.rs");