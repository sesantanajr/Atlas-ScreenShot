//! What a person does in the main window, with a simulated mouse.

mod common;

use std::sync::{Mutex, MutexGuard, PoisonError};

use atlas_app::flyout::Flyout;
use atlas_app::hub::{self, Hub, Page, Tab};
use atlas_app::markup::Tool;
use atlas_app::model::UpdateStatus;
use atlas_core::chosen;
use atlas_core::policy::{self, Policies};
use atlas_core::reg::Value;
use atlas_core::settings::*;
use atlas_core::state::{Marks, State};
use atlas_ui::headless::Stage;
use atlas_ui::node::Kind;
use atlas_ui::*;
use common::*;

/// The language belongs to the whole process, and each model that is made chooses it again.
fn alone() -> MutexGuard<'static, ()> {
    static ONLY: Mutex<()> = Mutex::new(());
    ONLY.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The selector of the language is always the same element: only its value changes.
fn language(s: &mut Stage<Hub>) -> Accessible {
    s.settle();
    let mut all = s.ui.accessible().iter().filter(|a| a.role == Role::Select && a.label.contains("Language"));
    let found = all.next().cloned().unwrap_or_else(|| panic!("no selector of the language in {:?}", s.labels()));
    assert!(all.next().is_none());
    found
}

/// The capture changes these two preferences, so both places have the same limits.
#[test]
fn a_size_used_in_a_capture_fits_in_the_preferences() {
    let _only = alone();
    let g = software();
    let limits = [Tool::Arrow, Tool::Pixelate].map(|t| t.sizes().unwrap());
    let shared = model(|m| (m.user.stroke_thickness, m.user.blur_strength) = (limits[0].1.into(), limits[1].1 as i32));
    let mut s = Stage::new(&g, Hub::new(shared), hub::MIN_SIZE, 1.0);
    s.view.page = Page::Preferences;
    s.view.tab = Tab::Markup;
    s.event(Event::Resized);
    s.settle();
    let shown: Vec<_> = s.ui.accessible().iter().filter_map(|a| a.range).collect();
    for (min, max, _) in limits {
        assert!(shown.contains(&(max, min, max)), "{max} from {min} to {max} in {shown:?}");
    }
}

/// The tip of the first window is a whole sentence, and used to leave as soon as a word.
#[test]
fn a_message_stays_while_it_is_read() {
    let _only = alone();
    let g = software();
    let mut s = Stage::new(&g, Hub::new(model(|_| ())), hub::MIN_SIZE, 1.0);
    let mut stays = |text: &str| {
        s.send(hub::Msg::Notice(text.into(), true));
        *s.timers.values().next().unwrap()
    };
    let word = stays("Copiado");
    let tip = stays("Tudo pronto. Use Print Screen para capturar quando quiser.");
    assert!((3000..4000).contains(&word) && (5500..8000).contains(&tip), "{word} ms and {tip} ms");
}

/// It will not be installed by itself again, so saying that it will be would be a lie.
#[test]
fn a_version_that_did_not_open_is_explained() {
    let _only = alone();
    let g = software();
    let page = |broken: &str, needs_admin: bool| {
        let shared = model(|m| {
            m.user.auto_update_mode = UpdateMode::Auto;
            m.update = UpdateStatus::Available("9.9.9".into());
            m.state.broken_version = broken.into();
            m.needs_admin = needs_admin;
        });
        let mut s = Stage::new(&g, Hub::new(shared), hub::MIN_SIZE, 1.0);
        s.view.page = Page::Updates;
        s.event(Event::Resized);
        s.settle();
        let mut shown = |text: &str| s.find(text).is_some();
        assert!(shown("Atualizar agora"), "whoever wants to may try again");
        (
            shown("Será instalada quando você não estiver usando o Atlas."),
            shown("A versão 9.9.9 não abriu neste computador. A anterior foi mantida."),
        )
    };
    assert_eq!(page("", false), (true, false));
    assert_eq!(page("9.9.8", false), (true, false), "that was another one");
    assert_eq!(page("9.9.9", false), (false, true));
    assert_eq!(page("", true), (false, false), "an administrator has to say yes each time");
}

