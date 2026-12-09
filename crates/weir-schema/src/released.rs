//! Each version of a store's schema that a release carries, held to the
//! folder that the first release to carry it had
//! (a-released-schema-version-never-changes,
//! weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).

/// A release's tag, `v<major>.<minor>.<patch>`, with its three numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tag {
    /// The tag's name, as git gives it.
    pub name: String,
    /// Its major, minor and patch numbers, in that order.
    pub numbers: [u64; 3],
}

impl Tag {
    /// `name` read as a release's tag: `v` and three whole numbers joined
    /// by dots, each written with no leading zero. Any other tag is no
    /// release: a pre-release, a number with a leading zero, two numbers or
    /// four, or a tag with no `v`.
    pub(crate) fn parse(name: &str) -> Option<Tag> {
        let mut parts = name.strip_prefix('v')?.split('.');
        let mut numbers = [0; 3];
        for number in &mut numbers {
            *number = whole(parts.next()?)?;
        }
        parts.next().is_none().then(|| Tag {
            name: name.to_string(),
            numbers,
        })
    }
}

/// A whole number written with no leading zero, `0` itself among them.
fn whole(digits: &str) -> Option<u64> {
    let leading_zero = digits.len() > 1 && digits.starts_with('0');
    if digits.is_empty() || leading_zero || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The releases among the tags `names`, in the order of their numbers:
/// major, then minor, then patch, each as a number.
pub(crate) fn releases<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<Tag> {
    let mut releases: Vec<Tag> = names.into_iter().filter_map(Tag::parse).collect();
    releases.sort_by_key(|tag| tag.numbers);
    releases
}
