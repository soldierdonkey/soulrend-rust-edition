//! What is wrong with the asset files, for `--check assets` and the tests. It
//! reads the files again rather than the registries, so it needs no `init`.

#[cfg(test)]
mod tests;

use std::fmt;
use std::path::Path;

use crate::assets;

/// One thing wrong with one asset file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AssetProblem {
    /// Under `assets/`.
    pub path: String,
    pub key: String,
    pub message: String,
    /// The keys most like a missing one.
    pub closest: Vec<String>,
}

impl fmt::Display for AssetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}): {}", self.key, self.path, self.message)?;
        if !self.closest.is_empty() {
            write!(f, ". Closest: {}", self.closest.join(", "))?;
        }
        Ok(())
    }
}

/// Every problem in the embedded assets, in order of path.
pub fn check_assets() -> Vec<AssetProblem> {
    check(assets::embedded_files())
}

/// The same for any files, given by their paths under `assets/`.
fn check<'a>(files: impl IntoIterator<Item = (&'a Path, &'a [u8])>) -> Vec<AssetProblem> {
    let loaded = assets::load(files);
    let mut problems: Vec<AssetProblem> = loaded
        .errors
        .iter()
        .map(|error| AssetProblem {
            path: error.path.clone(),
            key: error.key.clone(),
            message: format!("doesn't parse: {}", error.message),
            closest: Vec::new(),
        })
        .collect();
    problems.sort();
    problems
}
