//! Strict Unicode 16 name/alias lookup from the parent's pinned unicode_names2 =1.3.0.
//! Python's database depends on its interpreter version; local Python 3.11 uses Unicode 14.
//! Algorithmic CJK/Hangul names are case-sensitive in Python, unlike ordinary names/aliases.
/// Look up a Unicode 16 character name or alias, returning `None` for invalid spellings.
/// Enforce Python-style case sensitivity for algorithmic Hangul and CJK names;
/// ordinary names and aliases use the pinned Unicode database's lookup rules.
pub fn character(name: &str) -> Option<char> {
    let value = unicode_names2::character(name)?;
    let canonical = unicode_names2::name(value).map(|name| name.to_string()).unwrap_or_default();
    if canonical.starts_with("HANGUL SYLLABLE ") {
        return (name == canonical).then_some(value);
    }
    if canonical.starts_with("CJK UNIFIED IDEOGRAPH-") && name != name.to_ascii_uppercase() {
        return None;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cucumber::when;

    #[when("the adapter determines the Rust Unicode escape code point")]
    fn codepoint(world: &mut crate::World) {
        let input = world.get::<String>();
        world.put(character(input).map(|c| format!("U+{:04X}", c as u32)).unwrap_or_default());
    }
}
