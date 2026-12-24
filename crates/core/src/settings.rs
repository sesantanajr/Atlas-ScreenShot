//! User settings. The file is the same one the 1.x versions read and write: same path, names and values, so moving
//! forward (or back) never loses a choice.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::hotkey::Binding;
use crate::protection::Protection;
use crate::reg::{self, Root, Values};
use crate::{encoding, files, log, paths};

macro_rules! text_enum {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $v:ident = $text:literal $(| $alias:literal)*),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($(#[$vm])* $v),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];

            pub fn as_str(self) -> &'static str {
                match self { $($name::$v => $text),+ }
            }

            /// Reads any spelling accepted by the policies.
            pub fn parse(s: &str) -> Option<$name> {
                let s = s.trim();
                $(if s.eq_ignore_ascii_case($text) $(|| s.eq_ignore_ascii_case($alias))* { return Some($name::$v); })+
                None
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let s = Option::<String>::deserialize(d)?.unwrap_or_default();
                Ok($name::parse(&s).unwrap_or_default())
            }
        }
    };
}

text_enum!(
    #[derive(Default)]
    Mode {
        #[default]
        Region = "Region",
        Window = "Window",
        Monitor = "Monitor",
        FullScreen = "FullScreen",
        Freeform = "Freeform",
        Circular = "Circular",
    }
);

text_enum!(
    #[derive(Default)]
    ThemeMode { #[default] System = "System", Light = "Light", Dark = "Dark" }
);

text_enum!(
    /// What happens when a capture is confirmed.
    #[derive(Default)]
    Workflow {
        #[default]
        Annotate = "Annotate",
        Copy = "QuickCopy" | "InstantCopy",
        SaveAndCopy = "QuickSaveAndCopy" | "InstantSave",
        Editor = "OpenStudio" | "Studio",
    }
);

text_enum!(
    #[derive(Default)]
    TrayClick {
        #[default]
        Capture = "StartCapture",
        Open = "OpenHub" | "OpenApp",
        Ocr = "QuickOcr" | "Ocr",
        RepeatLast = "RepeatLastRegion" | "LastRegion",
    }
);

text_enum!(
    #[derive(Default)]
    ImageFormat { #[default] Png = "PNG", Jpeg = "JPEG" | "JPG", Webp = "WEBP", Bmp = "BMP" }
);

impl ImageFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Webp => "webp",
            ImageFormat::Bmp => "bmp",
        }
    }

    pub fn from_path(p: &Path) -> Option<ImageFormat> {
        match p.extension()?.to_string_lossy().to_lowercase().as_str() {
            "png" => Some(ImageFormat::Png),
            "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
            "webp" => Some(ImageFormat::Webp),
            "bmp" => Some(ImageFormat::Bmp),
            _ => None,
        }
    }
}

text_enum!(
    #[derive(Default)]
    UpdateMode {
        #[default]
        Auto = "AutoInstall" | "SilentInstall",
        Notify = "NotifyOnly" | "CheckAndNotify",
        Manual = "ManualOnly" | "Manual",
        Off = "Disabled" | "Off",
    }
);

text_enum!(
    /// Background of the presentation frame.
    #[derive(Default)]
    Backdrop {
        #[default]
        None = "None",
        Obsidian = "Obsidian",
        Aurora = "Aurora",
        Oceanic = "Oceanic",
        Emerald = "Emerald",
        Sunset = "Sunset",
        Slate = "Slate",
    }
);

