//! Names the build for replays: a hash of everything that decides how a run
//! goes (docs/spec/debug-tools.md#the-build).

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::Path;

/// `render` and this crate aren't here: they can't change how a run goes.
const SOURCES: [&str; 5] = [
    "../data/src",
    "../sim/src",
    "../../assets",
    "../../Cargo.lock",
    "../../rust-toolchain.toml",
];

fn main() -> io::Result<()> {
    // Another version of Rust may hash differently, but it is another build
    // anyway.
    let mut hasher = DefaultHasher::new();
    println!("cargo::rerun-if-changed=build.rs");
    for source in SOURCES {
        // Cargo looks through a folder for changes by itself.
        println!("cargo::rerun-if-changed={source}");
        hash(Path::new(source), &mut hasher)?;
    }
    for variable in ["CARGO_CFG_TARGET_OS", "CARGO_CFG_TARGET_ARCH"] {
        std::env::var(variable).ok().hash(&mut hasher);
    }
    println!("cargo::rustc-env=GAME_BUILD={:016x}", hasher.finish());
    Ok(())
}

/// A file's path and contents, or those of every file in a folder.
fn hash(path: &Path, hasher: &mut DefaultHasher) -> io::Result<()> {
    if !path.is_dir() {
        path.hash(hasher);
        fs::read(path)?.hash(hasher);
        return Ok(());
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        // Tests don't decide a run, and neither does a hidden file, such as
        // Finder's.
        let name = entry.file_name();
        if name != "tests.rs" && !name.to_string_lossy().starts_with('.') {
            paths.push(entry.path());
        }
    }
    // The system lists them in any order.
    paths.sort();
    paths.iter().try_for_each(|path| hash(path, hasher))
}