/// Each version comes from the company, whatever the page was saying when the policy arrived.
#[test]
fn updates_that_the_company_turned_off_have_no_buttons() {
    let _only = alone();
    let g = software();
    let v = || "9.9.9".to_owned();
    let states = [
        UpdateStatus::Idle,
        UpdateStatus::UpToDate,
        UpdateStatus::Available(v()),
        UpdateStatus::CheckFailed("sem rede".into()),
        UpdateStatus::InstallFailed(v(), "sem rede".into()),
    ];
    for (name, off) in [("EnableAutoUpdate", Value::Int(0)), ("AutoUpdateMode", Value::Str("Off".into()))] {
        for state in &states {
            let shared = model(|m| {
                m.policies = Policies::new([(name, off.clone())].into_iter().collect(), Default::default());
                m.update = state.clone();
            });
            let mut s = Stage::new(&g, Hub::new(shared), hub::MIN_SIZE, 1.0);
            s.view.page = Page::Updates;
            s.event(Event::Resized);
            s.settle();
            for button in ["Verificar agora", "Atualizar agora", "Tentar de novo", "Versão 9.9.9 disponível"] {
                assert!(s.find(button).is_none(), "{name}, {state:?}: {button} in {:?}", s.labels());
            }
        }
    }
}

/// There is nothing left to install. It only has to open.
#[test]
fn the_menu_of_the_icon_opens_the_version_that_is_in_place() {
    let _only = alone();
    let g = software();
    for (state, shown) in
        [(UpdateStatus::Available("9.9.9".into()), false), (UpdateStatus::InPlace("9.9.9".into()), true)]
    {
        let shared = model(|m| {
            let off = [("EnableAutoUpdate", Value::Int(0))].into_iter().collect();
            m.policies = Policies::new(off, Default::default());
            m.update = state.clone();
        });
        let v = Flyout::new(shared);
        let z = v.window_size();
        let mut s = Stage::new(&g, v, z, 1.0);
        s.settle();
        assert_eq!(s.find("Atualizar para a versão 9.9.9").is_some(), shown, "{state:?}: {:?}", s.labels());
    }
}

/// The side of the window says the same as the page of the updates.
#[test]
fn an_update_that_waits_for_its_turn_is_not_being_installed() {
    let _only = alone();
    let g = software();
    let shared = model(|m| m.update = UpdateStatus::Waiting("9.9.9".into()));
    let mut s = Stage::new(&g, Hub::new(shared), hub::MIN_SIZE, 1.0);
    s.settle();
    assert!(s.find("A versão 9.9.9 é a próxima da fila").is_some(), "{:?}", s.labels());
}

/// It is installed. There is nothing to look for, to install or to try again, also for whoever has no say in it.
#[test]
fn a_version_that_waits_for_windows_to_start_again_has_no_buttons() {
    let _only = alone();
    let g = software();
    for mode in ["AutoInstall", "Off"] {
        let shared = model(|m| {
            let company = [("AutoUpdateMode", Value::Str(mode.into()))];
            m.policies = Policies::new(company.into_iter().collect(), Default::default());
            m.update = UpdateStatus::AfterRestart("9.9.9".into());
        });
        let mut s = Stage::new(&g, Hub::new(shared), hub::MIN_SIZE, 1.0);
        s.view.page = Page::Updates;
        s.event(Event::Resized);
        s.settle();
        let said = s.labels().iter().filter(|l| l.contains("A versão 9.9.9 já está instalada")).count();
        assert_eq!(said, 2, "{mode}: on the page and on the side of the window: {:?}", s.labels());
        let why = "Ela entra em uso quando o Windows for reiniciado. Até lá, esta continua funcionando.";
        assert!(s.find(why).is_some(), "{mode}: {:?}", s.labels());
        for button in ["Verificar agora", "Atualizar agora", "Tentar de novo"] {
            assert!(s.find(button).is_none(), "{mode}: {button} in {:?}", s.labels());
        }
    }
}

/// There is only one page, and a link to another one would do nothing.
#[test]
fn a_kiosk_has_no_link_to_the_other_pages() {
    let _only = alone();
    let g = software();
    for (mode, link) in [(0, true), (2, false)] {
        let shared = model(|m| {
            with_shots(&g, m);
            let company = [("PolicyEnforcementMode", Value::Int(mode)), ("CompanyName", Value::Str("Contoso".into()))];
            m.policies = Policies::new(company.into_iter().collect(), Default::default());
        });
        let mut s = Stage::new(&g, Hub::new(shared), size(1120.0, 1600.0), 1.0);
        s.settle();
        assert_eq!(s.find("Ver todas").is_some(), link, "{:?}", s.labels());
    }
}

