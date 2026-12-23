//! The policy templates have to be complete: Windows refuses the whole file when one text is missing.

use std::collections::BTreeSet;

const ADMX: &str = include_str!("../../../packaging/admx/AtlasScreenShot.admx");
const ADML: [(&str, &str); 3] = [
    ("pt-BR", include_str!("../../../packaging/admx/pt-BR/AtlasScreenShot.adml")),
    ("es-ES", include_str!("../../../packaging/admx/es-ES/AtlasScreenShot.adml")),
    ("en-US", include_str!("../../../packaging/admx/en-US/AtlasScreenShot.adml")),
];

/// What comes after each `start` up to the first `end`.
fn between<'a>(s: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    s.split(start).skip(1).filter_map(|r| r.split(end).next()).collect()
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    between(tag, &format!(" {name}=\""), "\"").first().copied()
}

fn revision(s: &str) -> &str {
    let root = between(s, "<policyDefinition", "xmlns=\"http://schemas.microsoft.com/GroupPolicy");
    attribute(root[0], "revision").or_else(|| between(root[0], "revision=\"", "\"").first().copied()).unwrap()
}

#[test]
fn every_text_and_field_exists_in_the_three_languages() {
    // Without comments, which may mention anything.
    let mut admx = String::new();
    for (i, part) in ADMX.split("<!--").enumerate() {
        admx += if i == 0 { part } else { part.split_once("-->").unwrap().1 };
    }
    let policies = between(&admx, "<policy ", "</policy>");
    assert_eq!(policies.len(), 49);
    let strings: BTreeSet<&str> = between(&admx, "$(string.", ")").into_iter().collect();
    // The import of ADMX in Intune only accepts this shape.
    let (major, minor) = revision(&admx).split_once('.').unwrap();
    assert!(major.parse::<u16>().is_ok() && minor.parse::<u16>().is_ok());

    for (language, adml) in ADML {
        assert_eq!(revision(adml), revision(&admx), "{language}");
        let texts: Vec<&str> = between(adml, "<string id=\"", "\"");
        let known: BTreeSet<&str> = texts.iter().copied().collect();
        assert_eq!(known.len(), texts.len(), "{language}: the same text twice");
        let missing: Vec<_> = strings.difference(&known).collect();
        assert!(missing.is_empty(), "{language}: {missing:?}");
        let unused: Vec<_> = known.difference(&strings).collect();
        assert!(unused.is_empty(), "{language}, never used: {unused:?}");

        for p in &policies {
            let name = p.split('"').nth(1).unwrap();
            let key = attribute(p, "key").unwrap();
            assert!(key.to_lowercase().starts_with("software\\policies\\atlasscreenshot"), "{name}: {key}");
            let Some(elements) = between(p, "<elements>", "</elements>").first().copied() else { continue };
            let id = between(p, "$(presentation.", ")")[0];
            let page = between(adml, &format!("<presentation id=\"{id}\""), "</presentation>");
            let page = page.first().unwrap_or_else(|| panic!("{language}: no presentation {id}"));
            for kind in ["<text ", "<decimal ", "<boolean ", "<enum "] {
                for e in between(elements, kind, ">") {
                    // The options of a list have values, without an identity.
                    let Some(id) = e.split("id=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
                    assert!(page.contains(&format!("refId=\"{id}\"")), "{language}: {name} has no field for {id}");
                }
            }
        }
    }
}