text_enum!(
    #[derive(Default)]
    Language { #[default] Auto = "Auto", Pt = "pt-BR", Es = "es-ES", En = "en-US" }
);

impl Language {
    pub fn from_tag(s: &str) -> Language {
        match s.trim().get(..2).unwrap_or_default().to_ascii_lowercase().as_str() {
            "pt" => Language::Pt,
            "es" => Language::Es,
            "en" => Language::En,
            _ => Language::Auto,
        }
    }
}

pub const DEFAULT_ACCENT: &str = "#4F6BF6";
pub const DEFAULT_PATTERN: &str = "Atlas_{date}_{time}_{seq}";
pub const DEFAULT_WATERMARK: &str = "{user} · {machine} · {date} {time}";
pub const DEFAULT_FOLDER: &str = "%USERPROFILE%\\Pictures\\Atlas ScreenShot";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Settings {
    pub config_schema_version: i32,
    pub language: Language,
    pub theme_mode: ThemeMode,
    pub accent_color: String,
    pub start_with_windows: bool,
    pub start_minimized_in_tray: bool,
    pub close_to_tray: bool,
    pub replace_print_screen: bool,
    /// Value Windows had for "use Print Screen to open the Snipping Tool" before the application changed it
    /// (-1 = it did not exist).
    pub previous_windows_snipping_setting: Option<i32>,
    pub primary_print_hotkey: String,
    pub region_hotkey: String,
    pub circular_hotkey: String,
    pub freeform_hotkey: String,
    pub repeat_last_region_hotkey: String,
    pub window_hotkey: String,
    pub monitor_hotkey: String,
    pub full_screen_hotkey: String,
    pub delayed_capture_hotkey: String,
    pub quick_ocr_hotkey: String,
    pub color_picker_hotkey: String,
    pub open_app_hotkey: String,
    pub allow_print_screen_fallbacks: bool,
    pub force_print_screen_key: bool,
    pub intercept_win_shift_s: bool,
    pub lock_hotkeys: bool,
    pub default_capture_mode: Mode,
    pub post_capture_workflow: Workflow,
    pub default_delay_seconds: i32,
    pub include_cursor: bool,
    pub default_step_start_number: i32,
    pub dim_opacity: f64,
    pub blur_strength: i32,
    pub stroke_color: String,
    pub stroke_thickness: f64,
    pub auto_copy_to_clipboard: bool,
    pub auto_save_captures: bool,
    pub save_folder: String,
    pub file_name_pattern: String,
    pub image_format: ImageFormat,
    pub show_notifications: bool,
    pub disable_ocr: bool,
    pub disable_qr_scanner: bool,
    pub disable_pin_to_screen: bool,
    pub disable_save_to_disk: bool,
    pub beauty_frame_by_default: bool,
    pub enable_watermark: bool,
    pub watermark_template: String,
    pub max_history_items: i32,
    pub jpeg_quality: i32,
    pub enable_auto_update: bool,
    pub auto_update_mode: UpdateMode,
    pub update_check_interval_hours: i32,
    pub update_channel: String,
    pub custom_update_url: String,
    pub last_update_check_utc: String,
    pub last_attempted_auto_update_version: String,
    pub last_attempted_auto_update_utc: String,
    pub protection_profile: i32,
    pub prevent_user_exit: bool,
    pub enable_watchdog_guardian: bool,
    pub protect_process_dacl: bool,
    pub default_studio_backdrop: Backdrop,
    pub company_name: String,
    pub custom_app_subtitle: String,
    pub custom_logo_path: String,
    pub custom_support_label: String,
    pub custom_support_url: String,
    pub hide_update_settings: bool,
    pub hide_about_section: bool,
    pub always_show_tray_icon: bool,
    pub tray_click_action: TrayClick,
    pub show_magnifier_loupe: bool,
    pub show_crosshair_guides: bool,
    pub play_capture_sound: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            config_schema_version: 2,
            language: Language::Auto,
            theme_mode: ThemeMode::System,
            accent_color: DEFAULT_ACCENT.into(),
            start_with_windows: true,
            start_minimized_in_tray: true,
            close_to_tray: true,
            replace_print_screen: true,
            previous_windows_snipping_setting: None,
            primary_print_hotkey: "PrintScreen".into(),
            region_hotkey: "Ctrl+Shift+S".into(),
            circular_hotkey: "Ctrl+Shift+C".into(),
            freeform_hotkey: "Ctrl+Shift+L".into(),
            repeat_last_region_hotkey: "Ctrl+Shift+R".into(),
            window_hotkey: "Alt+PrintScreen".into(),
            monitor_hotkey: "Ctrl+Alt+PrintScreen".into(),
            full_screen_hotkey: "Ctrl+PrintScreen".into(),
            delayed_capture_hotkey: "Ctrl+Shift+D".into(),
            quick_ocr_hotkey: "Ctrl+Shift+O".into(),
            color_picker_hotkey: "Ctrl+Shift+P".into(),
            open_app_hotkey: "Ctrl+Shift+A".into(),
            allow_print_screen_fallbacks: true,
            force_print_screen_key: false,
            intercept_win_shift_s: false,
            lock_hotkeys: false,
            default_capture_mode: Mode::Region,
            post_capture_workflow: Workflow::Annotate,
            default_delay_seconds: 0,
            include_cursor: false,
            default_step_start_number: 1,
            dim_opacity: 0.55,
            blur_strength: 14,
            stroke_color: "#EF4444".into(),
            stroke_thickness: 3.0,
            auto_copy_to_clipboard: true,
            auto_save_captures: false,
            save_folder: DEFAULT_FOLDER.into(),
            file_name_pattern: DEFAULT_PATTERN.into(),
            image_format: ImageFormat::Png,
            show_notifications: true,
            disable_ocr: false,
            disable_qr_scanner: false,
            disable_pin_to_screen: false,
            disable_save_to_disk: false,
            beauty_frame_by_default: false,
            enable_watermark: false,
            watermark_template: DEFAULT_WATERMARK.into(),
            max_history_items: 24,
            jpeg_quality: 94,
            enable_auto_update: true,
            auto_update_mode: UpdateMode::Auto,
            update_check_interval_hours: 24,
            update_channel: "Stable".into(),
            custom_update_url: String::new(),
            last_update_check_utc: String::new(),
            last_attempted_auto_update_version: String::new(),
            last_attempted_auto_update_utc: String::new(),
            protection_profile: 0,
            prevent_user_exit: false,
            enable_watchdog_guardian: false,
            protect_process_dacl: false,
            default_studio_backdrop: Backdrop::None,
            company_name: String::new(),
            custom_app_subtitle: String::new(),
            custom_logo_path: String::new(),
            custom_support_label: String::new(),
            custom_support_url: String::new(),
            hide_update_settings: false,
            hide_about_section: false,
            always_show_tray_icon: true,
            tray_click_action: TrayClick::Capture,
            show_magnifier_loupe: true,
            show_crosshair_guides: true,
            play_capture_sound: false,
        }
    }
}

