// Behavior changes only. Expected: R101 R103 R104 R105, no blockers.
fn risky() -> bool {
    std::panic::catch_unwind(|| 1 + 1).is_ok()
}

fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(target_feature = "avx2")]
fn fast() {}

extern "C" {
    fn abs(x: i32) -> i32;
}

fn main() {}
