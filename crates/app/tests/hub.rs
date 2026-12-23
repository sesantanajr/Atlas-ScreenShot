//! What a person does in the main window, with a simulated mouse. The language belongs to the whole process, so everything
//! that changes it is in the same test.

mod common;

use atlas_app::hub::{self, Hub};
use atlas_core::policy::Policies;
use atlas_core::reg::Value;
use atlas_core::settings::*;
use atlas_ui::headless::Stage;
use atlas_ui::*;
use common::*;

/// The selector of the language is always the same element: only its value changes.
fn language(s: &mut Stage<Hub>) -> Accessible {
    s.settle();
    let mut all = s.ui.accessible().iter().filter(|a| a.role == Role::Select && a.label.contains("Language"));
    let found = all.next().cloned().unwrap_or_else(|| panic!("no selector of the language in {:?}", s.labels()));
    assert!(all.next().is_none());
    found
}

#[test]
fn the_language_is_changed_from_any_page() {
    let g = software();
    let shared = model(|m| m.user.language = Language::Auto);
    let mut s = Stage::new(&g, Hub::new(shared.clone()), hub::MIN_SIZE, 1.25);
    let own = atlas_app::strings::resolve(Language::Auto);
    let name = |l: Language| match l {
        Language::Pt => "Português",
        Language::Es => "Español",
        _ => "English",
    };
    // In automatic mode the button says what Windows gave, and the menu says that it is automatic.
    s.settle();
    assert!(s.ui.find(name(own)).is_some(), "{:?}", s.labels());

    let steps = [
        ("English", Language::En, "Capture", "Preferences"),
        ("Español", Language::Es, "Capturar", "Preferencias"),
        ("Português (Brasil)", Language::Pt, "Capturar", "Preferências"),
    ];
    for (choice, l, first, preferences) in steps {
        let at = language(&mut s);
        s.click(at.rect.center());
        keep(&format!("idioma-menu-{l:?}"), &s.settle());
        assert_eq!(s.find(choice).unwrap().rect.x, at.rect.x + 5.0, "the menu starts where the selector starts");
        s.press(choice);
        assert_eq!(shared.get().user.language, l);
        for word in [first, preferences, name(l)] {
            assert!(s.find(word).is_some(), "{word} in {:?}", s.labels());
        }
        s.press(preferences);
        assert_eq!(language(&mut s).rect.origin(), at.rect.origin(), "it starts in the same place in every page");
    }

    // Whoever decides by policy is the organization.
    let v = [("AppLanguage", Value::Str("es-ES".into()))];
    shared.edit().policies = Policies::new(v.into_iter().collect(), Default::default());
    shared.resolve();
    s.event(Event::Resized);
    let at = language(&mut s);
    assert!(at.disabled && s.find("Español").is_some());
    s.click(at.rect.center());
    assert!(s.find("English").is_none(), "the menu does not open");
}