/// "#RRGGBB" from a hex value or from one of the color names accepted by the policies.
pub fn accent(value: &str) -> String {
    let v = value.trim();
    let named = match v.to_lowercase().as_str() {
        "atlasblue" | "blue" => "#3B82F6",
        "jornadacyan" | "cyan" => "#06B6D4",
        "titangold" | "gold" => "#D99B26",
        "emerald" | "green" => "#10B981",
        "violet" | "purple" => "#8B5CF6",
        "crimson" | "red" => "#EF4444",
        "rose" => "#F43F5E",
        "indigo" => "#6366F1",
        "coral" | "orange" => "#F97316",
        "slate" => "#64748B",
        "" => DEFAULT_ACCENT,
        _ => "",
    };
    if !named.is_empty() {
        return named.into();
    }
    // The installer doubles a leading '#' when it remembers the value.
    let hex = v.trim_start_matches('#');
    if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        format!("#{}", hex.to_uppercase())
    } else {
        DEFAULT_ACCENT.into()
    }
}

pub fn stroke_color(value: &str) -> String {
    match value.trim().to_lowercase().as_str() {
        "" => "#EF4444".into(),
        "white" => "#FFFFFF".into(),
        "yellow" => "#FACC15".into(),
        "black" => "#000000".into(),
        _ => accent(value),
    }
}

/// Support link of the company: only web addresses and e-mail.
pub fn safe_support_url(raw: &str) -> String {
    let t = raw.trim();
    let l = t.to_lowercase();
    let host_ok = |p: &str| l.strip_prefix(p).is_some_and(|r| !r.trim_start_matches('/').is_empty());
    let clean = !t.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"' || c == '<' || c == '>');
    if clean && (host_ok("https://") || host_ok("http://") || host_ok("mailto:")) { t.into() } else { String::new() }
}

impl Settings {
    /// Puts every value inside its limits and in its standard form.
    pub fn normalize(&mut self) {
        self.config_schema_version = self.config_schema_version.max(2);
        self.accent_color = accent(&self.accent_color);
        self.stroke_color = stroke_color(&self.stroke_color);
        self.default_delay_seconds = self.default_delay_seconds.clamp(0, 30);
        self.default_step_start_number = self.default_step_start_number.clamp(1, 999);
        self.dim_opacity = if self.dim_opacity.is_finite() { self.dim_opacity.clamp(0.2, 0.85) } else { 0.55 };
        self.blur_strength = self.blur_strength.clamp(4, 32);
        self.stroke_thickness =
            if self.stroke_thickness.is_finite() { self.stroke_thickness.clamp(1.0, 20.0) } else { 3.0 };
        self.update_check_interval_hours = self.update_check_interval_hours.clamp(1, 720);
        self.update_channel = "Stable".into();
        self.max_history_items = self.max_history_items.clamp(0, 100);
        self.jpeg_quality = self.jpeg_quality.clamp(50, 100);
        self.protection_profile = self.protection_profile.clamp(0, 2);
        self.custom_support_url = safe_support_url(&self.custom_support_url);
        self.custom_logo_path = paths::safe_local_image(&self.custom_logo_path);
        if crate::update::Source::parse(&self.custom_update_url).is_none() {
            self.custom_update_url.clear();
        }
        self.primary_print_hotkey = match Binding::parse(&self.primary_print_hotkey) {
            Some(b) => b.to_string(),
            None => "PrintScreen".into(),
        };
        for (_, h) in self.hotkeys_mut().into_iter().skip(1) {
            *h = Binding::normalize(h);
        }
        if self.file_name_pattern.trim().is_empty() {
            self.file_name_pattern = DEFAULT_PATTERN.into();
        }
        if self.watermark_template.trim().is_empty() {
            self.watermark_template = DEFAULT_WATERMARK.into();
        }
    }

