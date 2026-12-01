use crate::domain::entry::FileEntry;

/// Case-insensitive substring filter; hidden entries (leading `.`) are skipped unless `show_hidden` is set.
pub fn filter<'a>(
    entries: &'a [FileEntry],
    pattern: &str,
    show_hidden: bool,
) -> Vec<&'a FileEntry> {
    let needle = pattern.to_lowercase();
    entries
        .iter()
        .filter(|entry| show_hidden || !entry.name.starts_with('.'))
        .filter(|entry| needle.is_empty() || entry.name.to_lowercase().contains(&needle))
        .collect()
}
