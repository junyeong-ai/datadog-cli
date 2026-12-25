//! Finding entries of the bundled catalogs by words or by an approximate name.

use strsim::normalized_damerau_levenshtein;

const MIN_SIMILARITY: f64 = 0.6;
const MAX_SUGGESTIONS: usize = 3;

/// Keeps the entries that contain every word of `search` in any order and case,
/// those that contain them all in the name first. `text` returns an entry's name
/// and its remaining searchable text.
pub(crate) fn search<T>(
    entries: impl Iterator<Item = T>,
    search: &str,
    text: impl Fn(&T) -> (String, String),
) -> Vec<T> {
    let search = search.to_lowercase();
    let words = search.split_whitespace().collect::<Vec<_>>();
    let (mut named, mut described) = (Vec::new(), Vec::new());
    for entry in entries {
        let (name, details) = text(&entry);
        let (name, details) = (name.to_lowercase(), details.to_lowercase());
        if words.iter().all(|word| name.contains(word)) {
            named.push(entry);
        } else if words
            .iter()
            .all(|word| name.contains(word) || details.contains(word))
        {
            described.push(entry);
        }
    }
    named.append(&mut described);
    named
}

/// The names most similar to a mistyped one, as an error message fragment that
/// is empty when none is similar.
pub(crate) fn closest<'a>(input: &str, names: impl Iterator<Item = &'a str>) -> String {
    let input = input.to_lowercase();
    let mut similar = names
        .map(|name| {
            let similarity = normalized_damerau_levenshtein(&input, &name.to_lowercase());
            (similarity, name)
        })
        .filter(|(similarity, _)| *similarity >= MIN_SIMILARITY)
        .collect::<Vec<_>>();
    similar.sort_by(|(left, _), (right, _)| right.total_cmp(left));
    let names = similar
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, name)| name)
        .collect::<Vec<_>>();
    if names.is_empty() {
        String::new()
    } else {
        format!("; closest: {}", names.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searches_match_every_word_and_rank_names_before_descriptions() {
        let entries = [
            ("ListAudits", "Records that mention a monitor search"),
            ("SearchMonitors", "Finds alerts"),
            ("GetMonitor", "Finds one alert"),
        ];
        let find = |text: &str| {
            search(entries.iter(), text, |(name, details)| {
                (name.to_string(), details.to_string())
            })
            .into_iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
        };
        assert_eq!(find("MONITOR search"), ["SearchMonitors", "ListAudits"]);
        assert_eq!(find("alert one"), ["GetMonitor"]);
        assert!(find("monitor missing").is_empty());
        assert_eq!(find(" ").len(), entries.len());
    }

    #[test]
    fn suggestions_ignore_case_and_omit_dissimilar_names() {
        let names = ["v2.GetRUMConfig", "v2.ListContainers", "v1.ListMonitors"];
        let suggest = |input| closest(input, names.into_iter());
        assert_eq!(suggest("v2.GetRumConfig"), "; closest: v2.GetRUMConfig");
        assert!(suggest("ListMonitors").starts_with("; closest: v1.ListMonitors"));
        assert_eq!(suggest("unrelated"), "");
    }
}