    pub fn hotkey(&self, a: Action) -> &str {
        match a {
            Action::Primary => &self.primary_print_hotkey,
            Action::Region => &self.region_hotkey,
            Action::Window => &self.window_hotkey,
            Action::Monitor => &self.monitor_hotkey,
            Action::FullScreen => &self.full_screen_hotkey,
            Action::Freeform => &self.freeform_hotkey,
            Action::Circular => &self.circular_hotkey,
            Action::RepeatLast => &self.repeat_last_region_hotkey,
            Action::Delayed => &self.delayed_capture_hotkey,
            Action::Ocr => &self.quick_ocr_hotkey,
            Action::ColorPicker => &self.color_picker_hotkey,
            Action::Open => &self.open_app_hotkey,
        }
    }

    pub fn set_hotkey(&mut self, a: Action, v: &str) {
        if let Some((_, h)) = self.hotkeys_mut().into_iter().find(|(x, _)| *x == a) {
            *h = v.into();
        }
    }

    fn hotkeys_mut(&mut self) -> [(Action, &mut String); 12] {
        [
            (Action::Primary, &mut self.primary_print_hotkey),
            (Action::Region, &mut self.region_hotkey),
            (Action::Window, &mut self.window_hotkey),
            (Action::Monitor, &mut self.monitor_hotkey),
            (Action::FullScreen, &mut self.full_screen_hotkey),
            (Action::Freeform, &mut self.freeform_hotkey),
            (Action::Circular, &mut self.circular_hotkey),
            (Action::RepeatLast, &mut self.repeat_last_region_hotkey),
            (Action::Delayed, &mut self.delayed_capture_hotkey),
            (Action::Ocr, &mut self.quick_ocr_hotkey),
            (Action::ColorPicker, &mut self.color_picker_hotkey),
            (Action::Open, &mut self.open_app_hotkey),
        ]
    }

    /// Actions that share a shortcut with another one.
    pub fn duplicated_hotkeys(&self) -> Vec<Action> {
        let used: Vec<(Action, Binding)> = Action::ALL
            .iter()
            .filter(|a| !(**a == Action::Ocr && self.disable_ocr))
            .filter_map(|a| Some((*a, Binding::parse(self.hotkey(*a))?)))
            .collect();
        used.iter().filter(|(a, b)| used.iter().any(|(c, d)| c != a && d == b)).map(|(a, _)| *a).collect()
    }

    /// Reads a settings file. A value of the wrong type keeps its default instead of invalidating the whole file.
    pub fn from_json(text: &str) -> Result<Settings, String> {
        use serde_json::Value as J;
        let file: J = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        let J::Object(file) = file else { return Err("not an object".into()) };
        let J::Object(mut all) = serde_json::to_value(Settings::default()).map_err(|e| e.to_string())? else {
            unreachable!()
        };
        for (k, v) in file {
            let Some(slot) = all.get_mut(&k) else { continue };
            let v = match (&*slot, v) {
                (J::Bool(_), v @ J::Bool(_)) | (J::String(_), v @ J::String(_)) => v,
                (J::Number(d), J::Number(n)) => match (d.is_f64(), n.as_f64()) {
                    (false, Some(f)) if !n.is_i64() => J::from(f.round() as i64),
                    _ => J::Number(n),
                },
                (J::Null, v @ (J::Number(_) | J::Null)) => v,
                _ => continue,
            };
            *slot = v;
        }
        let mut s: Settings = serde_json::from_value(J::Object(all)).map_err(|e| e.to_string())?;
        // An update source is only trusted when it comes from a machine policy.
        s.custom_update_url.clear();
        s.normalize();
        Ok(s)
    }

