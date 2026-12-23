use std::collections::HashMap;
use std::sync::OnceLock;

use crate::levenshtein::levenshtein;

/// Generic, thread-safe global registry wrapper
pub struct Registry<T> {
    inner: OnceLock<HashMap<String, T>>,
}

impl<T> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Registry<T> {
    pub const fn new() -> Self {
        Self {
            inner: OnceLock::new(),
        }
    }
    pub fn get(&self, key: &str) -> Option<&T> {
        self.inner.get()?.get(key)
    }
    /// Fill the registry. Only the first call counts.
    pub fn init(&self, map: HashMap<String, T>) {
        if self.inner.set(map).is_err() {
            eprintln!("Warning: Registry layer was initialized twice.");
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = (&String, &T)> {
        self.inner.get().into_iter().flatten()
    }
    pub fn len(&self) -> usize {
        self.inner.get().map(|m| m.len()).unwrap_or(0)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn dump_keys(&self, registry_name: &str) {
        if let Some(map) = self.inner.get() {
            println!(
                "=== 📦 REGISTRY KEY DUMP: {} ({} items) ===",
                registry_name,
                map.len()
            );
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                println!("  - {}", key);
            }
            println!("==================================================\n");
        } else {
            println!(
                "⚠️ Registry '{}' is currently uninitialized.",
                registry_name
            );
        }
    }
    pub fn find_similar(&self, key: &str, limit: usize) -> Vec<String> {
        let Some(map) = self.inner.get() else {
            return vec![];
        };
        let mut distances: Vec<(&String, usize)> =
            map.keys().map(|k| (k, levenshtein(k, key))).collect();

        distances.sort_by_key(|&(_, dist)| dist);
        distances
            .into_iter()
            .take(limit)
            .map(|(k, _)| k.clone())
            .collect()
    }
}

impl<T: std::fmt::Debug> Registry<T> {
    pub fn dump_detailed(&self, registry_name: &str) {
        if let Some(map) = self.inner.get() {
            println!(
                "=== 🔍 REGISTRY DETAILED STRUCT DUMP: {} ===",
                registry_name
            );
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                if let Some(value) = map.get(key) {
                    println!("  ▶ [{}] => {:#?}", key, value);
                }
            }
            println!("==================================================\n");
        } else {
            println!(
                "⚠️ Registry '{}' is currently uninitialized.",
                registry_name
            );
        }
    }
}
