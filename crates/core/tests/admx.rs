//! The policy templates have to be complete: Windows refuses the whole file when one text is missing. They come from
//! `tools/policies`, and what is checked here is what Windows, Intune and whoever already uses them depend on.

use std::collections::{BTreeMap, BTreeSet};

const ADMX: &str = include_str!("../../../packaging/admx/AtlasScreenShot.admx");
const ADML: [(&str, &str); 3] = [
    ("pt-BR", include_str!("../../../packaging/admx/pt-BR/AtlasScreenShot.adml")),
    ("es-ES", include_str!("../../../packaging/admx/es-ES/AtlasScreenShot.adml")),
    ("en-US", include_str!("../../../packaging/admx/en-US/AtlasScreenShot.adml")),
];
/// `contract()` of the templates of 2.0.1.
const BEFORE: &str = include_str!("policies-2.0.1.txt");

/// What comes after each `start` up to the first `end`.
fn between<'a>(s: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    s.split(start).skip(1).filter_map(|r| r.split(end).next()).collect()
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let start = format!("{name}=\"");
    // `name` is also how `displayName` ends.
    let whole = |i: usize| tag[..i].chars().last().is_none_or(char::is_whitespace);
    let (at, _) = tag.match_indices(&start).find(|(i, _)| whole(*i))?;
    tag[at + start.len()..].split('"').next()
}

fn revision(s: &str) -> &str {
    attribute(between(s, "<policyDefinition", "\">")[0], "revision").unwrap()
}

struct Element<'a> {
    kind: &'a str,
    tag: &'a str,
    /// What each choice writes.
    items: Vec<&'a str>,
}

struct Policy<'a> {
    name: &'a str,
    tag: &'a str,
    body: &'a str,
    elements: Vec<Element<'a>>,
}

fn elements(body: &str) -> Vec<Element<'_>> {
    let mut all = vec![];
    for (kind, end) in [("text", ">"), ("decimal", ">"), ("boolean", "</boolean>"), ("enum", "</enum>")] {
        for e in between(body, &format!("<{kind} "), end) {
            let tag = e.split('>').next().unwrap();
            // The choices of a list have values, without an identity.
            if attribute(tag, "id").is_some() {
                let items =
                    ["value", "trueValue", "falseValue"].map(|v| between(e, &format!("<{v}>"), &format!("</{v}>")));
                all.push(Element { kind, tag, items: items.concat() });
            }
        }
    }
    all
}

fn policies(admx: &'static str) -> Vec<Policy<'static>> {
    let of = |p: &'static str| {
        let (tag, body) = p.split_once('>').unwrap();
        Policy { name: attribute(tag, "name").unwrap(), tag, body, elements: elements(body) }
    };
    between(admx, "<policy ", "</policy>").into_iter().map(of).collect()
}

/// What the profiles that already exist depend on: where each policy is, its fields, and what each choice writes.
fn contract(admx: &'static str) -> BTreeSet<String> {
    let inside = |c: &str| {
        let parent = between(c.split("<category ").next().unwrap(), "<parentCategory ref=\"", "\"");
        format!("{} in {}", attribute(c, "name").unwrap(), parent.first().copied().unwrap_or("nothing"))
    };
    let mut all: BTreeSet<String> = between(admx, "<category ", "</category>").into_iter().map(inside).collect();
    for p in policies(admx) {
        let of = |n| attribute(p.tag, n).unwrap_or("-");
        let states: Vec<_> = ["enabledValue", "disabledValue"]
            .iter()
            .filter_map(|s| between(p.body, &format!("<{s}>"), &format!("</{s}>")).first().copied())
            .collect();
        let category = between(p.body, "<parentCategory ref=\"", "\"")[0];
        let (class, key, value) = (of("class"), of("key"), of("valueName"));
        let line = format!("{} in {category}: {class} {key} {value} {}", p.name, states.concat());
        all.insert(line.trim_end().to_owned());
        for e in &p.elements {
            let of = |n| attribute(e.tag, n).unwrap_or("-");
            let limits = [of("minValue"), of("maxValue"), of("maxLength")].join(" ");
            let items = e.items.join(" ");
            let line = format!("{} of {}: {} {} {limits} {items}", of("id"), p.name, e.kind, of("valueName"));
            all.insert(line.trim_end().to_owned());
        }
    }
    all
}