    /// Whatever only the company decides becomes as in `now`.
    pub(crate) fn take_orders(&mut self, now: &Settings) {
        self.custom_update_url.clone_from(&now.custom_update_url);
        self.disable_ocr = now.disable_ocr;
        self.disable_pin_to_screen = now.disable_pin_to_screen;
        self.disable_qr_scanner = now.disable_qr_scanner;
        self.disable_save_to_disk = now.disable_save_to_disk;
        self.hide_about_section = now.hide_about_section;
        self.hide_update_settings = now.hide_update_settings;
        self.max_history_items = now.max_history_items;
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Defaults chosen by whoever installed the MSI.
    pub fn apply_machine_defaults(&mut self, v: &Values) {
        let set = |slot: &mut bool, name: &str| {
            if let Some(b) = v.bool(name) {
                *slot = b;
            }
        };
        set(&mut self.start_with_windows, "AutoStart");
        set(&mut self.replace_print_screen, "ReplacePrintScreen");
        set(&mut self.enable_auto_update, "EnableAutoUpdate");
        set(&mut self.prevent_user_exit, "PreventUserExit");
        set(&mut self.disable_save_to_disk, "DisableSaveToDisk");
        set(&mut self.disable_qr_scanner, "DisableQrScanner");
        set(&mut self.enable_watchdog_guardian, "EnableWatchdogGuardian");
        set(&mut self.protect_process_dacl, "ProtectProcessDacl");
        set(&mut self.always_show_tray_icon, "AlwaysShowTrayIcon");
        set(&mut self.force_print_screen_key, "ForcePrintScreenKey");
        set(&mut self.intercept_win_shift_s, "InterceptWinShiftS");
        set(&mut self.lock_hotkeys, "LockHotkeys");
        if let Some(s) = v.text("DefaultLanguage") {
            self.language = Language::from_tag(&s);
        }
        if let Some(s) = v.text("ThemeMode") {
            self.theme_mode = ThemeMode::parse(&s).unwrap_or_default();
        }
        if let Some(s) = v.text("AccentColor") {
            self.accent_color = accent(&s);
        }
        if let Some(s) = v.text("DefaultCaptureMode") {
            self.default_capture_mode = Mode::parse(&s).unwrap_or_default();
        }
        if let Some(n) = v.int("DefaultDelaySeconds") {
            self.default_delay_seconds = n.clamp(0, 30) as i32;
        }
        if let Some(s) = v.text("AutoUpdateMode") {
            self.auto_update_mode = UpdateMode::parse(&s).unwrap_or_default();
        }
        if let Some(n) = v.int("ProtectionProfile") {
            self.protection_profile = n.clamp(0, 2) as i32;
        }
        if let Some(n) = v.int("JpegQuality") {
            self.jpeg_quality = n.clamp(50, 100) as i32;
        }
        if let Some(s) = v.text("TrayClickAction") {
            self.tray_click_action = TrayClick::parse(&s).unwrap_or_default();
        }
        if let Some(s) = v.text("PostCaptureWorkflow") {
            self.post_capture_workflow = Workflow::parse(&s).unwrap_or_default();
        }
        for (slot, name) in [
            (&mut self.company_name, "CompanyName"),
            (&mut self.custom_app_subtitle, "CustomAppSubtitle"),
            (&mut self.custom_support_label, "CustomSupportLabel"),
            (&mut self.custom_logo_path, "CustomLogoPath"),
            (&mut self.custom_support_url, "CustomSupportUrl"),
        ] {
            if let Some(s) = v.text(name) {
                *slot = s;
            }
        }
        self.set_protection(Protection::from_machine_defaults(self.protection_profile as i64, self.protection()));
        self.normalize();
    }

    pub fn protection(&self) -> Protection {
        Protection {
            prevent_exit: self.prevent_user_exit,
            watchdog: self.enable_watchdog_guardian,
            dacl: self.protect_process_dacl,
            auto_start: self.start_with_windows,
        }
    }

    pub fn set_protection(&mut self, p: Protection) {
        self.prevent_user_exit = p.prevent_exit;
        self.enable_watchdog_guardian = p.watchdog;
        self.protect_process_dacl = p.dacl;
        self.start_with_windows = p.auto_start;
    }
}

/// What a shortcut does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Primary,
    Region,
    Window,
    Monitor,
    FullScreen,
    Freeform,
    Circular,
    RepeatLast,
    Delayed,
    Ocr,
    ColorPicker,
    Open,
}

impl Action {
    pub const ALL: [Action; 12] = [
        Action::Primary,
        Action::Region,
        Action::Window,
        Action::Monitor,
        Action::FullScreen,
        Action::Freeform,
        Action::Circular,
        Action::RepeatLast,
        Action::Delayed,
        Action::Ocr,
        Action::ColorPicker,
        Action::Open,
    ];

    /// Name of the policy that controls the shortcut.
    pub fn policy(self) -> &'static str {
        match self {
            Action::Primary => "PrimaryPrintHotkey",
            Action::Region => "RegionHotkey",
            Action::Window => "WindowHotkey",
            Action::Monitor => "MonitorHotkey",
            Action::FullScreen => "FullScreenHotkey",
            Action::Freeform => "FreeformHotkey",
            Action::Circular => "CircularHotkey",
            Action::RepeatLast => "RepeatLastRegionHotkey",
            Action::Delayed => "DelayedCaptureHotkey",
            Action::Ocr => "QuickOcrHotkey",
            Action::ColorPicker => "ColorPickerHotkey",
            Action::Open => "OpenAppHotkey",
        }
    }
}

