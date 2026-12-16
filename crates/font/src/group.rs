//! `group` - clusters font family names into base-plus-variants
//! groups for list UIs.
//!
//! Platforms report variant families as separate names sharing a
//! prefix - "AdwaitaMono Nerd Font", "AdwaitaMono Nerd Font Mono",
//! "AdwaitaMono Nerd Font Propo" are three Pango/fontconfig
//! families, not faces of one. Neither API exposes the relation,
//! so grouping works by a curated variant-suffix list: a name
//! ending in `" <suffix>"` whose stripped base also exists in the
//! input attaches to that base's group; every other name is a
//! standalone group. Deterministic and word-boundary exact - no
//! fuzzy matching, no false "JetBrains" group for "JetBrains Mono".

/// A font family cluster: one base family plus the families that
/// read as its variants.
pub struct FontFamilyGroup {
    /// The base family name - also the group label.
    pub base: String,
    /// Variant family names resolving under `base`, in input order
    /// (e.g. "AdwaitaMono Nerd Font Mono" under
    /// "AdwaitaMono Nerd Font").
    pub variants: Vec<String>,
}

/// Trailing tokens recognized as variant markers, longest first -
/// "X SemiCondensed" must resolve to base "X", not to "X Semi".
/// Weight names are deliberately absent: "Lato Light" is a family
/// name of its own, not a variant relation platforms expose.
const VARIANT_SUFFIXES: &[&str] = &[
    "SemiCondensed",
    "Condensed",
    "SemiExpanded",
    "Expanded",
    "Narrow",
    "Mono",
    "Propo",
    "Display",
    "Text",
    "UI",
];

/// Clusters `names` into base-plus-variants groups.
///
/// A name ending in `" <variant-suffix>"` joins the group of its
/// stripped base when that base is also present - "Noto Sans Mono"
/// groups under "Noto Sans", while "JetBrains Mono" (no
/// "JetBrains" family installed) stays standalone. A base that is
/// itself a variant does not nest: the variant's name becomes its
/// own group instead. Groups and variants keep input order - the
/// caller owns sorting.
pub fn group_families(names: &[String]) -> Vec<FontFamilyGroup> {
    // First pass: every name's stripped base candidate (the first
    // suffix that yields an existing base).
    let bases: Vec<Option<String>> = names.iter().map(|name| base_of(name, names)).collect();
    // Second pass: variants attach only to roots - a name that is
    // itself a variant cannot carry a group.
    let mut groups: Vec<FontFamilyGroup> = names
        .iter()
        .zip(&bases)
        .filter(|(_, base)| base.is_none())
        .map(|(name, _)| FontFamilyGroup {
            base: name.clone(),
            variants: Vec::new(),
        })
        .collect();
    for (name, base) in names.iter().zip(&bases) {
        let Some(base) = base else { continue };
        if let Some(group) = groups.iter_mut().find(|group| group.base == *base) {
            group.variants.push(name.clone());
        }
    }
    groups
}

/// The stripped base of `name` when it ends in a recognized
/// variant suffix AND that base is also in `names` - the first
/// matching suffix in `VARIANT_SUFFIXES` order wins (longest
/// suffixes come first, so "… SemiCondensed" does not stop at
/// "… Semi").
fn base_of(name: &str, names: &[String]) -> Option<String> {
    VARIANT_SUFFIXES
        .iter()
        .filter_map(|suffix| name.strip_suffix(*suffix))
        .filter_map(|stripped| stripped.strip_suffix(' '))
        .find(|base| *base != name && names.iter().any(|candidate| candidate == *base))
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn nerd_font_variants_group_under_their_base() {
        let groups = group_families(&names(&[
            "AdwaitaMono Nerd Font",
            "AdwaitaMono Nerd Font Mono",
            "AdwaitaMono Nerd Font Propo",
            "DejaVu Sans",
        ]));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].base, "AdwaitaMono Nerd Font");
        assert_eq!(groups[0].variants, names(&["AdwaitaMono Nerd Font Mono", "AdwaitaMono Nerd Font Propo"]));
        assert_eq!(groups[1].base, "DejaVu Sans");
        assert!(groups[1].variants.is_empty());
    }

    #[test]
    fn variant_without_installed_base_stays_standalone() {
        let groups = group_families(&names(&["JetBrains Mono", "Noto Sans", "Noto Sans Mono"]));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].base, "JetBrains Mono");
        assert!(groups[0].variants.is_empty());
        assert_eq!(groups[1].base, "Noto Sans");
        assert_eq!(groups[1].variants, names(&["Noto Sans Mono"]));
    }

    #[test]
    fn siblings_without_base_do_not_form_a_group() {
        let groups = group_families(&names(&["Foo Mono", "Foo Propo"]));
        assert_eq!(groups.len(), 2);
        assert!(groups.iter().all(|group| group.variants.is_empty()));
    }

    #[test]
    fn longest_suffix_wins() {
        let groups = group_families(&names(&["X", "X SemiCondensed"]));
        assert_eq!(groups[0].variants, names(&["X SemiCondensed"]));
    }

    #[test]
    fn variants_keep_input_order() {
        let groups = group_families(&names(&["B", "B Propo", "A", "B Mono"]));
        assert_eq!(groups[0].variants, names(&["B Propo", "B Mono"]));
        assert_eq!(groups[1].base, "A");
    }

    #[test]
    fn empty_input_yields_no_groups() {
        assert!(group_families(&names(&[])).is_empty());
    }
}
