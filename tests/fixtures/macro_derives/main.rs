// Rattle accepts derive and attribute macros written with macro_rules!, and renamed built-in derives.
// Expected: no findings.
use std::default::Default as Fresh;

macro_rules! Count {
    derive() ($kind:ident $name:ident $($rest:tt)*) => {};
}

#[derive(Count)]
struct Plain { a: u8 }

#[derive(Debug, Fresh)]
struct Renamed { b: u8 }

#[cfg(feature = "extra")]
#[some_tool::marker]
fn optional() {}

fn main() {}