/// The program has no control for these: the company decides them, or nobody. A policy and the file give them the same name.
pub const ONLY_OF_THE_COMPANY: [&str; 8] = [
    "CustomUpdateUrl",
    "DisableOcr",
    "DisablePinToScreen",
    "DisableQrScanner",
    "DisableSaveToDisk",
    "HideAboutSection",
    "HideUpdateSettings",
    "MaxHistoryItems",
];

pub const MACHINE_KEY: &str = "Software\\AtlasScreenShot";
pub const MACHINE_DEFAULTS_KEY: &str = "Software\\AtlasScreenShot\\Defaults";

pub fn file_path() -> PathBuf {
    paths::data_dir().join("settings.json")
}

pub struct Loaded {
    pub settings: Settings,
    /// There was no usable file: first run of this person.
    pub first_run: bool,
    /// Why the file is out of reach for now: another program holds it, or it is in a network that is not there yet.
    /// These are not the choices of the person, and nobody saves anything until they are known.
    pub unread: Option<String>,
}

pub fn load() -> Loaded {
    load_from(&file_path(), true)
}

/// The same, without waiting for whoever is using the file.
pub fn load_now() -> Loaded {
    load_from(&file_path(), false)
}

fn load_from(path: &Path, patient: bool) -> Loaded {
    let aside = path.with_file_name("settings.unreadable.json");
    let mut unread = None;
    match if patient { files::read(path) } else { files::read_now(path) } {
        Ok(None) => {}
        Ok(Some(bytes)) => match Settings::from_json(&encoding::text(&bytes)) {
            Ok(mut settings) => {
                // In the file they can only be of a policy, or of an installer, that may be gone.
                settings.take_orders(&factory());
                return Loaded { settings, first_run: false, unread };
            }
            Err(e) => {
                // The next save would replace it: keep a copy so the choices can still be recovered.
                let _ = std::fs::copy(path, &aside);
                log::write("settings", &format!("settings.json could not be read ({e}); a copy was kept"));
            }
        },
        Err(e) if patient && files::is_hopeless(&e) && std::fs::rename(path, &aside).is_ok() => {
            log::write("settings", &format!("settings.json could not be opened ({e}) and was put aside"));
        }
        Err(e) => unread = Some(e.to_string()),
    }
    Loaded { settings: factory(), first_run: unread.is_none(), unread }
}

/// Settings of a new installation: built-in values plus the defaults of the installer.
pub fn factory() -> Settings {
    let mut s = Settings::default();
    s.apply_machine_defaults(&reg::values(Root::Machine, MACHINE_DEFAULTS_KEY));
    s
}

