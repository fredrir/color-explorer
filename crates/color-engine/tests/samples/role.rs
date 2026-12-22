use color_engine::{Role, parse, samples};

use super::{ROLES, for_each_sample, sample};

#[test]
fn infers_the_role_from_lightness_and_chroma() {
    let expectations = [
        ("#ffffff", Role::Background),
        ("#e5e5e5", Role::Background),
        ("#fdf6e3", Role::Background),
        ("#111827", Role::Background),
        ("#000000", Role::Background),
        ("#808080", Role::Text),
        ("#374151", Role::Text),
        ("#6b7280", Role::Text),
        ("#2563eb", Role::Accent),
        ("#facc15", Role::Accent),
        ("#f472b6", Role::Accent),
        ("#16a34a", Role::Accent),
        ("#7c3aed", Role::Accent),
    ];
    for (hex, role) in expectations {
        assert_eq!(samples(parse(hex).unwrap(), None).role, role, "{hex}");
    }
}

#[test]
fn honours_the_requested_role() {
    for role in ROLES {
        assert_eq!(sample(0.6, 0.1, 40.0, Some(role)).role, role);
    }
}

#[test]
fn every_category_has_three_distinct_variants() {
    for_each_sample(|_, samples| {
        let names = [
            samples.writing.iter().map(|theme| theme.name).collect(),
            samples.ui.iter().map(|theme| theme.name).collect(),
            samples.code.iter().map(|theme| theme.name).collect(),
        ];
        for mut names in names as [Vec<&str>; 3] {
            assert!(names.iter().all(|name| !name.contains(' ')));
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), 3);
        }
        assert_ne!(samples.code[0], samples.code[1]);
        assert_ne!(samples.code[1], samples.code[2]);
    });
}
