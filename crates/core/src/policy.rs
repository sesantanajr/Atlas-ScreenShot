//! Group Policy / Intune settings (`Software\Policies\AtlasScreenShot`). The computer (HKLM) wins over the user (HKCU).
//!
//! What the company requires is worth more than what the person chose, and that is worth more than what the company only
//! suggests, which is in a key of its own, as in the browsers.

use crate::chosen::Chosen;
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
    /// What gives way to the choices of the person, whatever key it came from.
    suggested: Values,
    /// The part of it that is of the computer.
    suggested_machine: Values,
    unknown: Vec<String>,
    pub mode: Enforcement,
}

/// One list with the values of the computer on top of the ones of the user.
fn on_top(machine: &Values, user: Values) -> Values {
    let mut merged = user;
    // The list of ready-made shortcuts and the free text are one setting: a device value for either replaces both.
    if machine.contains("PrimaryPrintHotkey") || machine.contains("PrimaryPrintHotkeyPreset") {
        merged.remove("PrimaryPrintHotkey");
        merged.remove("PrimaryPrintHotkeyPreset");
    }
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

/// Protection and locks that anybody could undo would protect nothing.
fn never_suggested(name: &str) -> bool {
    const NAMES: [&str; 6] = [
        "PolicyEnforcementMode",
        "LockHotkeys",
        "ProtectionProfile",
        "PreventUserExit",
        "EnableWatchdogGuardian",
        "ProtectProcessDacl",
    ];
    NAMES.iter().any(|k| k.eq_ignore_ascii_case(name))
}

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
    is_hotkey(name) || EXTRA.iter().any(|k| k.eq_ignore_ascii_case(name))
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

    /// Only what the administrator of the computer requires. Used by the updater that runs as SYSTEM.
    pub fn read_machine() -> Policies {
        Policies::new(reg::values(Root::Machine, POLICY_KEY), Values::default())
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
        let mut merged = on_top(&machine, user);
        let mode = match merged.text("PolicyEnforcementMode").unwrap_or_default().to_lowercase().as_str() {
            "1" | "seeddefaults" => Enforcement::Seed,
            "2" | "enforcedlockedui" | "kiosk" => Enforcement::Kiosk,
            _ => Enforcement::Enforced,
        };
        merged.remove("PolicyEnforcementMode");
        let mut suggested = on_top(&suggested_machine, suggested_user);
        suggested.retain(|n| !never_suggested(n));
        if mode == Enforcement::Seed {
            let mut all = merged.clone();
            all.retain(|n| !always_enforced(n));
            suggested = on_top(&all, suggested);
        }
        Policies { machine, merged, suggested, suggested_machine, unknown, mode }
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
        let machine = |n: &str| self.suggested_machine.contains(n) || self.machine.contains(n);
        let mut all: Vec<Entry> = required.iter().map(|(n, v)| entry(n, v, self.machine.contains(n), true)).collect();
        let free = self.suggested.iter().filter(|(n, _)| !required.contains(n));
        all.extend(free.map(|(n, v)| entry(n, v, machine(n), false)));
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
            s = chosen.keep(user, factory, s);
        }
        let v = self.enforced();
        if !v.is_empty() {
            apply(&mut s, &v);
        }
        s.normalize();
        s
    }

    /// First settings of a person in the mode of the initial values. They stay when the policy goes away.
    pub fn seed(&self, user: &Settings) -> Settings {
        if self.mode != Enforcement::Seed {
            return user.clone();
        }
        let mut s = user.clone();
        apply(&mut s, &self.merged);
        s.normalize();
        s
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
        if v.contains(name) {
            return true;
        }
        let on = |n: &str| v.bool(n) == Some(true);
        let is = |n: &str| name.eq_ignore_ascii_case(n);
        let shortcut = is_hotkey(name)
            || ["ReplacePrintScreen", "AllowPrintScreenFallbacks", "ForcePrintScreenKey", "InterceptWinShiftS"]
                .iter()
                .any(|n| is(n));
        if on("LockHotkeys") && shortcut {
            return true;
        }
        if is("ReplacePrintScreen") && (on("ForcePrintScreenKey") || primary_forces_print(&v)) {
            return true;
        }
        if is("AutoSaveCaptures") && on("DisableSaveToDisk") {
            return true;
        }
        let profile = v.int("ProtectionProfile").unwrap_or(0);
        if (on("PreventUserExit") || profile >= 1)
            && ["PreventUserExit", "AlwaysShowTrayIcon", "StartWithWindows", "CloseToTray"].iter().any(|n| is(n))
        {
            return true;
        }
        if (on("PreventUserExit") || profile >= 2) && (is("EnableWatchdogGuardian") || is("ProtectProcessDacl")) {
            return true;
        }
        is("PrimaryPrintHotkey") && v.contains("PrimaryPrintHotkeyPreset")
    }
}

