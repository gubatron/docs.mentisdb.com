//! Hashes the stylesheet source so its URL changes whenever the CSS does.
use std::hash::{DefaultHasher, Hash, Hasher};

fn main() {
    println!("cargo:rerun-if-changed=style");
    let mut h = DefaultHasher::new();
    for f in ["style/main.scss"] {
        std::fs::read(f).unwrap_or_default().hash(&mut h);
    }
    println!("cargo:rustc-env=CSS_VERSION={:x}", h.finish());
}
