//! Rebuilds this crate when any file under `assets/` is added, changed or
//! removed. Cargo would otherwise only notice the files embedded last time.

fn main() {
    println!("cargo::rerun-if-changed=../../assets");
}
