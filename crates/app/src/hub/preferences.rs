//! Preferences, in five short tabs. Every change is applied at once.

use atlas_core::names::{Who, file_stem};
use atlas_core::settings::*;

use super::capture::MODES;
use super::*;
use crate::markup::Tool;

pub const ACCENTS: [&str; 9] =
    ["#4F6BF6", "#06B6D4", "#10B981", "#8B5CF6", "#F43F5E", "#D99B26", "#F97316", "#6366F1", "#64748B"];
pub const STROKES: [&str; 8] = ["#EF4444", "#F97316", "#FACC15", "#22C55E", "#06B6D4", "#3B82F6", "#A855F7", "#FFFFFF"];

pub fn page(cx: &Cx) -> Node<Msg> {
    let th = cx.t;
    let tabs = [
        (Tab::Capture, T::TabCapture, Icon::Camera),
        (Tab::Files, T::TabFiles, Icon::FolderOpen),
        (Tab::Markup, T::TabMarkup, Icon::PencilLine),
        (Tab::Look, T::TabLook, Icon::Palette),
        (Tab::System, T::TabSystem, Icon::Settings2),
    ];
    let at = tabs.iter().position(|x| x.0 == cx.hub.tab).unwrap_or(0);
    let bar = segmented(th, tabs.iter().map(|(p, l, i)| (t(*l).to_owned(), Some(*i), Msg::Tab(*p))).collect(), at);
    let content = match cx.hub.tab {
        Tab::Capture => capture(cx),
        Tab::Files => files(cx),
        Tab::Markup => markup(cx),
        Tab::Look => look(cx),
        Tab::System => system(cx),
    };
    col()
        .gap(22.0)
        .child(page_head(th, t(T::NavPreferences), t(T::PrefSubtitle)))
        .child_opt(away(cx))
        .child(row().child(bar))
        .children(content)
}

fn text_field(cx: &Cx, name: &'static str, value: &str, hint: &str, w: f32, f: fn(&mut Settings, String)) -> Node<Msg> {
    let commit: Rc<dyn Fn(String) -> Msg> = Rc::new(move |v| set(name, move |s| f(s, v.clone())));
    field(cx.t, value, hint, move |v| Msg::Draft(name, v), Some(commit)).w(w)
}

fn number(cx: &Cx, name: &'static str, v: (f32, f32, f32, f32), label: String, f: fn(&mut Settings, f32)) -> Node<Msg> {
    row()
        .gap(12.0)
        .child(slider(cx.t, v, move |x| set(name, move |s| f(s, x))).w(160.0))
        .child(text(label, 13.0, cx.t.text).weight(600).w(44.0).align(Align::End).one_line())
}

fn capture(cx: &Cx) -> Vec<Node<Msg>> {
    let (th, s) = (cx.t, cx.s());
    let modes: Vec<_> = MODES.iter().map(|m| (m.0, t(m.1).to_owned())).collect();
    let flows: Vec<_> = [
        (Workflow::Annotate, T::AfterAnnotateLong),
        (Workflow::Copy, T::AfterCopyLong),
        (Workflow::SaveAndCopy, T::AfterSaveLong),
        (Workflow::Editor, T::AfterEditorLong),
    ]
    .iter()
    .filter(|w| w.0 != Workflow::SaveAndCopy || !s.disable_save_to_disk)
    .map(|(w, l)| (*w, t(*l).to_owned()))
    .collect();
    vec![
        group(
            th,
            "",
            vec![
                cx.row("DefaultCaptureMode", Icon::Scan, T::DefaultMode, t(T::DefaultModeText), {
                    cx.choice("DefaultCaptureMode", s.default_capture_mode, &modes, |s, v| s.default_capture_mode = v)
                }),
                cx.row("PostCaptureWorkflow", Icon::Rocket, T::AfterCapture, t(T::AfterText), {
                    cx.choice("PostCaptureWorkflow", s.post_capture_workflow, &flows, |s, v| {
                        s.post_capture_workflow = v
                    })
                }),
                cx.row("DefaultDelaySeconds", Icon::Timer, T::Delay, t(T::DelayText), {
                    let label = if s.default_delay_seconds == 0 {
                        t(T::DelayNone).into()
                    } else {
                        tf(T::Seconds, &[("n", &s.default_delay_seconds.to_string())])
                    };
                    number(
                        cx,
                        "DefaultDelaySeconds",
                        (s.default_delay_seconds as f32, 0.0, 30.0, 1.0),
                        label,
                        |s, v| s.default_delay_seconds = v as i32,
                    )
                }),
            ],
        ),
        group(
            th,
            "",
            vec![
                cx.switch(
                    "IncludeCursor",
                    Icon::MousePointer2,
                    T::IncludeCursor,
                    T::IncludeCursorText,
                    s.include_cursor,
                    |s, v| s.include_cursor = v,
                ),
                cx.switch(
                    "ShowMagnifierLoupe",
                    Icon::ZoomIn,
                    T::ShowLoupe,
                    T::ShowLoupeText,
                    s.show_magnifier_loupe,
                    |s, v| s.show_magnifier_loupe = v,
                ),
                cx.switch(
                    "ShowCrosshairGuides",
                    Icon::Focus,
                    T::ShowGuides,
                    T::ShowGuidesText,
                    s.show_crosshair_guides,
                    |s, v| s.show_crosshair_guides = v,
                ),
            ],
        ),
        group(
            th,
            "",
            vec![
                cx.switch(
                    "ShowNotifications",
                    Icon::Image,
                    T::ShowCard,
                    T::ShowCardText,
                    s.show_notifications,
                    |s, v| s.show_notifications = v,
                ),
                cx.switch(
                    "PlayCaptureSound",
                    Icon::Volume2,
                    T::PlaySound,
                    T::PlaySoundText,
                    s.play_capture_sound,
                    |s, v| s.play_capture_sound = v,
                ),
            ],
        ),
    ]
}