#[test]
fn every_text_and_field_exists_in_the_three_languages() {
    let policies = policies(ADMX);
    assert_eq!(policies.iter().filter(|p| !p.name.ends_with("_Recommended")).count(), 53);
    let strings: BTreeSet<&str> = between(ADMX, "$(string.", ")").into_iter().collect();
    // The import of ADMX in Intune only accepts this shape.
    let (major, minor) = revision(ADMX).split_once('.').unwrap();
    assert!(major.parse::<u16>().is_ok() && minor.parse::<u16>().is_ok());

    for (language, adml) in ADML {
        assert_eq!(revision(adml), revision(ADMX), "{language}");
        let texts: Vec<&str> = between(adml, "<string id=\"", "\"");
        let known: BTreeSet<&str> = texts.iter().copied().collect();
        assert_eq!(known.len(), texts.len(), "{language}: the same text twice");
        let missing: Vec<_> = strings.difference(&known).collect();
        assert!(missing.is_empty(), "{language}: {missing:?}");
        let unused: Vec<_> = known.difference(&strings).collect();
        assert!(unused.is_empty(), "{language}, never used: {unused:?}");

        for p in policies.iter().filter(|p| !p.elements.is_empty()) {
            let id = between(p.tag, "$(presentation.", ")")[0];
            let page = between(adml, &format!("<presentation id=\"{id}\""), "</presentation>");
            let page = page.first().unwrap_or_else(|| panic!("{language}: no presentation {id}"));
            for e in &p.elements {
                let id = attribute(e.tag, "id").unwrap();
                assert!(page.contains(&format!("refId=\"{id}\"")), "{language}: {} has no field for {id}", p.name);
            }
        }
    }
}

/// Intune refuses a template that mentions another one until that one is imported too.
#[test]
fn nothing_else_has_to_be_imported_first() {
    assert!(!ADMX.contains("<using"), "it depends on another template");
    let known: BTreeSet<&str> =
        between(ADMX, "<definition ", ">").iter().map(|d| attribute(d, "name").unwrap()).collect();
    for p in policies(ADMX) {
        let on = between(p.body, "<supportedOn ref=\"", "\"")[0];
        assert!(known.contains(on), "{}: {on}", p.name);
        for e in p.elements.iter().filter(|e| e.kind == "enum") {
            assert_eq!(attribute(e.tag, "required"), Some("true"), "{}: a list without a choice", p.name);
        }
    }
}

#[test]
fn the_program_knows_these_policies_and_no_other() {
    let names: BTreeSet<&str> = between(ADMX, "valueName=\"", "\"").into_iter().collect();
    assert_eq!(names, BTreeSet::from(atlas_core::policy::NAMES));
}

/// The company either requires a value or only suggests it, with the same choices.
#[test]
fn a_suggestion_is_the_same_policy_in_another_key() {
    let all = policies(ADMX);
    let required: BTreeMap<&str, &Policy> = all.iter().map(|p| (p.name, p)).collect();
    let mut suggested = 0;
    for p in all.iter() {
        let key = attribute(p.tag, "key").unwrap();
        let Some(name) = p.name.strip_suffix("_Recommended") else {
            assert_eq!(key, atlas_core::policy::POLICY_KEY, "{}", p.name);
            continue;
        };
        assert_eq!(key, atlas_core::policy::SUGGESTIONS_KEY, "{name}");
        suggested += 1;
        let twin = required[name];
        assert_eq!(attribute(p.tag, "valueName"), attribute(twin.tag, "valueName"), "{name}");
        let fields = |p: &Policy| {
            let one = |e: &Element| (e.kind.to_owned(), e.tag.to_owned(), e.items.join(" "));
            p.elements.iter().map(one).collect::<Vec<_>>()
        };
        assert_eq!(fields(p), fields(twin), "{name}");
        // Whoever only suggests a value sees that people can change it, and in which folder it is.
        let category = between(p.body, "<parentCategory ref=\"", "\"")[0];
        assert!(category.ends_with("_Recommended"), "{name}: {category}");
    }
    assert!(suggested > 30, "{suggested}");
}

/// The profiles of Intune and the group policies of the companies are made with these names.
#[test]
fn nothing_that_was_there_before_changed() {
    let now = contract(ADMX);
    let gone: Vec<_> = BEFORE.lines().filter(|l| !now.contains(*l)).collect();
    assert!(gone.is_empty(), "{gone:#?}");
    assert!(BEFORE.lines().count() > 100);
}
