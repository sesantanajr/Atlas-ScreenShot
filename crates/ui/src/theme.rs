//! Color tokens. Everything on screen takes its color from here.

use crate::geom::Color;
use crate::painter::{Fill, Shadow};

#[derive(Clone, Debug)]
pub struct Theme {
    pub dark: bool,
    pub high_contrast: bool,
    /// Window background when there is no Mica behind it.
    pub bg: Color,
    /// Tint painted over Mica.
    pub bg_tint: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub surface_press: Color,
    /// Opaque panels that float over content: menus, dialogs, toolbars.
    pub raised: Color,
    pub line: Color,
    pub line_strong: Color,
    pub text: Color,
    pub text2: Color,
    pub text3: Color,
    pub accent: Color,
    pub accent2: Color,
    pub on_accent: Color,
    /// Accent adjusted to be readable as text on the background.
    pub accent_text: Color,
    pub accent_soft: Color,
    pub accent_line: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub field: Color,
    pub scrim: Color,
    pub shadow: Shadow,
    pub shadow_big: Shadow,
}

impl Theme {
    pub fn new(dark: bool, accent: Color) -> Theme {
        // Two-tone accent: a neighbouring hue gives the gradients some life without leaving the brand color.
        let accent2 = accent.shift(26.0, if dark { 0.02 } else { 0.0 });
        let on_accent = accent.readable_text();
        if dark {
            let bg = Color::rgb(0x0E1015);
            // Menus and dialogs are the lightest background, the hardest for light text.
            let raised = Color::rgb(0x1A1D25);
            Theme {
                dark,
                high_contrast: false,
                bg,
                bg_tint: Color::rgba(0x0E1015, 0.72),
                surface: Color::rgba(0xFFFFFF, 0.042),
                surface_hover: Color::rgba(0xFFFFFF, 0.075),
                surface_press: Color::rgba(0xFFFFFF, 0.03),
                raised,
                line: Color::rgba(0xFFFFFF, 0.075),
                line_strong: Color::rgba(0xFFFFFF, 0.16),
                text: Color::rgb(0xF2F4F9),
                text2: Color::rgb(0xA7AFC0),
                text3: Color::rgb(0x7C8598),
                accent,
                accent2,
                on_accent,
                accent_text: readable_on(accent, raised, true),
                accent_soft: accent.with_alpha(0.16),
                accent_line: accent.with_alpha(0.45),
                success: Color::rgb(0x34D399),
                warning: Color::rgb(0xFBBF24),
                danger: Color::rgb(0xF87171),
                field: Color::rgba(0x000000, 0.24),
                scrim: Color::rgba(0x05060A, 0.62),
                shadow: Shadow { blur: 18.0, dy: 6.0, color: Color::rgba(0x000000, 0.34) },
                shadow_big: Shadow { blur: 44.0, dy: 18.0, color: Color::rgba(0x000000, 0.5) },
            }
        } else {
            let bg = Color::rgb(0xF4F5F9);
            Theme {
                dark,
                high_contrast: false,
                bg,
                bg_tint: Color::rgba(0xF6F7FB, 0.62),
                surface: Color::rgba(0xFFFFFF, 0.86),
                surface_hover: Color::rgb(0xFFFFFF),
                surface_press: Color::rgb(0xF1F3F8),
                raised: Color::rgb(0xFFFFFF),
                line: Color::rgba(0x0F172A, 0.085),
                line_strong: Color::rgba(0x0F172A, 0.2),
                text: Color::rgb(0x12151C),
                text2: Color::rgb(0x4B5468),
                text3: Color::rgb(0x646D81),
                accent,
                accent2,
                on_accent,
                accent_text: readable_on(accent, bg, false),
                accent_soft: accent.with_alpha(0.11),
                accent_line: accent.with_alpha(0.4),
                success: Color::rgb(0x0A7D55),
                warning: Color::rgb(0xA35B00),
                danger: Color::rgb(0xC92A2A),
                field: Color::rgba(0x0F172A, 0.035),
                scrim: Color::rgba(0x1B2130, 0.38),
                shadow: Shadow { blur: 16.0, dy: 4.0, color: Color::rgba(0x1B2440, 0.09) },
                shadow_big: Shadow { blur: 44.0, dy: 18.0, color: Color::rgba(0x1B2440, 0.22) },
            }
        }
    }

    /// Colors of a Windows contrast theme: solid backgrounds, strong lines, no transparency.
    pub fn contrast(
        window: Color,
        text: Color,
        button: Color,
        highlight: Color,
        highlight_text: Color,
        link: Color,
    ) -> Theme {
        let none = Shadow { blur: 0.0, dy: 0.0, color: Color::TRANSPARENT };
        Theme {
            dark: window.luminance() < 0.4,
            high_contrast: true,
            bg: window,
            bg_tint: window,
            surface: window,
            surface_hover: button,
            surface_press: button,
            raised: window,
            line: text,
            line_strong: text,
            text,
            text2: text,
            text3: text,
            accent: highlight,
            accent2: highlight,
            on_accent: highlight_text,
            accent_text: link,
            accent_soft: button,
            accent_line: highlight,
            success: text,
            warning: text,
            danger: text,
            field: window,
            scrim: window.with_alpha(0.9),
            shadow: none,
            shadow_big: none,
        }
    }

    pub fn accent_fill(&self) -> Fill {
        Fill::diagonal(self.accent, self.accent2)
    }
}

/// Lightens or darkens a color until it has enough contrast to be used for small text.
fn readable_on(c: Color, bg: Color, lighten: bool) -> Color {
    let (h, s, mut l) = c.to_hsl();
    let mut out = c;
    while out.contrast(bg) < 4.8 && l > 0.02 && l < 0.98 {
        l += if lighten { 0.02 } else { -0.02 };
        out = Color::from_hsl(h, s, l);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG AA: 4.5:1 for text, for both themes and every accent offered in the settings.
    #[test]
    fn text_has_enough_contrast() {
        for accent in [0x4F6BF6, 0x06B6D4, 0x10B981, 0x8B5CF6, 0xF43F5E, 0xD99B26, 0xF97316, 0x6366F1, 0x64748B] {
            for dark in [true, false] {
                let t = Theme::new(dark, Color::rgb(accent));
                for (name, c) in [("text", t.text), ("text2", t.text2), ("text3", t.text3), ("accent", t.accent_text)] {
                    for (place, back) in [("window", t.bg), ("card", t.surface.over(t.bg)), ("menu", t.raised)] {
                        let r = c.contrast(back);
                        assert!(r >= 4.5, "{name} on the {place}, dark={dark} accent={accent:06X}: {r:.2}");
                    }
                }
                for c in [t.success, t.warning, t.danger] {
                    for back in [t.bg, t.surface.over(t.bg), t.raised] {
                        assert!(c.contrast(back) >= 4.5, "status color dark={dark}: {:.2}", c.contrast(back));
                    }
                }
                assert!(t.on_accent.contrast(t.accent) >= 3.0);
            }
        }
    }
}