fn files(cx: &Cx) -> Vec<Node<Msg>> {
    let (th, s) = (cx.t, cx.s());
    let copy =
        cx.switch("AutoCopyToClipboard", Icon::Copy, T::AutoCopy, T::AutoCopyText, s.auto_copy_to_clipboard, |s, v| {
            s.auto_copy_to_clipboard = v
        });
    if s.disable_save_to_disk {
        return vec![group(th, "", vec![copy])];
    }
    let mut formats =
        vec![(ImageFormat::Png, "PNG".into()), (ImageFormat::Jpeg, "JPEG".into()), (ImageFormat::Webp, "WebP".into())];
    if s.image_format == ImageFormat::Bmp {
        formats.push((ImageFormat::Bmp, "BMP".into()));
    }
    let who = Who::current(&s.company_name);
    let example = format!(
        "{}.{}",
        file_stem(&s.file_name_pattern, &who, atlas_core::time::local_now(), cx.m.state.sequence + 1),
        s.image_format.extension()
    );
    let quality = s.image_format == ImageFormat::Jpeg;
    let mut picture = vec![cx.row("DefaultImageFormat", Icon::Image, T::Format, t(T::FormatText), {
        cx.choice("DefaultImageFormat", s.image_format, &formats, |s, v| s.image_format = v)
    })];
    if quality {
        picture.push(cx.row("JpegQuality", Icon::Sparkles, T::Quality, t(T::QualityText), {
            number(cx, "JpegQuality", (s.jpeg_quality as f32, 50.0, 100.0, 1.0), s.jpeg_quality.to_string(), |s, v| {
                s.jpeg_quality = v as i32
            })
        }));
    }
    vec![
        group(
            th,
            "",
            vec![
                copy,
                cx.switch(
                    "AutoSaveCaptures",
                    Icon::Save,
                    T::AutoSave,
                    T::AutoSaveText,
                    s.auto_save_captures,
                    |s, v| s.auto_save_captures = v,
                ),
            ],
        ),
        group(
            th,
            "",
            vec![
                cx.row("DefaultSaveFolder", Icon::FolderOpen, T::Folder, t(T::FolderText), {
                    row()
                        .gap(8.0)
                        .child(
                            text_field(cx, "DefaultSaveFolder", &s.save_folder, DEFAULT_FOLDER, 280.0, |s, v| {
                                s.save_folder = v
                            })
                            .label(t(T::Folder)),
                        )
                        .child_if(!cx.m.policies.locks("DefaultSaveFolder"), || {
                            secondary(th, t(T::Choose), None, Msg::Do(Cmd::ChooseFolder))
                        })
                }),
                cx.row(
                    "DefaultFileNamePattern",
                    Icon::FileText,
                    T::FileName,
                    &tf(T::FileNameText, &[("name", &example)]),
                    {
                        text_field(
                            cx,
                            "DefaultFileNamePattern",
                            &s.file_name_pattern,
                            DEFAULT_PATTERN,
                            280.0,
                            |s, v| s.file_name_pattern = v,
                        )
                    },
                ),
            ],
        ),
        group(th, "", picture),
    ]
}

/// The capture changes this size too, so the limits are the ones that it has there.
fn in_capture(tool: Tool, now: f32) -> (f32, f32, f32, f32) {
    let (min, max, step) = tool.sizes().unwrap();
    (now, min, max, step)
}