/// Nobody should think that what they chose is gone, nor choose it all again.
#[test]
fn preferences_that_cannot_be_read_yet_are_explained() {
    let _only = alone();
    let g = software();
    let shared = model(|m| m.stand_in(true, false));
    let mut s = Stage::new(&g, Hub::new(shared.clone()), hub::MIN_SIZE, 1.0);
    let mut explained = |page: Page| {
        s.view.page = page;
        s.event(Event::Resized);
        keep(&format!("fora-de-alcance-{page:?}"), &s.settle());
        s.find("Suas preferências ainda não puderam ser lidas").is_some()
    };
    for page in [Page::Preferences, Page::Hotkeys, Page::Updates] {
        assert!(explained(page), "{page:?}");
    }
    assert!(!explained(Page::Capture), "nothing there depends on it");
    // What changes many of them at once would throw away what nobody has seen yet.
    let mut works = |page: Page, role: Role, name: &str| {
        (s.view.page, s.view.tab) = (page, Tab::System);
        s.event(Event::Resized);
        s.settle();
        let mut all = s.ui.accessible().iter().filter(|a| a.role == role && a.label == name);
        !all.next().unwrap_or_else(|| panic!("no control {name}")).disabled
    };
    let whole = [
        (Page::Preferences, Role::Button, "Restaurar"),
        (Page::Hotkeys, Role::Button, "Restaurar atalhos padrão"),
        (Page::Hotkeys, Role::Select, "Perfil do teclado"),
    ];
    assert_eq!(whole.map(|(page, role, name)| works(page, role, name)), [false; 3]);
    shared.edit().away.settings = None;
    assert_eq!(whole.map(|(page, role, name)| works(page, role, name)), [true; 3]);
    s.view.page = Page::Preferences;
    s.event(Event::Resized);
    s.settle();
    assert!(s.find("Suas preferências ainda não puderam ser lidas").is_none());
}

/// Some controls write two preferences, and one of the two may already look like that here.
#[test]
fn a_choice_is_kept_whole() {
    let _only = alone();
    let g = software();
    // What the person presses before the settings can be read, and what is in them.
    let choose = |page: Page, names: &[&str], file: Settings| {
        let shared = model(|m| m.stand_in(true, false));
        let mut s = Stage::new(&g, Hub::new(shared.clone()), size(1120.0, 1600.0), 1.0);
        s.view.page = page;
        s.event(Event::Resized);
        for name in names {
            s.settle();
            s.press(name);
        }
        shared.edit().found_settings(&file);
        shared.get().user.clone()
    };
    let notebook = Settings { force_print_screen_key: true, ..Default::default() };
    let s = choose(Page::Hotkeys, &["Capturar com a tecla Print Screen"], notebook);
    assert_eq!((s.replace_print_screen, s.force_print_screen_key), (false, false), "the key belongs to Windows again");
    let off = Settings { enable_auto_update: false, auto_update_mode: UpdateMode::Off, ..Default::default() };
    let s = choose(Page::Updates, &["Quando houver uma versão nova", "Só avisar"], off);
    assert_eq!((s.enable_auto_update, s.auto_update_mode), (true, UpdateMode::Notify), "it tells about them again");

    // The thickness is for every tool, also for the ones that a capture had changed.
    let shared = model(|m| m.stand_in(false, true));
    shared.set("DefaultStrokeThickness", |s| s.stroke_thickness = 7.0);
    let marks = Marks { text_size: Some(40.0), bar_color: "#FF0000".into(), ..Default::default() };
    shared.edit().found_state(&State { marks: marks.clone(), ..Default::default() });
    assert_eq!(shared.get().state.marks, Marks { text_size: None, ..marks });
}

