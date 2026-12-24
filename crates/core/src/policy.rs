//! Group Policy / Intune settings (`Software\Policies\AtlasScreenShot`). The computer (HKLM) wins over the user (HKCU).
//!
//! What the company requires is worth more than what the person chose, and that is worth more than what the company only
//! suggests, which is in a key of its own, as in the browsers.

use std::collections::BTreeSet;

use crate::chosen::{Chosen, with_these};
use crate::files::parts;
use crate::hotkey::Binding;
use crate::protection::{Protection, ProtectionPolicy};
use crate::reg::{self, Root, Values};
use crate::settings::*;

pub const POLICY_KEY: &str = "Software\\Policies\\AtlasScreenShot";
/// The same names, as values that the person can change.
pub const SUGGESTIONS_KEY: &str = "Software\\Policies\\AtlasScreenShot\\Recommended";

/// Every policy, as in the templates. Another name in those keys was written wrong and has no effect.
pub const NAMES: [&str; 71] = [
    "AllowPrintScreenFallbacks",
    "AlwaysShowTrayIcon",
    "AppLanguage",
    "AppThemeMode",
    "AutoCopyToClipboard",
    "AutoSaveCaptures",
    "AutoUpdateMode",
    "BeautyFrameByDefault",
    "BlurStrength",
    "CircularHotkey",
    "CloseToTray",
    "ColorPickerHotkey",
    "CompanyName",
    "CustomAppSubtitle",
    "CustomLogoPath",
    "CustomSupportLabel",
    "CustomSupportUrl",
    "CustomUpdateUrl",
    "DefaultCaptureMode",
    "DefaultDelaySeconds",
    "DefaultFileNamePattern",
    "DefaultImageFormat",
    "DefaultSaveFolder",
    "DefaultStepStartNumber",
    "DefaultStrokeColor",
    "DefaultStrokeThickness",
    "DefaultStudioBackdrop",
    "DelayedCaptureHotkey",
    "DimOpacityPercent",
    "DisableOcr",
    "DisablePinToScreen",
    "DisableQrScanner",
    "DisableSaveToDisk",
    "EnableAutoUpdate",
    "EnableWatchdogGuardian",
    "EnforceWatermark",
    "ForcePrintScreenKey",
    "FreeformHotkey",
    "FullScreenHotkey",
    "HideAboutSection",
    "HideUpdateSettings",
    "IncludeCursor",
    "InterceptWinShiftS",
    "JpegQuality",
    "LockHotkeys",
    "MaxHistoryItems",
    "MonitorHotkey",
    "OpenAppHotkey",
    "PlayCaptureSound",
    "PolicyEnforcementMode",
    "PostCaptureWorkflow",
    "PreventUserExit",
    "PrimaryPrintHotkey",
    "PrimaryPrintHotkeyPreset",
    "ProtectionProfile",
    "ProtectProcessDacl",
    "QuickOcrHotkey",
    "RegionHotkey",
    "RepeatLastRegionHotkey",
    "ReplacePrintScreen",
    "ShowCrosshairGuides",
    "ShowMagnifierLoupe",
    "ShowNotifications",
    "StartMinimizedInTray",
    "StartWithWindows",
    "ThemeAccentColor",
    "ThemeAccentPreset",
    "TrayClickAction",
    "UpdateCheckIntervalHours",
    "WatermarkTemplate",
    "WindowHotkey",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Enforcement {
    /// Policies override the choices of the person and lock the controls.
    #[default]
    Enforced,
    /// Policies are values that the person can change; shortcuts and protection are still enforced.
    Seed,
    /// Every control is locked and only the start page is shown.
    Kiosk,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub value: String,
    pub machine: bool,
    pub enforced: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Policies {
    machine: Values,
    merged: Values,
    /// What gives way to the choices of the person, whatever key it came from. Nothing that is also required.
    suggested: Values,
    /// The part of it that is of the computer.
    suggested_machine: Values,
    unknown: Vec<String>,
    pub mode: Enforcement,
}

/// What is left of a list for what the stronger one does not decide.
fn under(stronger: &Values, mut weaker: Values) -> Values {
    // A ready-made list and a free text are one setting: what the stronger one says in either replaces both.
    for one in [["PrimaryPrintHotkey", "PrimaryPrintHotkeyPreset"], ["ThemeAccentColor", "ThemeAccentPreset"]] {
        if one.iter().any(|n| stronger.contains(n)) {
            one.iter().for_each(|n| weaker.remove(n));
        }
    }
    // It would take the key that stays with Windows.
    if stronger.bool("ReplacePrintScreen") == Some(false) {
        weaker.remove("ForcePrintScreenKey");
    }
    weaker.retain(|n| !stronger.contains(n));
    weaker
}

/// One list with the values of the computer on top of the ones of the user.
fn on_top(machine: &Values, user: Values) -> Values {
    let mut merged = under(machine, user);
    for (n, v) in machine.iter() {
        merged.insert(n, v.clone());
    }
    merged
}

/// The values that define something. Intune also writes the fields that were left empty.
fn understood(all: Values, unknown: &mut Vec<String>) -> Values {
    const OBSOLETE: &str = "UpdateChannel"; // since 1.2.6
    let mut known = Values::default();
    for (n, v) in all.iter() {
        if !NAMES.iter().any(|k| k.eq_ignore_ascii_case(n)) {
            if !n.eq_ignore_ascii_case(OBSOLETE) {
                unknown.push(n.to_owned());
            }
        } else if v.as_text().is_some() {
            known.insert(n, v.clone());
        }
    }
    known
}

fn only_of_the_company(name: &str) -> bool {
    ONLY_OF_THE_COMPANY.iter().any(|k| k.eq_ignore_ascii_case(name))
}

/// Protection and locks that anybody could undo would protect nothing, and the rest has no place to be changed.
fn never_suggested(name: &str) -> bool {
    const NAMES: [&str; 6] = [
        "PolicyEnforcementMode",
        "LockHotkeys",
        "ProtectionProfile",
        "PreventUserExit",
        "EnableWatchdogGuardian",
        "ProtectProcessDacl",
    ];
    only_of_the_company(name) || NAMES.iter().any(|k| k.eq_ignore_ascii_case(name))
}

/// Also in the mode of the initial values.
fn always_enforced(name: &str) -> bool {
    const EXTRA: [&str; 10] = [
        "PrimaryPrintHotkeyPreset",
        "ReplacePrintScreen",
        "AllowPrintScreenFallbacks",
        "ForcePrintScreenKey",
        "InterceptWinShiftS",
        "LockHotkeys",
        "ProtectionProfile",
        "PreventUserExit",
        "EnableWatchdogGuardian",
        "ProtectProcessDacl",
    ];
    is_hotkey(name) || only_of_the_company(name) || EXTRA.iter().any(|k| k.eq_ignore_ascii_case(name))
}

fn is_hotkey(name: &str) -> bool {
    Action::ALL.iter().any(|a| a.policy().eq_ignore_ascii_case(name))
}

impl Policies {
    pub fn read() -> Policies {
        Policies::read_from((Root::Machine, POLICY_KEY), (Root::User, POLICY_KEY))
    }

    /// The ones of the computer and the ones of the person, from other keys: the tests have theirs.
    pub fn read_from(machine: (Root, &str), user: (Root, &str)) -> Policies {
        let suggested = |(root, key): (Root, &str)| {
            let under = &SUGGESTIONS_KEY[POLICY_KEY.len()..];
            reg::values(root, &format!("{key}{under}"))
        };
        Policies::with_suggestions(
            reg::values(machine.0, machine.1),
            reg::values(user.0, user.1),
            suggested(machine),
            suggested(user),
        )
    }

    /// Only what the administrator of the computer requires. Used by the updater that runs as SYSTEM, which does not know
    /// what each person did with a default.
    pub fn read_machine() -> Policies {
        Policies::of_the_computer(reg::values(Root::Machine, POLICY_KEY))
    }

    fn of_the_computer(machine: Values) -> Policies {
        let all = Policies::new(machine, Values::default());
        Policies { suggested: Values::default(), suggested_machine: Values::default(), ..all }
    }

    pub fn new(machine: Values, user: Values) -> Policies {
        Policies::with_suggestions(machine, user, Values::default(), Values::default())
    }

    pub fn with_suggestions(
        machine: Values,
        user: Values,
        suggested_machine: Values,
        suggested_user: Values,
    ) -> Policies {
        let mut unknown = vec![];
        let [machine, user, suggested_machine, suggested_user] =
            [machine, user, suggested_machine, suggested_user].map(|all| understood(all, &mut unknown));
        let mut merged = on_top(&machine, user.clone());
        let mode = match merged.text("PolicyEnforcementMode").unwrap_or_default().to_lowercase().as_str() {
            "1" | "seeddefaults" => Enforcement::Seed,
            "2" | "enforcedlockedui" | "kiosk" => Enforcement::Kiosk,
            _ => Enforcement::Enforced,
        };
        merged.remove("PolicyEnforcementMode");
        // In the mode of the initial values, what is in the main key is one more default of its own level.
        let defaults = |main: &Values, mut suggested: Values| {
            suggested.retain(|n| !never_suggested(n));
            if mode != Enforcement::Seed {
                return suggested;
            }
            let mut main = main.clone();
            main.retain(|n| !never_suggested(n) && !always_enforced(n));
            on_top(&main, suggested)
        };
        let suggested_machine = defaults(&machine, suggested_machine);
        let suggested = on_top(&suggested_machine, defaults(&user, suggested_user));
        let mut all = Policies { machine, merged, suggested, suggested_machine, unknown, mode };
        all.suggested = under(&all.enforced(), std::mem::take(&mut all.suggested));
        all
    }

    /// Names that are not a policy, for whoever looks for the reason why one has no effect.
    pub fn unknown(&self) -> &[String] {
        &self.unknown
    }

    pub fn any(&self) -> bool {
        !self.merged.is_empty() || !self.suggested.is_empty()
    }

    /// Whether something depends on what the person chose.
    pub fn suggests(&self) -> bool {
        !self.suggested.is_empty()
    }

    pub fn kiosk(&self) -> bool {
        self.mode == Enforcement::Kiosk && !self.merged.is_empty()
    }

    fn enforced(&self) -> Values {
        let mut v = self.merged.clone();
        if self.mode == Enforcement::Seed {
            v.retain(always_enforced);
        }
        v
    }

    /// Every policy with an effect, in alphabetical order.
    pub fn entries(&self) -> Vec<Entry> {
        let entry = |n: &str, v: &reg::Value, machine: bool, enforced: bool| Entry {
            name: n.to_owned(),
            value: v.to_string(),
            machine,
            enforced,
        };
        let required = self.enforced();
        let mut all: Vec<Entry> = required.iter().map(|(n, v)| entry(n, v, self.machine.contains(n), true)).collect();
        all.extend(self.suggested.iter().map(|(n, v)| entry(n, v, self.suggested_machine.contains(n), false)));
        all.sort_by_key(|e| e.name.to_lowercase());
        all
    }

    /// Settings in force for whoever has no record of what the person chose.
    pub fn resolve(&self, user: &Settings) -> Settings {
        self.resolve_for(user, &Chosen::default())
    }

    /// Settings in force: what the company suggests, the choices of the person on top, and what it requires above all.
    pub fn resolve_for(&self, user: &Settings, chosen: &Chosen) -> Settings {
        let mut s = user.clone();
        if !self.suggested.is_empty() {
            apply(&mut s, &self.suggested);
            s = chosen.keep(user, || self.came(user), s);
            settle(&mut s, user);
        }
        let v = self.enforced();
        if !v.is_empty() {
            apply(&mut s, &v);
        }
        s.normalize();
        // 1.x had a switch and a list, and the list went on saying "automatic" while the switch was off.
        if !s.enable_auto_update {
            s.auto_update_mode = UpdateMode::Off;
        }
        // What the person wants stays in the file for the day when it is allowed.
        save_nothing_if_forbidden(&mut s);
        if s.disable_ocr && s.tray_click_action == TrayClick::Ocr {
            s.tray_click_action = TrayClick::Capture;
        }
        s
    }

    /// First settings of a person in the mode of the initial values. They stay when the policy goes away, and then the
    /// person can change them. What is required also in that mode goes with the policy.
    pub fn seed(&self, user: &Settings) -> Settings {
        let mut s = user.clone();
        if self.mode == Enforcement::Seed {
            let mut v = self.merged.clone();
            v.retain(|n| !always_enforced(n));
            apply(&mut s, &v);
            s.normalize();
        }
        s
    }

    /// How this file began here, for whoever has it from a version that did not write down what the person chose.
    pub fn came(&self, file: &Settings) -> Settings {
        self.came_from(&factory(), file)
    }

    fn came_from(&self, new: &Settings, file: &Settings) -> Settings {
        let orders = self.orders(new, file);
        with_these(&self.seed(new), file, |n| orders.contains(n))
    }

    /// The same file without what is there only because the company requires it, which is to leave with the policy. What is
    /// already known to be a choice stays.
    pub fn without_orders(&self, file: &Settings, chosen: &Chosen) -> Settings {
        self.without_orders_from(&factory(), file, chosen)
    }

    fn without_orders_from(&self, new: &Settings, file: &Settings, chosen: &Chosen) -> Settings {
        let orders = self.orders(new, file);
        with_these(file, new, |n| orders.contains(n) && !chosen.has(n))
    }

    /// Names of what is in the file only because the company requires it. Until 2.0.1 the first run wrote there everything
    /// that was required. Whoever has something else in as many of them began before the policies, and what is there was
    /// chosen.
    fn orders(&self, new: &Settings, file: &Settings) -> BTreeSet<String> {
        let v = self.enforced();
        let with_the_policies = |s: &Settings| {
            let mut all = s.clone();
            write(&mut all, &v);
            save_nothing_if_forbidden(&mut all);
            all.normalize();
            all.take_orders(s);
            parts(&all)
        };
        let (required, now) = (with_the_policies(new), with_the_policies(file));
        let (new, file) = (parts(new), parts(file));
        let here: BTreeSet<String> = required
            .into_iter()
            .filter(|(n, v)| new.get(n) != Some(v) && file.get(n) == Some(v))
            .map(|(n, _)| n)
            .collect();
        let others = now.iter().filter(|(n, v)| file.get(*n) != Some(*v)).count();
        if here.len() > others { here } else { BTreeSet::new() }
    }

    /// What this person has. Whoever has no file begins as somebody new, and so does, for now, whoever has one that is out
    /// of reach.
    pub fn user(&self, file: &Loaded) -> Settings {
        if file.first_run || file.unread.is_some() { self.seed(&file.settings) } else { file.settings.clone() }
    }

    /// The control of this setting must be shown as managed by the organization.
    pub fn locks(&self, name: &str) -> bool {
        if self.kiosk() {
            return true;
        }
        let v = self.enforced();
        if v.is_empty() {
            return false;
        }
        // Some of them decide more than the preference with their name.
        let on = |n: &str| v.bool(n) == Some(true);
        let off = |n: &str| v.bool(n) == Some(false);
        let one_of = |names: &[&str]| names.iter().any(|n| name.eq_ignore_ascii_case(n));
        let print_key =
            ["ReplacePrintScreen", "AllowPrintScreenFallbacks", "ForcePrintScreenKey", "InterceptWinShiftS"];
        let profile = v.int("ProtectionProfile").unwrap_or(0);
        v.contains(name)
            || on("LockHotkeys") && (is_hotkey(name) || one_of(&print_key))
            || v.contains("PrimaryPrintHotkeyPreset") && one_of(&["PrimaryPrintHotkey"])
            || v.contains("ThemeAccentPreset") && one_of(&["ThemeAccentColor"])
            || is_fn_print(&v) && one_of(&["AllowPrintScreenFallbacks", "InterceptWinShiftS"])
            || (on("ForcePrintScreenKey") || primary_forces_print(&v)) && one_of(&["ReplacePrintScreen"])
            || off("ReplacePrintScreen") && one_of(&["ForcePrintScreenKey"])
            || off("EnableAutoUpdate") && one_of(&["AutoUpdateMode"])
            || v.contains("AutoUpdateMode") && one_of(&["EnableAutoUpdate"])
            || on("DisableSaveToDisk") && one_of(&["AutoSaveCaptures"])
            || off("CloseToTray") && one_of(&["PreventUserExit"])
            || protection(&v).keeps_open()
                && one_of(&["PreventUserExit", "AlwaysShowTrayIcon", "StartWithWindows", "CloseToTray"])
            || (profile >= 2 || on("PreventUserExit") && profile != 1)
                && one_of(&["EnableWatchdogGuardian", "ProtectProcessDacl"])
    }
}

fn save_nothing_if_forbidden(s: &mut Settings) {
    if s.disable_save_to_disk {
        s.auto_save_captures = false;
        if s.post_capture_workflow == Workflow::SaveAndCopy {
            s.post_capture_workflow = Workflow::Copy;
        }
    }
}

/// What the policies say about the primary shortcut: a ready-made one, a free text, or both, and then the text wins.
fn primary(v: &Values) -> impl Iterator<Item = String> {
    let preset = v.text("PrimaryPrintHotkeyPreset").filter(|p| !p.eq_ignore_ascii_case("Custom"));
    preset.into_iter().chain(v.text("PrimaryPrintHotkey"))
}

/// The Print key of the laptops, which needs Fn.
fn is_fn_print(v: &Values) -> bool {
    primary(v).any(|p| p.to_lowercase().contains("fn"))
}

/// The primary shortcut uses Print Screen, with Fn or without it: replacing the key cannot be turned off.
fn primary_forces_print(v: &Values) -> bool {
    is_fn_print(v) || primary(v).any(|p| Binding::parse(&p).is_some_and(|b| b.is_print()))
}

fn protection(v: &Values) -> ProtectionPolicy {
    ProtectionPolicy {
        profile: v.int("ProtectionProfile"),
        prevent_exit: v.bool("PreventUserExit"),
        watchdog: v.bool("EnableWatchdogGuardian"),
        dacl: v.bool("ProtectProcessDacl"),
        auto_start: v.bool("StartWithWindows"),
    }
}

/// Some preferences move another one. When the company suggests one and the person chose the other, the person has the last
/// word about both.
fn settle(s: &mut Settings, user: &Settings) {
    if s.force_print_screen_key && !s.replace_print_screen {
        s.force_print_screen_key = user.force_print_screen_key;
        s.replace_print_screen = user.force_print_screen_key;
    }
    if !s.enable_auto_update && s.auto_update_mode != UpdateMode::Off {
        s.enable_auto_update = user.enable_auto_update;
    }
}

fn apply(s: &mut Settings, v: &Values) {
    make_way(s, v);
    write(s, v);
}

/// These would undo by another way what is decided here. A policy of their own still has the last word.
fn make_way(s: &mut Settings, v: &Values) {
    if v.bool("ReplacePrintScreen") == Some(false) {
        s.force_print_screen_key = false;
    }
    if v.contains("AutoUpdateMode") {
        s.enable_auto_update = true;
    }
    if v.bool("CloseToTray") == Some(false) {
        s.prevent_user_exit = false;
    }
}

/// Only what the policies say. It is what the first run did until 2.0.1.
fn write(s: &mut Settings, v: &Values) {
    let base = s.protection();

    // Print Screen and primary shortcut
    let replace = v.bool("ReplacePrintScreen");
    if let Some(b) = replace {
        s.replace_print_screen = b;
    }
    let shortcut = primary(v).filter_map(|p| Binding::parse(&p)).last();
    if let Some(b) = &shortcut {
        s.primary_print_hotkey = b.to_string();
    }
    let bools: [(&mut bool, &str); 28] = [
        (&mut s.force_print_screen_key, "ForcePrintScreenKey"),
        (&mut s.lock_hotkeys, "LockHotkeys"),
        (&mut s.auto_copy_to_clipboard, "AutoCopyToClipboard"),
        (&mut s.auto_save_captures, "AutoSaveCaptures"),
        (&mut s.disable_ocr, "DisableOcr"),
        (&mut s.disable_qr_scanner, "DisableQrScanner"),
        (&mut s.disable_pin_to_screen, "DisablePinToScreen"),
        (&mut s.disable_save_to_disk, "DisableSaveToDisk"),
        (&mut s.beauty_frame_by_default, "BeautyFrameByDefault"),
        (&mut s.enable_auto_update, "EnableAutoUpdate"),
        (&mut s.enable_watermark, "EnforceWatermark"),
        (&mut s.always_show_tray_icon, "AlwaysShowTrayIcon"),
        (&mut s.show_magnifier_loupe, "ShowMagnifierLoupe"),
        (&mut s.show_crosshair_guides, "ShowCrosshairGuides"),
        (&mut s.play_capture_sound, "PlayCaptureSound"),
        (&mut s.hide_update_settings, "HideUpdateSettings"),
        (&mut s.hide_about_section, "HideAboutSection"),
        (&mut s.include_cursor, "IncludeCursor"),
        (&mut s.show_notifications, "ShowNotifications"),
        (&mut s.close_to_tray, "CloseToTray"),
        (&mut s.start_minimized_in_tray, "StartMinimizedInTray"),
        (&mut s.intercept_win_shift_s, "InterceptWinShiftS"),
        (&mut s.replace_print_screen, "ReplacePrintScreen"),
        (&mut s.allow_print_screen_fallbacks, "AllowPrintScreenFallbacks"),
        (&mut s.start_with_windows, "StartWithWindows"),
        (&mut s.prevent_user_exit, "PreventUserExit"),
        (&mut s.enable_watchdog_guardian, "EnableWatchdogGuardian"),
        (&mut s.protect_process_dacl, "ProtectProcessDacl"),
    ];
    for (slot, name) in bools {
        if let Some(b) = v.bool(name) {
            *slot = b;
        }
    }
    if s.force_print_screen_key {
        s.replace_print_screen = true;
    }
    if is_fn_print(v) {
        s.replace_print_screen |= replace.is_none();
        s.allow_print_screen_fallbacks = v.bool("AllowPrintScreenFallbacks").unwrap_or(true);
        s.intercept_win_shift_s |= !v.contains("InterceptWinShiftS");
    }
    if replace.is_none() && shortcut.is_some_and(|b| b.is_print()) {
        s.replace_print_screen = true;
    }
    for a in &Action::ALL[1..] {
        if let Some(h) = v.text(a.policy()) {
            s.set_hotkey(*a, &Binding::normalize(&h));
        }
    }

    let clamp = |name: &str, lo: i64, hi: i64| v.int(name).map(|n| n.clamp(lo, hi) as i32);
    if let Some(t) = v.text("DefaultCaptureMode") {
        s.default_capture_mode = Mode::parse(&t).unwrap_or_default();
    }
    if let Some(t) = v.text("PostCaptureWorkflow") {
        s.post_capture_workflow = Workflow::parse(&t).unwrap_or_default();
    }
    if let Some(n) = clamp("DefaultDelaySeconds", 0, 30) {
        s.default_delay_seconds = n;
    }
    if let Some(t) = v.text("AppThemeMode") {
        s.theme_mode = ThemeMode::parse(&t).unwrap_or_default();
    }
    for name in ["ThemeAccentPreset", "ThemeAccentColor"] {
        if let Some(t) = v.text(name) {
            s.accent_color = accent(&t);
        }
    }
    if let Some(t) = v.text("AppLanguage") {
        s.language = Language::from_tag(&t);
    }
    if let Some(n) = clamp("DefaultStepStartNumber", 1, 999) {
        s.default_step_start_number = n;
    }
    if let Some(t) = v.text("DefaultImageFormat") {
        s.image_format = ImageFormat::parse(&t).unwrap_or_default();
    }
    if let Some(n) = clamp("JpegQuality", 50, 100) {
        s.jpeg_quality = n;
    }
    if let Some(t) = v.text("DefaultStudioBackdrop") {
        s.default_studio_backdrop = Backdrop::parse(&t).unwrap_or_default();
    }
    if let Some(t) = v.text("DefaultStrokeColor") {
        s.stroke_color = stroke_color(&t);
    }
    if let Some(n) = clamp("DefaultStrokeThickness", 1, 12) {
        s.stroke_thickness = n as f64;
    }
    if let Some(n) = clamp("BlurStrength", 4, 28) {
        s.blur_strength = n;
    }
    if let Some(n) = clamp("DimOpacityPercent", 20, 85) {
        s.dim_opacity = n as f64 / 100.0;
    }
    if let Some(t) = v.text("AutoUpdateMode") {
        s.auto_update_mode = UpdateMode::parse(&t).unwrap_or_default();
    }
    if v.bool("EnableAutoUpdate") == Some(false) {
        s.auto_update_mode = UpdateMode::Off;
    }
    if let Some(n) = clamp("UpdateCheckIntervalHours", 1, 720) {
        s.update_check_interval_hours = n;
    }
    if let Some(n) = clamp("MaxHistoryItems", 0, 100) {
        s.max_history_items = n;
    }
    if let Some(t) = v.text("TrayClickAction") {
        s.tray_click_action = TrayClick::parse(&t).unwrap_or_default();
    }
    if let Some(n) = clamp("ProtectionProfile", 0, 2) {
        s.protection_profile = n;
    }
    for (slot, name) in [
        (&mut s.save_folder, "DefaultSaveFolder"),
        (&mut s.file_name_pattern, "DefaultFileNamePattern"),
        (&mut s.custom_update_url, "CustomUpdateUrl"),
        (&mut s.watermark_template, "WatermarkTemplate"),
        (&mut s.company_name, "CompanyName"),
        (&mut s.custom_app_subtitle, "CustomAppSubtitle"),
        (&mut s.custom_logo_path, "CustomLogoPath"),
        (&mut s.custom_support_label, "CustomSupportLabel"),
        (&mut s.custom_support_url, "CustomSupportUrl"),
    ] {
        if let Some(t) = v.text(name) {
            *slot = t;
        }
    }

    let required = protection(v);
    s.set_protection(Protection::resolve(base, required));
    if required.keeps_open() {
        s.close_to_tray = true;
        s.always_show_tray_icon |= !v.contains("AlwaysShowTrayIcon");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reg::Value;

    fn vals(v: &[(&str, &str)]) -> Values {
        v.iter().map(|(n, x)| (*n, x.parse::<i64>().map(Value::Int).unwrap_or(Value::Str(x.to_string())))).collect()
    }

    fn policies(machine: &[(&str, &str)], user: &[(&str, &str)]) -> Policies {
        Policies::new(vals(machine), vals(user))
    }

    #[test]
    fn computer_wins_over_user_and_both_win_over_the_person() {
        let p = policies(&[("AppThemeMode", "Dark")], &[("AppThemeMode", "Light"), ("JpegQuality", "70")]);
        let s = p.resolve(&Settings { jpeg_quality: 100, ..Default::default() });
        assert_eq!((s.theme_mode, s.jpeg_quality), (ThemeMode::Dark, 70));
        assert!(p.locks("JpegQuality") && p.locks("AppThemeMode") && !p.locks("BlurStrength"));
        let e = p.entries();
        assert!(e.iter().any(|e| e.name == "AppThemeMode" && e.machine && e.value == "Dark"));
        assert!(e.iter().any(|e| e.name == "JpegQuality" && !e.machine));
    }

    #[test]
    fn no_policies_changes_nothing() {
        let p = policies(&[], &[]);
        let mut s = Settings { jpeg_quality: 77, ..Default::default() };
        s.normalize();
        assert_eq!(p.resolve(&s), s);
        assert!(!p.any() && !p.locks("JpegQuality") && !p.kiosk());
    }

    #[test]
    fn seed_mode_only_suggests_except_shortcuts_and_protection() {
        let p = policies(
            &[
                ("PolicyEnforcementMode", "1"),
                ("AppThemeMode", "Dark"),
                ("RegionHotkey", "F9"),
                ("PreventUserExit", "1"),
                ("StartWithWindows", "0"),
            ],
            &[],
        );
        let s = p.resolve(&Settings { theme_mode: ThemeMode::Light, ..Default::default() });
        assert_eq!(s.theme_mode, ThemeMode::Light);
        assert_eq!(s.region_hotkey, "F9");
        assert!(s.prevent_user_exit && s.start_with_windows);
        assert!(!p.locks("AppThemeMode") && p.locks("RegionHotkey") && p.locks("StartWithWindows"));
        assert_eq!(p.seed(&Settings::default()).theme_mode, ThemeMode::Dark);
    }

    fn suggested(machine: &[(&str, &str)], user: &[(&str, &str)]) -> Policies {
        Policies::with_suggestions(Values::default(), Values::default(), vals(machine), vals(user))
    }

    /// Nothing was changed since the first day.
    fn untouched() -> Chosen {
        let mut c = Chosen::default();
        c.begin();
        c
    }

    #[test]
    fn what_the_company_suggests_gives_way_to_the_person() {
        let p = suggested(
            &[("AppLanguage", "es-ES"), ("JpegQuality", "70")],
            &[("AppLanguage", "en-US"), ("DefaultCaptureMode", "Window")],
        );
        let seen = |user: &Settings, chosen: &Chosen| {
            let s = p.resolve_for(user, chosen);
            (s.language, s.jpeg_quality, s.default_capture_mode)
        };
        let user = Settings::default();
        assert_eq!(seen(&user, &untouched()), (Language::Es, 70, Mode::Window), "the computer wins over the user");
        // Back to the language of Windows, which is also how it came. It is a choice all the same.
        let mut chosen = untouched();
        chosen.add(["Language"]);
        assert_eq!(seen(&user, &chosen), (Language::Auto, 70, Mode::Window));
        let mine = Settings { jpeg_quality: 88, ..Default::default() };
        chosen.add(["JpegQuality"]);
        assert_eq!(seen(&mine, &chosen), (Language::Auto, 88, Mode::Window));
        assert!(!p.locks("AppLanguage") && p.any() && !p.kiosk());
        assert!(p.entries().iter().all(|e| !e.enforced));
        assert_eq!(p.entries().len(), 3);
    }

    #[test]
    fn what_the_company_requires_wins_over_everything() {
        let p = Policies::with_suggestions(
            vals(&[("AppLanguage", "pt-BR")]),
            Values::default(),
            vals(&[("AppLanguage", "es-ES"), ("AppThemeMode", "Dark")]),
            Values::default(),
        );
        let mut chosen = untouched();
        chosen.add(["Language", "ThemeMode"]);
        let mine = Settings { language: Language::En, theme_mode: ThemeMode::Light, ..Default::default() };
        let s = p.resolve_for(&mine, &chosen);
        assert_eq!((s.language, s.theme_mode), (Language::Pt, ThemeMode::Light));
        assert!(p.locks("AppLanguage") && !p.locks("AppThemeMode"));
        let e = p.entries();
        assert_eq!(e.iter().filter(|e| e.name == "AppLanguage").count(), 1, "the suggestion has no effect: {e:?}");
    }

    /// Until 2.0.1 nobody wrote down what was a choice. There, whatever is not as it came was chosen.
    #[test]
    fn settings_of_before_keep_what_is_not_as_it_came() {
        let p = suggested(&[("AppLanguage", "es-ES"), ("JpegQuality", "70")], &[]);
        let old = Settings { language: Language::Pt, ..Default::default() };
        let mut chosen = Chosen::default();
        chosen.complete(&old, &Settings::default());
        let s = p.resolve_for(&old, &chosen);
        assert_eq!((s.language, s.jpeg_quality), (Language::Pt, 70));
    }

    #[test]
    fn updates_that_are_off_are_shown_as_off() {
        let mine = Settings { enable_auto_update: false, auto_update_mode: UpdateMode::Notify, ..Default::default() };
        assert_eq!(policies(&[], &[]).resolve(&mine).auto_update_mode, UpdateMode::Off);
    }

    #[test]
    fn a_suggestion_does_not_undo_a_choice_that_it_touches_on_the_way() {
        let p = suggested(&[("PrimaryPrintHotkeyPreset", "Fn+PrintScreen")], &[]);
        assert!(p.resolve_for(&Settings::default(), &untouched()).intercept_win_shift_s);
        let mut chosen = untouched();
        chosen.add(["InterceptWinShiftS"]);
        assert!(!p.resolve_for(&Settings::default(), &chosen).intercept_win_shift_s);
    }

    /// Nobody protects a computer with a suggestion.
    #[test]
    fn protection_is_never_a_suggestion() {
        let p = suggested(&[("PreventUserExit", "1"), ("ProtectionProfile", "2"), ("LockHotkeys", "1")], &[]);
        assert!(!p.any() && p.entries().is_empty());
        assert_eq!(p.resolve_for(&Settings::default(), &untouched()), policies(&[], &[]).resolve(&Settings::default()));
    }

    /// Intune also writes the fields that were left empty.
    #[test]
    fn an_empty_field_defines_nothing() {
        let company = vals(&[("RegionHotkey", ""), ("WindowHotkey", "None"), ("CompanyName", "  ")]);
        let p = Policies::with_suggestions(
            company,
            vals(&[("RegionHotkey", "F9")]),
            vals(&[("DefaultSaveFolder", "")]),
            vals(&[("DefaultSaveFolder", "C:\\Shots")]),
        );
        let s = p.resolve_for(&Settings::default(), &untouched());
        assert_eq!((s.region_hotkey.as_str(), s.save_folder.as_str()), ("F9", "C:\\Shots"), "the ones of the user");
        assert!(!p.locks("CompanyName") && p.entries().iter().all(|e| e.name != "CompanyName"));
        assert_eq!((s.window_hotkey.as_str(), p.locks("WindowHotkey")), ("", true), "no shortcut at all");
    }

    /// A name written wrong in a script has no effect, and somebody has to be told.
    #[test]
    fn a_name_that_is_not_a_policy_is_only_told() {
        let p = Policies::with_suggestions(
            vals(&[("AppLanguag", "es-ES"), ("apptheMEmode", "Dark"), ("UpdateChannel", "Beta")]),
            Values::default(),
            Values::default(),
            vals(&[("Jpeg Quality", "70")]),
        );
        assert_eq!(p.unknown(), ["AppLanguag", "Jpeg Quality"]);
        let names: Vec<_> = p.entries().into_iter().map(|e| e.name).collect();
        assert_eq!(names, ["apptheMEmode"]);
        assert!(!p.suggests() && policies(&[("LockHotkey", "1")], &[]).unknown() == ["LockHotkey"]);
        assert!(!policies(&[("LockHotkey", "1")], &[]).any(), "nothing is managed by it");
    }

    /// The mode "initial values" reaches whoever already used the program and never touched the option.
    #[test]
    fn seed_mode_follows_the_policy_until_the_person_decides() {
        let p = policies(&[("PolicyEnforcementMode", "1"), ("AppThemeMode", "Dark")], &[]);
        assert_eq!(p.resolve_for(&Settings::default(), &untouched()).theme_mode, ThemeMode::Dark);
        let mut chosen = untouched();
        chosen.add(["ThemeMode"]);
        assert_eq!(p.resolve_for(&Settings::default(), &chosen).theme_mode, ThemeMode::System);
        assert!(!p.locks("AppThemeMode"));
    }

    #[test]
    fn device_preset_beats_user_custom_shortcut() {
        let p = policies(
            &[("PrimaryPrintHotkeyPreset", "Ctrl+Shift+S")],
            &[("PrimaryPrintHotkeyPreset", "Custom"), ("PrimaryPrintHotkey", "F9")],
        );
        assert_eq!(p.resolve(&Settings::default()).primary_print_hotkey, "Ctrl+Shift+S");
    }

    #[test]
    fn notebook_preset_turns_the_helpers_on() {
        let off = Settings { replace_print_screen: false, allow_print_screen_fallbacks: false, ..Default::default() };
        let p = policies(&[("PrimaryPrintHotkeyPreset", "Fn+PrintScreen")], &[]);
        let s = p.resolve(&off);
        assert_eq!(s.primary_print_hotkey, "PrintScreen");
        assert!(s.replace_print_screen && s.allow_print_screen_fallbacks && s.intercept_win_shift_s);
        assert!(p.locks("ReplacePrintScreen") && p.locks("PrimaryPrintHotkey"));
        // An explicit policy is respected.
        let p = policies(&[("PrimaryPrintHotkeyPreset", "Fn+PrintScreen"), ("InterceptWinShiftS", "0")], &[]);
        assert!(!p.resolve(&off).intercept_win_shift_s);
    }

    #[test]
    fn lock_hotkeys_locks_every_shortcut() {
        let p = policies(&[("LockHotkeys", "1")], &[]);
        for a in Action::ALL {
            assert!(p.locks(a.policy()), "{a:?}");
        }
        assert!(p.locks("InterceptWinShiftS") && !p.locks("JpegQuality"));
    }

    #[test]
    fn no_saving_to_disk() {
        let p = policies(&[("DisableSaveToDisk", "1"), ("PostCaptureWorkflow", "QuickSaveAndCopy")], &[]);
        let s = p.resolve(&Settings { auto_save_captures: true, ..Default::default() });
        assert!(!s.auto_save_captures);
        assert_eq!(s.post_capture_workflow, Workflow::Copy);
        assert!(p.locks("AutoSaveCaptures"));
    }

    #[test]
    fn kiosk_locks_everything() {
        let p = policies(&[("PolicyEnforcementMode", "2"), ("CompanyName", "Contoso")], &[]);
        assert!(p.kiosk() && p.locks("BlurStrength"));
        assert!(!policies(&[("PolicyEnforcementMode", "2")], &[]).kiosk(), "the mode alone is not a policy");
    }

    #[test]
    fn protection_profiles_and_updates() {
        let s = policies(&[("ProtectionProfile", "1")], &[]).resolve(&Settings::default());
        assert!(s.prevent_user_exit && s.always_show_tray_icon && !s.enable_watchdog_guardian);
        let s = policies(&[("PreventUserExit", "1")], &[]).resolve(&Settings::default());
        assert!(s.enable_watchdog_guardian && s.protect_process_dacl);
        let s = policies(&[("EnableAutoUpdate", "0")], &[]).resolve(&Settings::default());
        assert_eq!(s.auto_update_mode, UpdateMode::Off);
        let s = policies(&[("CustomUpdateUrl", "http://insecure.example")], &[]).resolve(&Settings::default());
        assert_eq!(s.custom_update_url, "");
        let s = policies(&[("CustomUpdateUrl", "contoso/fork")], &[]).resolve(&Settings::default());
        assert_eq!(s.custom_update_url, "contoso/fork");
    }

    /// The name in `settings.json` of what a policy decides.
    fn decides(policy: &str) -> &str {
        match policy {
            "AppLanguage" => "Language",
            "AppThemeMode" => "ThemeMode",
            "ThemeAccentPreset" | "ThemeAccentColor" => "AccentColor",
            "PrimaryPrintHotkeyPreset" => "PrimaryPrintHotkey",
            "DefaultSaveFolder" => "SaveFolder",
            "DefaultFileNamePattern" => "FileNamePattern",
            "DefaultImageFormat" => "ImageFormat",
            "DefaultStrokeColor" => "StrokeColor",
            "DefaultStrokeThickness" => "StrokeThickness",
            "DimOpacityPercent" => "DimOpacity",
            "EnforceWatermark" => "EnableWatermark",
            same => same,
        }
    }

    /// People who changed one preference, by its name.
    fn people() -> Vec<(String, Settings)> {
        use serde_json::{Value as Json, json};
        let came = crate::files::parts(&Settings::default());
        let texts = "Light Window QuickCopy NotifyOnly Disabled OpenHub JPEG es-ES F9 #123456 Aurora x".split(' ');
        let texts: Vec<Json> = texts.map(|t| json!(t)).collect();
        let mut all = vec![];
        for (name, now) in came.iter().filter(|(name, _)| crate::chosen::is_a_choice(name)) {
            let others = match now {
                Json::Bool(b) => vec![json!(!b)],
                Json::Number(_) => [1, 60].map(|n| json!(n)).to_vec(),
                _ => texts.clone(),
            };
            let changed = others.into_iter().filter_map(|other| {
                let mut mine = came.clone();
                mine.insert(name.clone(), other);
                serde_json::from_value::<Settings>(Json::Object(mine)).ok()
            });
            all.extend(changed.filter(|s| *s != Settings::default()).take(3).map(|s| (name.clone(), s)));
        }
        assert!(all.len() > 60, "{}", all.len());
        all
    }

    const SAMPLES: [&str; 20] = [
        "0",
        "1",
        "2",
        "3",
        "60",
        "Dark",
        "es-ES",
        "F9",
        "Fn+PrintScreen",
        "Aurora",
        "Monitor",
        "QuickCopy",
        "OpenStudio",
        "AutoInstall",
        "NotifyOnly",
        "Disabled",
        "OpenHub",
        "JPEG",
        "#123456",
        "https://a.example/b.png",
    ];

    /// What is in force for a preference, by its name in the file.
    fn seen(p: &Policies, s: &Settings, key: &str) -> Option<serde_json::Value> {
        crate::files::parts(&p.resolve(s)).get(key).cloned()
    }

    /// Values with different effects that this policy understands: they decide also for whoever had changed the same thing.
    fn samples(policy: &str, people: &[(String, Settings)]) -> Vec<&'static str> {
        let key = decides(policy);
        assert!(seen(&Policies::default(), &Settings::default(), key).is_some(), "{key} is not a name of the settings");
        let mut found: Vec<(&str, _)> = vec![];
        for value in SAMPLES {
            let p = policies(&[(policy, value)], &[]);
            let now = seen(&p, &Settings::default(), key);
            let new = found.len() < 4 && found.iter().all(|(_, other)| *other != now);
            if new && people.iter().filter(|(who, _)| who == key).all(|(_, s)| seen(&p, s, key) == now) {
                found.push((value, now));
            }
        }
        assert!(!found.is_empty(), "no sample for {policy}");
        found.into_iter().map(|(value, _)| value).collect()
    }

    fn all_but_the_mode() -> impl Iterator<Item = &'static str> {
        NAMES.into_iter().filter(|n| *n != "PolicyEnforcementMode")
    }

    #[test]
    fn nothing_that_a_person_changes_undoes_a_policy() {
        let people = people();
        let mut undone = vec![];
        for policy in all_but_the_mode() {
            for value in samples(policy, &people) {
                let (p, key) = (policies(&[(policy, value)], &[]), decides(policy));
                let required = seen(&p, &Settings::default(), key);
                let others = people.iter().filter(|(_, s)| seen(&p, s, key) != required);
                undone.extend(others.map(|(who, _)| format!("{policy} = {value} by {who}")));
            }
        }
        undone.dedup();
        assert!(undone.is_empty(), "{} of them:\n{}", undone.len(), undone.join("\n"));
    }

    /// The policies that change more than the preference with their name.
    const FAR_REACHING: [(&str, &str); 13] = [
        ("DisableSaveToDisk", "1"),
        ("EnableAutoUpdate", "0"),
        ("EnableWatchdogGuardian", "0"),
        ("ForcePrintScreenKey", "1"),
        ("PreventUserExit", "0"),
        ("PreventUserExit", "1"),
        ("PrimaryPrintHotkey", "Fn+PrintScreen"),
        ("PrimaryPrintHotkeyPreset", "Fn+PrintScreen"),
        ("ProtectionProfile", "2"),
        ("ProtectProcessDacl", "0"),
        ("ThemeAccentColor", "#123456"),
        ("ThemeAccentPreset", "Aurora"),
        ("AutoUpdateMode", "Disabled"),
    ];

    #[test]
    fn nothing_that_is_for_the_user_undoes_what_is_for_the_computer() {
        // A ban holds for whoever it was written for, and protection brings more with it.
        let stronger = [
            ("AutoSaveCaptures", "DisableSaveToDisk"),
            ("AutoUpdateMode", "EnableAutoUpdate"),
            ("CloseToTray", "PreventUserExit"),
            ("CloseToTray", "ProtectionProfile"),
            ("StartWithWindows", "PreventUserExit"),
            ("StartWithWindows", "ProtectionProfile"),
        ];
        let (people, mut undone) = (people(), vec![]);
        for policy in all_but_the_mode() {
            for value in samples(policy, &people) {
                let seen =
                    |user: &[_]| seen(&policies(&[(policy, value)], user), &Settings::default(), decides(policy));
                let others = FAR_REACHING.iter().filter(|(n, _)| *n != policy && !stronger.contains(&(policy, n)));
                let others = others.filter(|other| seen(&[**other]) != seen(&[]));
                undone.extend(others.map(|(n, v)| format!("{policy} = {value} by {n} = {v}")));
            }
        }
        assert!(undone.is_empty(), "{} of them:\n{}", undone.len(), undone.join("\n"));
    }

    /// What the person changed, one thing at a time, and any default of the company.
    #[test]
    fn no_default_undoes_a_choice() {
        let free = Policies::default();
        let people = people().into_iter().map(|(who, s)| {
            let mut chosen = untouched();
            chosen.add([who.clone()]);
            (seen(&free, &s, &who), chosen, who, s)
        });
        let (people, mut undone): (Vec<_>, _) = (people.collect(), vec![]);
        for policy in all_but_the_mode() {
            for value in ["0", "1", "F9", "Fn+PrintScreen", "NotifyOnly", "Disabled", "QuickSaveAndCopy"] {
                let p = suggested(&[(policy, value)], &[]);
                if p.resolve_for(&Settings::default(), &untouched()) == Settings::default() {
                    continue;
                }
                for (choice, chosen, who, mine) in &people {
                    let s = p.resolve_for(mine, chosen);
                    let agrees = s.replace_print_screen || !s.force_print_screen_key;
                    if crate::files::parts(&s).get(who) != choice.as_ref() || !agrees {
                        undone.push(format!("{who} by {policy} = {value}"));
                    }
                }
            }
        }
        undone.dedup();
        assert!(undone.is_empty(), "{} of them:\n{}", undone.len(), undone.join("\n"));
    }

    /// Whoever already used the program and changed nothing also receives it.
    #[test]
    fn every_default_has_an_effect() {
        let came = Settings::default();
        let none = all_but_the_mode().filter(|n| !never_suggested(n)).filter(|policy| {
            let same = |v: &&str| suggested(&[(policy, v)], &[]).resolve_for(&came, &untouched()) == came;
            SAMPLES.iter().chain(&["C:\\x\\y.png"]).all(same)
        });
        assert_eq!(none.collect::<Vec<_>>(), [""; 0]);
        let off = suggested(&[("EnableAutoUpdate", "0")], &[]).resolve_for(&came, &untouched());
        assert_eq!((off.enable_auto_update, off.auto_update_mode), (false, UpdateMode::Off));
    }

    #[test]
    fn a_default_for_what_is_also_required_has_no_effect() {
        let came = Settings::default();
        let values = ["0", "1", "F9", "Fn+PrintScreen", "NotifyOnly", "Disabled", "QuickSaveAndCopy"];
        let same_thing = |a: &str, b: &str| a == b || decides(a) == decides(b);
        let mut left = vec![];
        for policy in all_but_the_mode() {
            for other in NAMES.into_iter().filter(|n| same_thing(policy, n)) {
                for (v, d) in values.iter().flat_map(|v| values.map(|d| (*v, d))) {
                    let suggestion = vals(&[(other, d)]);
                    let required = vals(&[(policy, v)]);
                    let both = Policies::with_suggestions(required, Values::default(), suggestion, Values::default());
                    let alone = policies(&[(policy, v)], &[]);
                    if both.resolve_for(&came, &untouched()) != alone.resolve_for(&came, &untouched())
                        || both.entries().len() != 1
                    {
                        left.push(format!("{other} = {d} under {policy} = {v}"));
                    }
                }
            }
        }
        assert!(left.is_empty(), "{} of them:\n{}", left.len(), left.join("\n"));
    }

    /// Until 2.0.1 the first run wrote the initial values in the file, and nobody chose them.
    #[test]
    fn the_initial_values_of_before_are_not_choices() {
        for one in [
            ("EnableAutoUpdate", "0"),
            ("AutoUpdateMode", "NotifyOnly"),
            ("PreventUserExit", "1"),
            ("RegionHotkey", "F9"),
        ] {
            let mut file = factory();
            apply(&mut file, &vals(&[one]));
            file.normalize();
            if !file.enable_auto_update {
                file.auto_update_mode = UpdateMode::Off;
            }
            let mut chosen = Chosen::default();
            chosen.complete(&file, &policies(&[("PolicyEnforcementMode", "1"), one], &[]).came(&file));
            assert_eq!(chosen, untouched(), "{one:?}");
        }
    }

    /// How a new file begins where the setup had these options.
    fn new_file(setup: &[(&str, &str)]) -> Settings {
        let mut s = Settings::default();
        s.apply_machine_defaults(&vals(setup));
        s
    }

    /// The file of whoever opened 2.0.1 for the first time, as it is read now. The text is what 2.0.1 wrote and a file without
    /// options nor policies does not have.
    fn began_in_2_0_1(new: &Settings, written: &str) -> Settings {
        let mut file = Settings::from_json(written).unwrap();
        file.take_orders(new);
        file
    }

    /// Until 2.0.1 it did not leave with the policy: it was in the file, as if the person had chosen it.
    #[test]
    fn what_was_required_when_somebody_began_leaves_with_the_policy() {
        // The options of the setup, the policies and what 2.0.1 wrote.
        type Policies<'a> = &'a [(&'a str, &'a str)];
        let all: [(Policies, Policies, &str); 15] = [
            (
                &[],
                &[("PreventUserExit", "1")],
                r#"{"EnableWatchdogGuardian":true,"PreventUserExit":true,"ProtectProcessDacl":true}"#,
            ),
            (
                &[],
                &[("ProtectionProfile", "2")],
                r#"{"EnableWatchdogGuardian":true,"PreventUserExit":true,"ProtectProcessDacl":true,"ProtectionProfile":2}"#,
            ),
            (
                &[],
                &[("ProtectionProfile", "1"), ("StartWithWindows", "1"), ("CloseToTray", "1")],
                r#"{"PreventUserExit":true,"ProtectionProfile":1}"#,
            ),
            (
                &[],
                &[("LockHotkeys", "1"), ("RegionHotkey", "F9"), ("PrimaryPrintHotkeyPreset", "Ctrl+PrintScreen")],
                r#"{"LockHotkeys":true,"PrimaryPrintHotkey":"Ctrl+PrintScreen","RegionHotkey":"F9"}"#,
            ),
            (
                &[],
                &[("ForcePrintScreenKey", "1"), ("InterceptWinShiftS", "1")],
                r#"{"ForcePrintScreenKey":true,"InterceptWinShiftS":true}"#,
            ),
            (
                &[],
                &[("AppLanguage", "pt-BR"), ("AppThemeMode", "Dark"), ("ThemeAccentColor", "#22C55E")],
                r##"{"AccentColor":"#22C55E","Language":"pt-BR","ThemeMode":"Dark"}"##,
            ),
            (
                &[],
                &[("EnforceWatermark", "1"), ("WatermarkTemplate", "{company}"), ("CompanyName", "Contoso")],
                r#"{"CompanyName":"Contoso","EnableWatermark":true,"WatermarkTemplate":"{company}"}"#,
            ),
            (
                &[],
                &[
                    ("DisableSaveToDisk", "1"),
                    ("PostCaptureWorkflow", "SaveAndCopy"),
                    ("DefaultSaveFolder", "C:\\Pictures"),
                ],
                r#"{"DisableSaveToDisk":true,"SaveFolder":"C:\\Pictures"}"#,
            ),
            (
                &[],
                &[("EnableAutoUpdate", "0"), ("UpdateCheckIntervalHours", "72"), ("DimOpacityPercent", "70")],
                r#"{"AutoUpdateMode":"Disabled","DimOpacity":0.7,"EnableAutoUpdate":false,"UpdateCheckIntervalHours":72}"#,
            ),
            (
                &[],
                &[("CustomUpdateUrl", "contoso/atlas"), ("ProtectionProfile", "2")],
                r#"{"EnableWatchdogGuardian":true,"PreventUserExit":true,"ProtectProcessDacl":true,"ProtectionProfile":2}"#,
            ),
            (
                &[],
                &[("DisableOcr", "1"), ("MaxHistoryItems", "0"), ("HideUpdateSettings", "1"), ("PreventUserExit", "1")],
                r#"{"DisableOcr":true,"EnableWatchdogGuardian":true,"HideUpdateSettings":true,"MaxHistoryItems":0,
                    "PreventUserExit":true,"ProtectProcessDacl":true}"#,
            ),
            // The setup had said something else.
            (
                &[("EnableAutoUpdate", "0")],
                &[("AutoUpdateMode", "Disabled"), ("ProtectionProfile", "2")],
                r#"{"AutoUpdateMode":"Disabled","EnableAutoUpdate":false,"EnableWatchdogGuardian":true,
                    "PreventUserExit":true,"ProtectProcessDacl":true,"ProtectionProfile":2}"#,
            ),
            (
                &[("ForcePrintScreenKey", "1")],
                &[("ReplacePrintScreen", "0"), ("AppLanguage", "pt-BR"), ("AppThemeMode", "Dark")],
                r#"{"ForcePrintScreenKey":true,"Language":"pt-BR","ThemeMode":"Dark"}"#,
            ),
            (
                &[("PreventUserExit", "1")],
                &[("CloseToTray", "0"), ("AppLanguage", "pt-BR"), ("AppThemeMode", "Dark")],
                r#"{"Language":"pt-BR","PreventUserExit":true,"ThemeMode":"Dark"}"#,
            ),
            (
                &[("PreventUserExit", "1")],
                &[("StartWithWindows", "0"), ("AppLanguage", "pt-BR"), ("AppThemeMode", "Dark")],
                r#"{"Language":"pt-BR","PreventUserExit":true,"ThemeMode":"Dark"}"#,
            ),
        ];
        let mut wrong = vec![];
        for (setup, one, written) in all {
            let new = new_file(setup);
            let file = began_in_2_0_1(&new, written);
            for mode in ["0", "2"] {
                let p = policies(&[one, &[("PolicyEnforcementMode", mode)]].concat(), &[]);
                let mut chosen = Chosen::default();
                chosen.complete(&file, &p.came_from(&new, &file));
                let left = p.without_orders_from(&new, &file, &chosen);
                assert_eq!(
                    p.resolve_for(&left, &chosen),
                    p.resolve_for(&file, &chosen),
                    "{one:?} changes something today"
                );
                if (&chosen, &left) != (&untouched(), &new) {
                    wrong.push(format!("{setup:?} {one:?} {mode}: {chosen:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The company goes on changing its policies, and some controls of 2.0.1 were free under one of them. What is no longer as
    /// required stays, as if it had been chosen, and does not keep the rest.
    #[test]
    fn most_of_what_was_required_is_enough_to_know_it() {
        let new = Settings::default();
        let began = began_in_2_0_1(
            &new,
            r#"{"EnableWatchdogGuardian":true,"Language":"pt-BR","PreventUserExit":true,"ProtectProcessDacl":true,
                "RegionHotkey":"F9","ThemeMode":"Dark"}"#,
        );
        let today = |other: &[(&str, &str)], file: &Settings| {
            let same = [("PreventUserExit", "1"), ("AppLanguage", "pt-BR")];
            let p = policies(&[&same, other].concat(), &[]);
            let mut chosen = Chosen::default();
            chosen.complete(file, &p.came_from(&new, file));
            let names = ["Language", "PreventUserExit", "RegionHotkey", "ThemeMode"];
            let names = names.into_iter().filter(|n| chosen.has(n)).collect::<Vec<_>>();
            (p.without_orders_from(&new, file, &chosen), names)
        };
        let dark = Settings { theme_mode: ThemeMode::Dark, ..new.clone() };
        // Another value now, and one policy that nobody had that day.
        let other = [("RegionHotkey", "F9"), ("AppThemeMode", "Light"), ("JpegQuality", "80")];
        assert_eq!(today(&other, &began), (dark, vec!["ThemeMode"]));
        // One of the profiles of shortcuts.
        let changed = Settings { region_hotkey: "Ctrl+Shift+4".into(), ..began };
        let mine = Settings { region_hotkey: "Ctrl+Shift+4".into(), ..new.clone() };
        let same = [("RegionHotkey", "F9"), ("AppThemeMode", "Dark")];
        assert_eq!(today(&same, &changed), (mine, vec!["RegionHotkey"]));
    }

    /// The computer may be turned off when half of it is written, and then somebody looks at the file again.
    #[test]
    fn what_is_known_to_be_a_choice_stays() {
        let new = Settings::default();
        let file = Settings { language: Language::Pt, theme_mode: ThemeMode::Dark, ..new.clone() };
        let p = policies(&[("AppLanguage", "pt-BR"), ("AppThemeMode", "Dark")], &[]);
        let mut chosen = Chosen::default();
        assert_eq!(p.without_orders_from(&new, &file, &chosen), new);
        chosen.add(["Language"]);
        assert_eq!(p.without_orders_from(&new, &file, &chosen), Settings { language: Language::Pt, ..new.clone() });
    }

    /// In the mode of the initial values, these stay, and only the shortcuts and the protection are required.
    #[test]
    fn the_initial_values_stay_when_what_was_required_leaves() {
        let p = policies(
            &[
                ("PolicyEnforcementMode", "1"),
                ("AppThemeMode", "Dark"),
                ("RegionHotkey", "F9"),
                ("ProtectionProfile", "2"),
            ],
            &[],
        );
        let new = Settings::default();
        let file = began_in_2_0_1(
            &new,
            r#"{"EnableWatchdogGuardian":true,"PreventUserExit":true,"ProtectProcessDacl":true,"ProtectionProfile":2,
                "RegionHotkey":"F9","ThemeMode":"Dark"}"#,
        );
        let mut chosen = Chosen::default();
        chosen.complete(&file, &p.came_from(&new, &file));
        assert_eq!(chosen, untouched());
        assert_eq!(p.without_orders_from(&new, &file, &chosen), Settings { theme_mode: ThemeMode::Dark, ..new });
    }

    /// The policies may have come later. What somebody chose may be the same as one of them, and is still a choice.
    #[test]
    fn whoever_began_before_the_policies_keeps_everything() {
        let p = policies(&[("AppLanguage", "pt-BR"), ("PreventUserExit", "1"), ("RegionHotkey", "F9")], &[]);
        let file = Settings { language: Language::Pt, prevent_user_exit: true, jpeg_quality: 60, ..factory() };
        let mut chosen = Chosen::default();
        chosen.complete(&file, &p.came(&file));
        assert!(["Language", "PreventUserExit", "JpegQuality"].iter().all(|n| chosen.has(n)));
        assert_eq!(p.without_orders(&file, &Chosen::default()), file);
        // Also when the company requires what everybody begins with: nobody could have turned it off afterwards.
        let p = policies(&[("AppLanguage", "pt-BR"), ("StartWithWindows", "1")], &[]);
        let file = Settings { language: Language::Pt, start_with_windows: false, ..Settings::default() };
        assert_eq!(p.without_orders_from(&Settings::default(), &file, &Chosen::default()), file);
    }

    /// They are in force while the policy is there, and nobody may have to look for them in the file on the day it goes.
    #[test]
    fn a_new_file_has_the_initial_values_and_no_requirement() {
        let p = policies(
            &[
                ("PolicyEnforcementMode", "1"),
                ("AppThemeMode", "Dark"),
                ("DisableOcr", "1"),
                ("ForcePrintScreenKey", "1"),
                ("LockHotkeys", "1"),
                ("ProtectionProfile", "2"),
                ("PreventUserExit", "1"),
                ("RegionHotkey", "F9"),
            ],
            &[],
        );
        let file = p.seed(&Settings::default());
        assert_eq!(file, Settings { theme_mode: ThemeMode::Dark, ..Settings::default() });
        let s = p.resolve_for(&file, &untouched());
        assert!(s.prevent_user_exit && s.force_print_screen_key && s.disable_ocr && s.region_hotkey == "F9");
    }

    /// The installer may forbid it for everybody, and a policy allow it for some.
    #[test]
    fn what_cannot_be_saved_now_is_still_what_the_person_wants() {
        let mut mine = Settings {
            disable_save_to_disk: true,
            auto_save_captures: true,
            post_capture_workflow: Workflow::SaveAndCopy,
            ..Default::default()
        };
        mine.normalize();
        let seen = |p: &[(&str, &str)]| {
            let s = policies(p, &[]).resolve(&mine);
            (s.auto_save_captures, s.post_capture_workflow)
        };
        assert_eq!(seen(&[]), (false, Workflow::Copy));
        assert_eq!(seen(&[("DisableSaveToDisk", "0")]), (true, Workflow::SaveAndCopy));
    }

    /// In 1.x the icon took a capture when the company had turned off what the person had chosen for it.
    #[test]
    fn a_click_on_the_icon_does_something_without_text_reading() {
        let mine = Settings { tray_click_action: TrayClick::Ocr, ..Default::default() };
        let click = |p: &[(&str, &str)]| policies(p, &[]).resolve(&mine).tray_click_action;
        assert_eq!(click(&[]), TrayClick::Ocr);
        assert_eq!(click(&[("DisableOcr", "1")]), TrayClick::Capture);
    }

    /// Each pair of preferences moves together, and the record may have only one of the two names.
    #[test]
    fn a_choice_that_moves_two_preferences_is_kept_whole() {
        let seen = |suggestion: (&str, &str), mine: &Settings, name: &str| {
            let mut chosen = untouched();
            chosen.add([name]);
            let s = suggested(&[suggestion], &[]).resolve_for(mine, &chosen);
            (s.replace_print_screen, s.force_print_screen_key, s.enable_auto_update, s.auto_update_mode)
        };
        let came = Settings::default();
        let auto = UpdateMode::Auto;
        let mine = Settings { replace_print_screen: false, ..came.clone() };
        assert_eq!(seen(("ForcePrintScreenKey", "1"), &mine, "ReplacePrintScreen"), (false, false, true, auto));
        let mine = Settings { force_print_screen_key: true, ..came.clone() };
        assert_eq!(seen(("ReplacePrintScreen", "0"), &mine, "ForcePrintScreenKey"), (true, true, true, auto));
        let mine = Settings { auto_update_mode: UpdateMode::Notify, ..came.clone() };
        let told = (true, false, true, UpdateMode::Notify);
        assert_eq!(seen(("EnableAutoUpdate", "0"), &mine, "AutoUpdateMode"), told);
        // The file of 1.x, where this was a switch of its own.
        let mine = Settings { enable_auto_update: false, ..came };
        let off = (true, false, false, UpdateMode::Off);
        assert_eq!(seen(("AutoUpdateMode", "NotifyOnly"), &mine, "EnableAutoUpdate"), off);
    }

    /// Nobody can turn the updates on again for an updater that takes a default for an order.
    #[test]
    fn a_default_does_not_stop_the_updater_of_the_computer() {
        let mode = |v: &[(&str, &str)]| Policies::of_the_computer(vals(v)).resolve(&Settings::default());
        for off in [("EnableAutoUpdate", "0"), ("AutoUpdateMode", "Disabled")] {
            assert_eq!(mode(&[off]).auto_update_mode, UpdateMode::Off, "{off:?} is an order");
            let s = mode(&[("PolicyEnforcementMode", "1"), off]);
            assert_eq!((s.enable_auto_update, s.auto_update_mode), (true, UpdateMode::Auto), "{off:?} is a default");
        }
        // Where the versions come from is not something that a person chooses.
        let s = mode(&[("PolicyEnforcementMode", "1"), ("CustomUpdateUrl", "contoso/fork")]);
        assert_eq!(s.custom_update_url, "contoso/fork");
    }

    /// The initial values are for what the program lets people change. For the rest there would be nowhere to change it.
    #[test]
    fn initial_values_that_nobody_can_change_are_orders() {
        let v = [("DisableOcr", "1"), ("DisableSaveToDisk", "1"), ("HideAboutSection", "1"), ("MaxHistoryItems", "3")];
        let mut all = v.to_vec();
        all.push(("PolicyEnforcementMode", "1"));
        let p = policies(&all, &[]);
        assert!(p.entries().iter().all(|e| e.enforced), "{:?}", p.entries());
        let s = p.resolve_for(&Settings::default(), &untouched());
        assert!(s.disable_ocr && s.disable_save_to_disk && s.hide_about_section && s.max_history_items == 3);
    }

    #[test]
    fn among_the_defaults_the_computer_also_wins() {
        let seen = |mode: &str| {
            let p = Policies::with_suggestions(
                vals(&[("PolicyEnforcementMode", mode)]),
                vals(&[("AppThemeMode", "Light")]),
                vals(&[("AppThemeMode", "Dark"), ("JpegQuality", "70")]),
                vals(&[("JpegQuality", "80")]),
            );
            let e = p.entries().into_iter().find(|e| e.name == "AppThemeMode").unwrap();
            let s = p.resolve_for(&Settings::default(), &untouched());
            (s.theme_mode, s.jpeg_quality, e.machine, e.enforced)
        };
        assert_eq!(seen("0"), (ThemeMode::Light, 70, false, true), "an order for the user beats any default");
        assert_eq!(seen("1"), (ThemeMode::Dark, 70, true, false), "both are defaults");
    }

    /// The control would go back by itself, or look like it did something.
    #[test]
    fn what_another_policy_decides_is_also_locked() {
        let locked = |v: (&str, &str), names: &[&str]| {
            let p = policies(&[v], &[]);
            names.iter().filter(|n| p.locks(n)).map(|n| n.to_string()).collect::<Vec<_>>()
        };
        let names = [
            "AllowPrintScreenFallbacks",
            "AutoSaveCaptures",
            "AutoUpdateMode",
            "CloseToTray",
            "EnableAutoUpdate",
            "ForcePrintScreenKey",
            "InterceptWinShiftS",
            "PreventUserExit",
            "ReplacePrintScreen",
            "StartWithWindows",
        ];
        assert_eq!(locked(("EnableAutoUpdate", "0"), &names), ["AutoUpdateMode", "EnableAutoUpdate"]);
        assert_eq!(locked(("EnableAutoUpdate", "1"), &names), ["EnableAutoUpdate"]);
        assert_eq!(locked(("AutoUpdateMode", "NotifyOnly"), &names), ["AutoUpdateMode", "EnableAutoUpdate"]);
        assert_eq!(locked(("ReplacePrintScreen", "0"), &names), ["ForcePrintScreenKey", "ReplacePrintScreen"]);
        assert_eq!(locked(("ReplacePrintScreen", "1"), &names), ["ReplacePrintScreen"]);
        assert_eq!(locked(("CloseToTray", "0"), &names), ["CloseToTray", "PreventUserExit"]);
        assert_eq!(locked(("CloseToTray", "1"), &names), ["CloseToTray"]);
        let notebook = ["AllowPrintScreenFallbacks", "InterceptWinShiftS", "ReplacePrintScreen"];
        assert_eq!(locked(("PrimaryPrintHotkeyPreset", "Fn+PrintScreen"), &names), notebook);
        // A ready-made list and a free text are one setting.
        let one = ["PrimaryPrintHotkey", "ThemeAccentColor"];
        assert_eq!(locked(("PrimaryPrintHotkeyPreset", "F9"), &one), ["PrimaryPrintHotkey"]);
        assert_eq!(locked(("ThemeAccentPreset", "Aurora"), &one), ["ThemeAccentColor"]);
    }

    /// Every policy of the administrative template must have an effect on the settings, or be a known exception.
    #[test]
    fn every_admx_policy_is_known() {
        let admx = include_str!("../../../packaging/admx/AtlasScreenShot.admx");
        let mut names: Vec<&str> = admx.split("valueName=\"").skip(1).filter_map(|s| s.split('"').next()).collect();
        names.sort_unstable();
        names.dedup();
        assert!(names.len() > 40, "{}", names.len());
        let samples = [
            "1",
            "0",
            "2",
            "3",
            "60",
            "7",
            "Dark",
            "Light",
            "es-ES",
            "F9",
            "Aurora",
            "Monitor",
            "QuickCopy",
            "OpenHub",
            "JPEG",
            "#123456",
            "NotifyOnly",
            "C:\\x\\y.png",
            "https://a.example/b",
            "texto",
            "Fn+PrintScreen",
        ];
        for n in names {
            if ["PolicyEnforcementMode", "UpdateChannel"].contains(&n) {
                continue;
            }
            let base = Settings { stroke_thickness: 5.0, ..Default::default() };
            let changed =
                samples.iter().any(|v| policies(&[(n, v)], &[]).resolve(&base) != policies(&[], &[]).resolve(&base));
            assert!(changed, "policy {n} has no effect");
        }
    }
}