fn markup(cx: &Cx) -> Vec<Node<Msg>> {
    let (th, s) = (cx.t, cx.s());
    let colors = row().gap(2.0).children(STROKES.iter().map(|c| {
        let c = *c;
        swatch(
            th,
            Color::parse_hex(c).unwrap(),
            s.stroke_color.eq_ignore_ascii_case(c),
            c,
            set("DefaultStrokeColor", move |s| s.stroke_color = c.into()),
        )
    }));
    let mut frame = vec![cx.switch(
        "BeautyFrameByDefault",
        Icon::Frame,
        T::FrameDefault,
        T::FrameDefaultText,
        s.beauty_frame_by_default,
        |s, v| s.beauty_frame_by_default = v,
    )];
    let backdrops: Vec<_> = Backdrop::ALL
        .iter()
        .map(|b| (*b, if *b == Backdrop::None { t(T::FrameNone).to_owned() } else { b.as_str().to_owned() }))
        .collect();
    frame.push(cx.row("DefaultStudioBackdrop", Icon::Palette, T::FrameBackdrop, "", {
        cx.choice("DefaultStudioBackdrop", s.default_studio_backdrop, &backdrops, |s, v| s.default_studio_backdrop = v)
    }));
    let mut mark =
        vec![cx.switch("EnforceWatermark", Icon::Stamp, T::Watermark, T::WatermarkText, s.enable_watermark, |s, v| {
            s.enable_watermark = v
        })];
    if s.enable_watermark {
        let example = atlas_core::names::watermark(
            &s.watermark_template,
            &Who::current(&s.company_name),
            atlas_core::time::local_now(),
        );
        mark.push(cx.row(
            "WatermarkTemplate",
            Icon::Type,
            T::WatermarkTemplate,
            &tf(T::FileNameText, &[("name", &example)]),
            {
                text_field(cx, "WatermarkTemplate", &s.watermark_template, DEFAULT_WATERMARK, 280.0, |s, v| {
                    s.watermark_template = v
                })
            },
        ));
    }
    vec![
        group(
            th,
            "",
            vec![
                cx.row("DefaultStrokeColor", Icon::Pencil, T::StrokeColor, t(T::StrokeColorText), colors),
                cx.row("DefaultStrokeThickness", Icon::Slash, T::StrokeWidth, t(T::StrokeWidthText), {
                    let w = s.stroke_thickness;
                    let label = if w.fract() == 0.0 { format!("{w:.0} px") } else { format!("{w:.1} px") };
                    number(cx, "DefaultStrokeThickness", in_capture(Tool::Line, w as f32), label, |s, v| {
                        s.stroke_thickness = v as f64
                    })
                }),
                cx.row("DefaultStepStartNumber", Icon::ListOrdered, T::StepStart, t(T::StepStartText), {
                    number(
                        cx,
                        "DefaultStepStartNumber",
                        (s.default_step_start_number.min(50) as f32, 1.0, 50.0, 1.0),
                        s.default_step_start_number.to_string(),
                        |s, v| s.default_step_start_number = v as i32,
                    )
                }),
            ],
        ),
        group(
            th,
            "",
            vec![
                cx.row("BlurStrength", Icon::Droplets, T::BlurStrength, t(T::BlurStrengthText), {
                    number(
                        cx,
                        "BlurStrength",
                        in_capture(Tool::Blur, s.blur_strength as f32),
                        s.blur_strength.to_string(),
                        |s, v| s.blur_strength = v as i32,
                    )
                }),
                cx.row("DimOpacityPercent", Icon::Lightbulb, T::DimStrength, "", {
                    let v = (s.dim_opacity * 100.0).round();
                    number(cx, "DimOpacityPercent", (v as f32, 20.0, 85.0, 1.0), format!("{v:.0}%"), |s, v| {
                        s.dim_opacity = v as f64 / 100.0
                    })
                }),
            ],
        ),
        group(th, "", frame),
        group(th, "", mark),
    ]
}