/// Primary shortcut chosen by policy that uses Print Screen (or its Fn variants): replacing the key cannot be turned off.
fn primary_forces_print(v: &Values) -> bool {
    let print = |s: &str| s.to_lowercase().contains("fn") || Binding::parse(s).is_some_and(|b| b.is_print());
    let preset = v.text("PrimaryPrintHotkeyPreset").filter(|p| !p.eq_ignore_ascii_case("Custom"));
    preset.is_some_and(|p| p.to_lowercase().contains("fn+") || Binding::parse(&p).is_some_and(|b| b.is_print()))
        || v.text("PrimaryPrintHotkey").is_some_and(|p| print(&p))
}

fn apply(s: &mut Settings, v: &Values) {
    let base = s.protection();

    // Print Screen and primary shortcut
    let replace = v.bool("ReplacePrintScreen");
    if let Some(b) = replace {
        s.replace_print_screen = b;
    }
    let (mut by_policy, mut fn_print) = (false, false);
    if let Some(p) = v.text("PrimaryPrintHotkeyPreset").filter(|p| !p.eq_ignore_ascii_case("Custom")) {
        fn_print |= p.to_lowercase().contains("fn+");
        if let Some(b) = Binding::parse(&p) {
            s.primary_print_hotkey = b.to_string();
            by_policy = true;
        }
    }
    if let Some(p) = v.text("PrimaryPrintHotkey") {
        fn_print |= p.to_lowercase().contains("fn");
        if let Some(b) = Binding::parse(&p) {
            s.primary_print_hotkey = b.to_string();
            by_policy = true;
        }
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
    if fn_print {
        s.replace_print_screen |= replace.is_none();
        s.allow_print_screen_fallbacks = v.bool("AllowPrintScreenFallbacks").unwrap_or(true);
        s.intercept_win_shift_s |= !v.contains("InterceptWinShiftS");
    }
    if by_policy && replace.is_none() && Binding::parse(&s.primary_print_hotkey).is_some_and(|b| b.is_print()) {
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

    s.set_protection(Protection::resolve(
        base,
        ProtectionPolicy {
            profile: v.int("ProtectionProfile"),
            prevent_exit: v.bool("PreventUserExit"),
            watchdog: v.bool("EnableWatchdogGuardian"),
            dacl: v.bool("ProtectProcessDacl"),
            auto_start: v.bool("StartWithWindows"),
        },
    ));
    if s.prevent_user_exit {
        s.close_to_tray = true;
        s.always_show_tray_icon |= !v.contains("AlwaysShowTrayIcon");
    }
    if s.disable_save_to_disk {
        s.auto_save_captures = false;
        if s.post_capture_workflow == Workflow::SaveAndCopy {
            s.post_capture_workflow = Workflow::Copy;
        }
    }
    if !s.enable_auto_update {
        s.auto_update_mode = UpdateMode::Off;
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
        let p = suggested(&[("AppLanguage", "es-ES"), ("JpegQuality", "70"), ("DisableOcr", "0")], &[]);
        // A policy that is gone had left this one, and there is nowhere to choose it.
        let old = Settings { language: Language::Pt, disable_ocr: true, ..Default::default() };
        let mut chosen = Chosen::default();
        chosen.complete(&old, &Settings::default());
        let s = p.resolve_for(&old, &chosen);
        assert_eq!((s.language, s.jpeg_quality, s.disable_ocr), (Language::Pt, 70, false));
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