/// It is on the screen, and the program says that what changes there is kept.
#[test]
fn what_is_changed_back_was_also_decided() {
    let _only = alone();
    let shared = model(|m| m.stand_in(true, true));
    for on in [false, true] {
        shared.set("StartWithWindows", move |s| s.start_with_windows = on);
    }
    let file = Settings { start_with_windows: false, jpeg_quality: 71, ..Default::default() };
    shared.edit().found_settings(&file);
    assert!(shared.get().user.start_with_windows);
    assert_eq!(shared.get().user.jpeg_quality, 71, "nobody touched this one");

    // The settings came first, and with them the button that brings everything back.
    shared.reset();
    let marks = Marks { filled: true, ..Default::default() };
    shared.edit().found_state(&State { sequence: 41, last_tool: "Pixelate".into(), marks, ..Default::default() });
    let state = shared.get().state.clone();
    assert_eq!((state.sequence, state.last_tool.as_str()), (41, ""));
    assert_eq!(state.marks, Marks::default());
}

#[test]
fn the_language_is_changed_from_any_page() {
    let _only = alone();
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

fn suggestions(v: &[(&'static str, &str)]) -> Policies {
    let v = v.iter().map(|(n, v)| (*n, Value::Str((*v).into()))).collect();
    Policies::with_suggestions(Default::default(), Default::default(), v, Default::default())
}

/// The company can say where everybody begins and leave the choice to each one.
#[test]
fn a_suggested_language_can_be_changed() {
    let _only = alone();
    let g = software();
    let shared = model(|m| {
        m.policies = suggestions(&[("AppLanguage", "es-ES")]);
        m.note_choices(true);
    });
    let mut s = Stage::new(&g, Hub::new(shared.clone()), hub::MIN_SIZE, 1.0);
    assert_eq!(shared.get().now.language, Language::Es);
    // The second one is how the file already was, and it is a choice all the same.
    shared.edit().user.language = Language::Pt;
    for (choice, l) in [("English", Language::En), ("Português (Brasil)", Language::Pt)] {
        let at = language(&mut s);
        assert!(!at.disabled);
        s.click(at.rect.center());
        s.settle();
        s.press(choice);
        assert_eq!(shared.get().now.language, l, "{choice}");
    }
    // Whoever looks for it knows where it came from, and that it can be changed.
    s.view.page = Page::Organization;
    s.event(Event::Resized);
    keep("politica-sugerida", &s.settle());
    for word in ["AppLanguage", "es-ES", "Pode ser mudado"] {
        assert!(s.find(word).is_some(), "{word} in {:?}", s.labels());
    }
    // Back to how everything came, which is how the company wants it to come.
    shared.reset();
    assert_eq!(shared.get().now.language, Language::Es);
}

/// The list of ready-made shortcuts was blank when what is in use is none of them.
#[test]
fn shortcuts_that_are_not_a_ready_made_set_have_a_name() {
    let _only = alone();
    let g = software();
    let shared = model(|m| {
        let v = [("ForcePrintScreenKey", Value::Int(1))];
        m.policies = Policies::new(v.into_iter().collect(), Default::default());
    });
    let mut s = Stage::new(&g, Hub::new(shared.clone()), hub::MIN_SIZE, 1.0);
    s.view.page = Page::Hotkeys;
    let mut chosen = || {
        s.event(Event::Resized);
        s.settle();
        let mut lists = s.ui.accessible().iter().filter(|a| a.role == Role::Select);
        lists.find(|a| a.label == "Perfil do teclado").expect("the list is in the page").value.clone()
    };
    assert_eq!(chosen().as_deref(), Some("Personalizado"));
    shared.edit().policies = Policies::default();
    shared.resolve();
    assert_eq!(chosen().as_deref(), Some("Teclado completo"));
}

/// A name written wrong in a script has no effect, and nobody would find out why.
#[test]
fn a_name_that_is_not_a_policy_is_shown() {
    let _only = alone();
    let g = software();
    let shared = model(|m| {
        let v = [("AppLanguag", "es-ES"), ("JpegQuality", "70")].map(|(n, v)| (n, Value::Str(v.into())));
        m.policies = Policies::new(v.into_iter().collect(), Default::default());
    });
    let mut s = Stage::new(&g, Hub::new(shared.clone()), hub::MIN_SIZE, 1.0);
    s.view.page = Page::Organization;
    s.event(Event::Resized);
    keep("politica-desconhecida", &s.settle());
    for word in ["AppLanguag", "Nome desconhecido", "JpegQuality"] {
        assert!(s.find(word).is_some(), "{word} in {:?}", s.labels());
    }
    // It is not a policy, but saying that there are none would hide the reason.
    shared.edit().policies = Policies::new([("AppLanguag", Value::Int(1))].into_iter().collect(), Default::default());
    s.event(Event::Resized);
    s.settle();
    assert!(s.find("Nome desconhecido").is_some() && s.find("JpegQuality").is_none());
}

/// Until 2.0.1 nobody wrote down what was a choice.
#[test]
fn an_update_does_not_take_away_what_was_chosen_before() {
    let _only = alone();
    let shared = model(|m| {
        m.user.language = Language::En;
        m.policies = suggestions(&[("AppLanguage", "es-ES"), ("JpegQuality", "70")]);
        m.note_choices(false);
    });
    let seen = || (shared.get().now.language, shared.get().now.jpeg_quality);
    assert_eq!(seen(), (Language::En, 70));
    // From here on it is not a guess: choosing what is already in the file is a choice.
    let as_it_came = shared.get().user.jpeg_quality;
    shared.set("JpegQuality", move |s| s.jpeg_quality = as_it_came);
    assert_eq!(seen(), (Language::En, as_it_came));
}

/// 2.0.1 copied the initial values to the file of somebody new, and left everybody else as they were.
#[test]
fn an_update_changes_nothing_where_the_company_gives_initial_values() {
    let _only = alone();
    let company = |quality: i64| {
        let v = [("PolicyEnforcementMode", Value::Int(1)), ("JpegQuality", Value::Int(quality))];
        Policies::new(v.into_iter().collect(), Default::default())
    };
    let came = Settings::default().jpeg_quality;
    assert_ne!(came, 70);
    // Copied from the company, as it came with the program, and chosen.
    for (mine, later) in [(70, 80), (came, came), (55, 55)] {
        let shared = model(|m| {
            m.policies = company(70);
            m.user.jpeg_quality = mine;
            m.note_choices(false);
        });
        assert_eq!(shared.get().now.jpeg_quality, mine);
        shared.edit().policies = company(80);
        shared.resolve();
        assert_eq!(shared.get().now.jpeg_quality, later, "whoever had {mine}");
    }
}

/// Until 2.0.1 the first run wrote in the file what the company required, as if the person had chosen it.
#[test]
fn what_was_required_leaves_the_file_once_it_is_known_that_nobody_chose_it() {
    let _only = alone();
    let v = [("AppLanguage", Value::Str("es-ES".into())), ("PreventUserExit", Value::Int(1))];
    let company = || Policies::new(v.clone().into_iter().collect(), Default::default());
    let mine = |s: Settings| Settings { jpeg_quality: 60, ..s };
    let began = || mine(company().resolve(&Settings::default()));
    let before = || State { version: "2.0.1".into(), ..State::default() };
    let known = |names: &[&str]| {
        let mut s = before();
        s.chosen.begin();
        s.chosen.add(names.iter().copied());
        s
    };
    let same = || mine(Settings { language: Language::Es, ..Settings::default() });
    // What is in the record, what is in the file and what stays there.
    for (record, file, stays) in [
        (before(), began(), mine(Settings::default())),
        (known(&["JpegQuality", "Language"]), same(), same()),
        (known(&["JpegQuality", "Language", "PreventUserExit"]), began(), began()),
    ] {
        // Which of the two files is out of reach in the beginning, and which one comes first.
        for (no_settings, no_record, record_first) in
            [(false, false, false), (true, false, false), (false, true, false), (true, true, false), (true, true, true)]
        {
            let shared = model(|m| {
                m.policies = company();
                m.user = if no_settings { Settings::default() } else { file.clone() };
                m.state = if no_record { before() } else { record.clone() };
                m.stand_in(no_settings, no_record);
                if !no_settings {
                    m.note_choices(false);
                }
            });
            let in_force = shared.get().now.clone();
            if no_record {
                assert!(no_settings || shared.get().user == file, "nobody knows yet");
            }
            if record_first {
                shared.edit().found_state(&record);
            }
            shared.edit().found_settings(&file);
            shared.edit().found_state(&record);
            shared.resolve();
            let case = (&record.chosen, no_settings, no_record, record_first);
            assert_eq!(shared.get().user, stays, "{case:?}");
            assert_eq!(shared.get().now.language, in_force.language, "{case:?} with the policy");
            assert!(shared.get().now.prevent_user_exit, "{case:?} with the policy");
            assert!(shared.get().state.chosen.has("JpegQuality"), "{case:?}");
            assert_eq!(shared.get().state.chosen.has("Language"), record.chosen.has("Language"), "{case:?}");
            shared.edit().policies = Policies::default();
            shared.resolve();
            assert_eq!(shared.get().now, stays, "{case:?} without the policy");
        }
    }
}

/// 1.x kept apart what the company required. What is in its file was chosen, also what the company requires today.
#[test]
fn whoever_comes_from_1x_keeps_everything_that_was_chosen() {
    let _only = alone();
    let v = [("AppLanguage", Value::Str("es-ES".into())), ("PreventUserExit", Value::Int(1))];
    let file = Policies::new(v.clone().into_iter().collect(), Default::default()).resolve(&Settings::default());
    // Whoever had 2.0.0 or 2.0.1 already has a record, and the number that is there does not say who began it.
    for (apart, version) in [(true, ""), (true, "1"), (true, "2.0.2"), (false, ""), (false, "1"), (false, "2.0.1")] {
        let shared = model(|m| {
            m.policies = Policies::new(v.clone().into_iter().collect(), Default::default());
            m.user = file.clone();
            m.state = State { apart, version: version.into(), ..State::default() };
            assert!(m.note_choices(false), "there is something to write down");
        });
        shared.edit().policies = Policies::default();
        shared.resolve();
        assert_eq!(shared.get().now, if apart { file.clone() } else { Settings::default() }, "{apart} {version:?}");
        assert_eq!(shared.get().state.chosen.has("Language"), apart, "{apart} {version:?}");
    }
}

type Change = Box<dyn Fn(&mut Settings)>;

/// A control that is not locked: how the test calls it, the name that it has in the policies and what it changes.
type Control = (String, String, Change);

fn changes(n: &Node<hub::Msg>, locked: bool, all: &mut Vec<Control>) {
    let locked = locked || n.act.disabled;
    let list = matches!(n.kind, Kind::Select { .. });
    let mut msgs = vec![];
    if !locked {
        msgs.extend(n.act.click.clone());
        match &n.kind {
            Kind::Select { options, .. } => msgs.extend(options.iter().map(|(_, m)| m.clone())),
            Kind::Slider { value, min, max, change, .. } => msgs.push(change(if value == max { *min } else { *max })),
            Kind::Field(f) => msgs.extend(
                ["#123456", "https://a.example"].iter().flat_map(|v| f.commit.iter().map(|c| c(v.to_string()))),
            ),
            Kind::Hotkey { record, .. } => {
                msgs.extend(record(Chord { vk: b'J' as u16, mods: Mods { ctrl: true, alt: true, ..Mods::NONE } }))
            }
            _ => {}
        }
    }
    for msg in msgs {
        let mut label = None;
        let (name, change): (String, Change) = match msg {
            hub::Msg::Set(name, f) => {
                // These two are for several shortcuts.
                label = match Action::ALL.iter().any(|a| a.policy() == name) {
                    true if list => Some("KeyboardProfile"),
                    true => Some("RestoreHotkeys"),
                    false => None,
                };
                (name.into(), Box::new(move |s| f(s)))
            }
            hub::Msg::Hotkey(a, keys) => (a.policy().into(), Box::new(move |s| s.set_hotkey(a, &keys))),
            hub::Msg::Theme => ("AppThemeMode".into(), Box::new(|s| s.theme_mode = ThemeMode::Light)),
            hub::Msg::Do(atlas_app::model::Cmd::ChooseFolder) => {
                ("DefaultSaveFolder".into(), Box::new(|s| s.save_folder = "D:\\x".into()))
            }
            hub::Msg::Do(atlas_app::model::Cmd::ChooseLogo) => {
                ("CustomLogoPath".into(), Box::new(|s| s.custom_logo_path = "D:\\x.png".into()))
            }
            _ => continue,
        };
        all.push((label.map_or(name.clone(), String::from), name, change));
    }
    n.kids.iter().for_each(|k| changes(k, locked, all));
}

/// The controls that are not locked by this policy and do nothing because of it.
fn hollow(policy: &'static str) -> Vec<String> {
    let info = Info { size: size(1120.0, 1600.0), scale: 1.0, mica: false, maximized: false, active: true };
    let tabs = [Tab::Capture, Tab::Files, Tab::Markup, Tab::Look, Tab::System].map(|t| (Page::Preferences, t));
    let pages = [Page::Hotkeys, Page::Updates, Page::Organization].map(|p| (p, Tab::Capture));
    let (free, mut seen, mut all) = (Policies::default(), vec![], vec![]);
    for value in ["0", "1", "F9", "Fn+PrintScreen", "NotifyOnly", "Disabled"] {
        let v = value.parse().map(Value::Int).unwrap_or(Value::Str(value.into()));
        let shared = model(|m| {
            m.policies = Policies::new([(policy, v)].into_iter().collect(), Default::default());
            m.user.enable_watermark = true;
            m.user.image_format = ImageFormat::Jpeg;
        });
        let m = shared.get();
        if seen.contains(&m.now) {
            continue;
        }
        seen.push(m.now.clone());
        for (page, tab) in tabs.iter().chain(&pages) {
            let mut hub = Hub::new(shared.clone());
            (hub.page, hub.tab) = (*page, *tab);
            let mut controls = vec![];
            changes(&hub.view(&info), false, &mut controls);
            for (name, asks, change) in controls {
                let mut mine = m.user.clone();
                change(&mut mine);
                let lost = chosen::changed(&free.resolve(&mine), &m.policies.resolve(&mine));
                let mut about = chosen::changed(&m.user, &mine);
                match name.as_str() {
                    // Each of them says what Print Screen does.
                    "KeyboardProfile" => {
                        about = ["PrimaryPrintHotkey", "ReplacePrintScreen"].map(String::from).to_vec()
                    }
                    // It writes the switch of 1.x too, and what counts is the list.
                    "AutoUpdateMode" => about.retain(|n| n != "EnableAutoUpdate"),
                    _ => {}
                }
                let gone = about.iter().filter(|n| lost.contains(n)).count();
                // The button that restores the shortcuts still does something when one of them is not free.
                let nothing = gone > 0 && (name != "RestoreHotkeys" || gone == about.len());
                if nothing || m.policies.locks(&asks) {
                    all.push(format!("{name} with {policy} = {value}"));
                }
            }
        }
    }
    all.dedup();
    all
}

/// A control that is not locked and does nothing, or goes back by itself, looks like a defect of the program.
#[test]
fn what_a_policy_decides_has_a_padlock_everywhere() {
    let _only = alone();
    let policies: Vec<_> = policy::NAMES.iter().filter(|n| **n != "PolicyEnforcementMode").collect();
    let all: Vec<String> = std::thread::scope(|scope| {
        let some = policies.chunks(policies.len().div_ceil(8));
        let work: Vec<_> = some.map(|c| scope.spawn(|| c.iter().flat_map(|p| hollow(p)).collect::<Vec<_>>())).collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    assert!(all.is_empty(), "{} of them:\n{}", all.len(), all.join("\n"));
}

/// What was decided while the file with the record was out of reach goes on top of what it has.
#[test]
fn a_choice_is_written_down_when_it_can_be() {
    let _only = alone();
    let shared = model(|m| {
        m.policies = suggestions(&[("AppLanguage", "es-ES"), ("JpegQuality", "70"), ("DefaultCaptureMode", "Window")]);
        m.stand_in(true, true);
    });
    shared.set("JpegQuality", |s| s.jpeg_quality = 60);
    let mut file = State::default();
    file.chosen.begin();
    file.chosen.add(["Language"]);
    shared.edit().found_state(&file);
    shared.edit().found_settings(&Settings { language: Language::Pt, ..Default::default() });
    shared.resolve();
    let m = shared.get();
    assert_eq!((m.now.language, m.now.jpeg_quality), (Language::Pt, 60));
    assert_eq!(m.now.default_capture_mode, Mode::Window);
    assert!(m.state.chosen.has("JpegQuality") && !m.state.chosen.has("DefaultCaptureMode"));
}