fn look(cx: &Cx) -> Vec<Node<Msg>> {
    let (th, s) = (cx.t, cx.s());
    let themes = [
        (ThemeMode::System, T::ThemeSystem, Icon::SunMoon),
        (ThemeMode::Light, T::ThemeLight, Icon::Sun),
        (ThemeMode::Dark, T::ThemeDark, Icon::Moon),
    ];
    let at = themes.iter().position(|x| x.0 == s.theme_mode).unwrap_or(0);
    let theme = segmented(
        th,
        themes
            .iter()
            .map(|(m, l, i)| {
                let m = *m;
                (t(*l).to_owned(), Some(*i), set("AppThemeMode", move |s| s.theme_mode = m))
            })
            .collect(),
        at,
    );
    let accents = row().gap(1.0).children(ACCENTS.iter().map(|c| {
        let c = *c;
        swatch(
            th,
            Color::parse_hex(c).unwrap(),
            s.accent_color.eq_ignore_ascii_case(c),
            c,
            set("ThemeAccentColor", move |s| s.accent_color = c.into()),
        )
    }));
    let (languages, language) = super::languages(s);
    let accent = cx.guard(&["ThemeAccentPreset", "ThemeAccentColor"], accents);
    let logo = row()
        .gap(8.0)
        .child_if(!s.custom_logo_path.is_empty(), || {
            icon_button(th, Icon::Trash2, t(T::Remove), set("CustomLogoPath", |s| s.custom_logo_path.clear()))
        })
        .child(secondary(th, t(T::Choose), None, Msg::Do(Cmd::ChooseLogo)));
    let help = row()
        .gap(8.0)
        .child(text_field(cx, "CustomSupportLabel", &s.custom_support_label, t(T::Support), 110.0, |s, v| {
            s.custom_support_label = v
        }))
        .child(text_field(cx, "CustomSupportUrl", &s.custom_support_url, "https://", 200.0, |s, v| {
            s.custom_support_url = v
        }));
    vec![
        group(
            th,
            "",
            vec![
                cx.row("AppLanguage", Icon::Languages, T::LanguageLabel, "", select(th, languages, language)),
                cx.row("AppThemeMode", Icon::SunMoon, T::Theme, "", theme),
                setting(th, Icon::Palette, t(T::Accent), "", accent),
                cx.row("ThemeAccentColor", Icon::Pipette, T::AccentCustom, "", {
                    text_field(cx, "ThemeAccentColor", &s.accent_color, DEFAULT_ACCENT, 120.0, |s, v| {
                        s.accent_color = v
                    })
                }),
            ],
        ),
        group(
            th,
            t(T::GroupIdentity),
            vec![
                cx.row("CompanyName", Icon::Building2, T::BrandName, t(T::BrandNameText), {
                    text_field(cx, "CompanyName", &s.company_name, "Atlas ScreenShot", 220.0, |s, v| s.company_name = v)
                }),
                cx.row("CustomAppSubtitle", Icon::Type, T::BrandSubtitle, "", {
                    text_field(cx, "CustomAppSubtitle", &s.custom_app_subtitle, "Jornada 365", 220.0, |s, v| {
                        s.custom_app_subtitle = v
                    })
                }),
                cx.row("CustomLogoPath", Icon::Image, T::BrandLogo, t(T::BrandLogoText), logo),
                setting(
                    th,
                    Icon::LifeBuoy,
                    t(T::SupportLabel),
                    t(T::SupportLabelText),
                    cx.guard(&["CustomSupportUrl", "CustomSupportLabel"], help),
                ),
            ],
        ),
    ]
}

fn system(cx: &Cx) -> Vec<Node<Msg>> {
    let (th, s) = (cx.t, cx.s());
    let mut clicks =
        vec![(TrayClick::Capture, t(T::TrayCapture).to_owned()), (TrayClick::Open, t(T::TrayOpen).to_owned())];
    if !s.disable_ocr {
        clicks.push((TrayClick::Ocr, t(T::TrayOcr).to_owned()));
    }
    clicks.push((TrayClick::RepeatLast, t(T::TrayRepeat).to_owned()));
    vec![
        group(
            th,
            "",
            vec![
                cx.switch(
                    "StartWithWindows",
                    Icon::Power,
                    T::StartWithWindows,
                    T::StartWithWindowsText,
                    s.start_with_windows,
                    |s, v| s.start_with_windows = v,
                ),
                cx.switch(
                    "StartMinimizedInTray",
                    Icon::EyeOff,
                    T::StartHidden,
                    T::StartHiddenText,
                    s.start_minimized_in_tray,
                    |s, v| s.start_minimized_in_tray = v,
                ),
                cx.switch("CloseToTray", Icon::Layers, T::CloseToTray, T::CloseToTrayText, s.close_to_tray, |s, v| {
                    s.close_to_tray = v
                }),
            ],
        ),
        group(
            th,
            "",
            vec![
                cx.switch(
                    "AlwaysShowTrayIcon",
                    Icon::Pin,
                    T::TrayVisible,
                    T::TrayVisibleText,
                    s.always_show_tray_icon,
                    |s, v| s.always_show_tray_icon = v,
                ),
                cx.row("TrayClickAction", Icon::MousePointer2, T::TrayClick, "", {
                    cx.choice("TrayClickAction", s.tray_click_action, &clicks, |s, v| s.tray_click_action = v)
                }),
            ],
        ),
        group(
            th,
            "",
            vec![setting(
                th,
                Icon::RotateCcw,
                t(T::ResetAll),
                t(T::ResetAllText),
                secondary(th, t(T::RestoreAction), None, Msg::AskReset).disabled(cx.is_away()),
            )],
        ),
    ]
}