pub fn save(s: &Settings) -> std::io::Result<()> {
    files::write(&file_path(), s.to_json().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reg::Value;

    /// File written by version 1.2.7, shortened values included.
    const FROM_1X: &str = r##"{"AccentColor":"#8B5CF6","AllowPrintScreenFallbacks":true,"AlwaysShowTrayIcon":true,
        "AutoCopyToClipboard":false,"AutoSaveCaptures":true,"AutoUpdateMode":"AutoInstall","BlurStrength":14,
        "ConfigSchemaVersion":2,"CustomUpdateUrl":"https://evil.example/x","DefaultCaptureMode":"Circular",
        "DimOpacity":0.55,"EnableWatermark":false,"ImageFormat":"JPEG","JpegQuality":80,"Language":"es-ES",
        "LastAttemptedAutoUpdateVersion":"1.2.7","MaxHistoryItems":24,"PostCaptureWorkflow":"QuickSaveAndCopy",
        "PreviousWindowsSnippingSetting":-1,"PrimaryPrintHotkey":"PrintScreen","StrokeThickness":3,
        "ThemeMode":"Dark","TrayClickAction":"OpenHub","WindowHotkey":"Alt+PrintScreen"}"##;

    /// A file that is being replaced also says that nobody may read it. Only whoever insisted knows that it is for good.
    #[test]
    fn a_file_is_only_put_aside_after_insisting() {
        let folder = std::env::temp_dir().join(format!("AtlasTest-aside-{}", std::process::id()));
        let (path, aside) = (folder.join("settings.json"), folder.join("settings.unreadable.json"));
        let _ = std::fs::remove_dir_all(&folder);
        // Windows says the same about a folder in its place.
        std::fs::create_dir_all(&path).unwrap();
        assert!(load_from(&path, false).unread.is_some());
        assert!(path.exists() && !aside.exists());
        assert!(load_from(&path, true).unread.is_none());
        assert!(!path.exists() && aside.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Whoever takes them out of a file takes all of them.
    #[test]
    fn nothing_that_only_the_company_decides_is_forgotten() {
        let new = Settings::default();
        let mut other = crate::files::parts(&new);
        for name in ONLY_OF_THE_COMPANY {
            let v = other.get_mut(name).unwrap();
            *v = match v.take() {
                serde_json::Value::Bool(b) => (!b).into(),
                serde_json::Value::Number(_) => 3.into(),
                _ => "contoso/atlas".into(),
            };
        }
        let mut other: Settings = serde_json::from_value(serde_json::Value::Object(other)).unwrap();
        let changed = |s: &Settings| {
            let (a, b) = (crate::files::parts(&new), crate::files::parts(s));
            a.into_iter().filter(|(n, v)| b.get(n) != Some(v)).map(|(n, _)| n).collect::<Vec<_>>()
        };
        assert_eq!(changed(&other), ONLY_OF_THE_COMPANY);
        other.take_orders(&new);
        assert!(changed(&other).is_empty(), "{:?}", changed(&other));
    }

    /// Up to 2.0.1 the first run copied them from the policies, and nobody can change them in the program.
    #[test]
    fn restrictions_do_not_stay_in_the_file() {
        let folder = std::env::temp_dir().join(format!("AtlasTest-orders-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.json");
        let mine = Settings {
            disable_ocr: true,
            disable_pin_to_screen: true,
            disable_qr_scanner: true,
            disable_save_to_disk: true,
            hide_about_section: true,
            hide_update_settings: true,
            max_history_items: 3,
            language: Language::Es,
            ..Default::default()
        };
        std::fs::write(&path, mine.to_json()).unwrap();
        let read = load_from(&path, false).settings;
        std::fs::remove_dir_all(&folder).unwrap();
        // The installer of this computer may have its own.
        let now = factory();
        let orders = |s: &Settings| {
            let hidden = (s.hide_about_section, s.hide_update_settings, s.max_history_items);
            (s.disable_ocr, s.disable_pin_to_screen, s.disable_qr_scanner, s.disable_save_to_disk, hidden)
        };
        assert_eq!(orders(&read), orders(&now));
        assert_eq!(read.language, Language::Es, "this one was chosen");
    }

    #[test]
    fn reads_the_file_of_1x() {
        let s = Settings::from_json(&format!("\u{feff}{FROM_1X}")).unwrap();
        assert_eq!(s.accent_color, "#8B5CF6");
        assert_eq!(s.language, Language::Es);
        assert_eq!(s.theme_mode, ThemeMode::Dark);
        assert_eq!(s.default_capture_mode, Mode::Circular);
        assert_eq!(s.post_capture_workflow, Workflow::SaveAndCopy);
        assert_eq!(s.tray_click_action, TrayClick::Open);
        assert_eq!(s.image_format, ImageFormat::Jpeg);
        assert_eq!(s.previous_windows_snipping_setting, Some(-1));
        assert!(!s.auto_copy_to_clipboard && s.auto_save_captures);
        assert_eq!(s.custom_update_url, "", "never trusted from the user file");
    }

    /// Written by the original code of these versions, with nearly every option changed. Up to 1.2.6 the file starts
    /// with a byte order mark that those versions could not read themselves: each start put the defaults back. 1.2.7
    /// writes without it, but still loses what an older version left.
    const FILES_OF_1X: [(&str, &str); 3] = [
        ("1.0.0", include_str!("../tests/settings-1.0.0.json")),
        ("1.2.6", include_str!("../tests/settings-1.2.6.json")),
        ("1.2.7", include_str!("../tests/settings-1.2.7.json")),
    ];

    #[test]
    fn keeps_every_option_that_1x_wrote() {
        use serde_json::Value as J;
        for (version, file) in FILES_OF_1X {
            assert_eq!(file.starts_with('\u{feff}'), version != "1.2.7", "{version}: not the file as it was written");
            let before: J = serde_json::from_str(file.trim_start_matches('\u{feff}')).unwrap();
            let after: J = serde_json::from_str(&Settings::from_json(file).unwrap().to_json()).unwrap();
            let same = |a: &J, b: &J| a == b || a.is_number() && a.as_f64() == b.as_f64();
            for (name, v) in before.as_object().unwrap() {
                assert!(same(v, &after[name]), "{version}, {name}: {v} became {}", after[name]);
            }
        }
    }

    /// Whoever goes back to 1.2.7 finds the options there. It refuses the whole file for one value of another kind, such
    /// as null where it expects a number, and for a byte order mark.
    #[test]
    fn writes_values_that_1x_reads() {
        use serde_json::Value as J;
        let kind = |v: &J| match v {
            J::Number(n) if n.is_f64() => "fraction",
            J::Number(_) => "whole",
            J::Bool(_) => "yes or no",
            J::String(_) => "text",
            _ => "other",
        };
        let theirs: J = serde_json::from_str(FILES_OF_1X[2].1).unwrap();
        for s in [Settings::default(), Settings::from_json(FILES_OF_1X[1].1).unwrap()] {
            let text = s.to_json();
            assert!(text.starts_with('{'));
            let ours: J = serde_json::from_str(&text).unwrap();
            for (name, v) in theirs.as_object().unwrap() {
                // A fraction may be written as a whole number, and this one starts without a value.
                let ok = kind(&ours[name]) == kind(v)
                    || kind(v) == "fraction" && kind(&ours[name]) == "whole"
                    || name == "PreviousWindowsSnippingSetting" && ours[name].is_null();
                assert!(ok, "{name}: {} where 1.x writes {v}", ours[name]);
            }
        }
    }

    #[test]
    fn writes_every_name_that_1x_reads() {
        let names = include_str!("../tests/settings-1x-names.txt");
        let j: serde_json::Value = serde_json::from_str(&Settings::default().to_json()).unwrap();
        for n in names.lines().map(str::trim).filter(|n| !n.is_empty()) {
            assert!(j.get(n).is_some(), "missing {n}");
        }
        assert_eq!(j.as_object().unwrap().len(), names.lines().filter(|l| !l.trim().is_empty()).count());
    }

    #[test]
    fn one_bad_value_does_not_reset_the_others() {
        let s =
            Settings::from_json(r#"{"JpegQuality":"high","ThemeMode":null,"BlurStrength":9.6,"IncludeCursor":true}"#);
        let s = s.unwrap();
        assert_eq!(
            (s.jpeg_quality, s.theme_mode, s.blur_strength, s.include_cursor),
            (94, ThemeMode::System, 10, true)
        );
        assert!(Settings::from_json("{").is_err());
        assert!(Settings::from_json("[]").is_err());
    }

    #[test]
    fn limits() {
        let mut s = Settings { jpeg_quality: 5, blur_strength: 99, stroke_thickness: f64::NAN, ..Default::default() };
        s.region_hotkey = "nonsense".into();
        s.primary_print_hotkey = "nonsense".into();
        s.normalize();
        assert_eq!((s.jpeg_quality, s.blur_strength, s.stroke_thickness), (50, 32, 3.0));
        assert_eq!((s.region_hotkey.as_str(), s.primary_print_hotkey.as_str()), ("", "PrintScreen"));
    }

    #[test]
    fn colors() {
        assert_eq!(accent("##4f6bf6"), "#4F6BF6");
        assert_eq!(accent("Emerald"), "#10B981");
        assert_eq!(accent("zzz"), DEFAULT_ACCENT);
        assert_eq!(stroke_color("white"), "#FFFFFF");
    }

    #[test]
    fn support_links() {
        assert_eq!(safe_support_url(" https://ajuda.empresa.com/x "), "https://ajuda.empresa.com/x");
        assert_eq!(safe_support_url("mailto:ti@empresa.com"), "mailto:ti@empresa.com");
        for bad in ["javascript:alert(1)", "file:///c:/x", "\\\\srv\\x", "https://", "ms-settings:", "https://a b"] {
            assert_eq!(safe_support_url(bad), "", "{bad}");
        }
    }

    #[test]
    fn installer_defaults() {
        let v: Values = [
            ("AutoStart", Value::Str("0".into())),
            ("AccentColor", Value::Str("##10B981".into())),
            ("DefaultLanguage", Value::Str("es-ES".into())),
            ("JpegQuality", Value::Str("80".into())),
            ("ProtectionProfile", Value::Str("1".into())),
            ("CompanyName", Value::Str("Contoso".into())),
        ]
        .into_iter()
        .collect();
        let mut s = Settings::default();
        s.apply_machine_defaults(&v);
        assert_eq!((s.accent_color.as_str(), s.jpeg_quality, s.language), ("#10B981", 80, Language::Es));
        assert_eq!(s.company_name, "Contoso");
        assert!(s.prevent_user_exit && s.start_with_windows, "the profile raises both");
        assert!(!s.enable_watchdog_guardian);
    }

    #[test]
    fn duplicated_shortcuts() {
        let mut s = Settings::default();
        assert!(s.duplicated_hotkeys().is_empty());
        s.window_hotkey = "ctrl + shift + S".into();
        assert_eq!(s.duplicated_hotkeys(), [Action::Region, Action::Window]);
    }
}
