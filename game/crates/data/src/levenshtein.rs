#[cfg(test)]
mod tests;

/// How many letters to add, remove or change to turn one string into the other.
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let mut cache: Vec<usize> = (0..=b_chars.len()).collect();

    for i in 1..=a_chars.len() {
        // The cell up and to the left of the one being filled in.
        let mut diagonal = i - 1;
        cache[0] = i;
        for j in 1..=b_chars.len() {
            let above = cache[j];
            let cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
            cache[j] = (above + 1).min(cache[j - 1] + 1).min(diagonal + cost);
            diagonal = above;
        }
    }
    cache[b_chars.len()]
}

/// The keys most like `key`, closest first, for "Did you mean". Equally close
/// ones are in alphabetical order.
pub fn closest<'a>(
    keys: impl IntoIterator<Item = &'a str>,
    key: &str,
    limit: usize,
) -> Vec<String> {
    let mut distances: Vec<(usize, &str)> = keys
        .into_iter()
        .map(|other| (levenshtein(other, key), other))
        .collect();
    distances.sort_unstable();
    distances
        .into_iter()
        .take(limit)
        .map(|(_, other)| other.to_string())
        .collect()
}
