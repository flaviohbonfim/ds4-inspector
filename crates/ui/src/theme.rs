use cpui::{Appearance, Color, Theme};

const WHITE: Color = Color::hex(0xFFFFFF);
const BLACK: Color = Color::hex(0x000000);

pub const ISLAND_MARGIN: f32 = 8.0;
pub const ISLAND_GAP: f32 = 8.0;
pub const RADIUS_CARD: f32 = 12.0;
pub const RADIUS_ROW: f32 = 7.0;
pub const RADIUS_PILL: f32 = 999.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppPalette {
    pub dark: bool,
    pub background: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub surface_inset: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_dim: Color,
    pub accent: Color,
    pub accent_fill: Color,
    pub accent_soft: Color,
    pub success: Color,
    pub success_soft: Color,
    pub warning: Color,
    pub warning_soft: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub hover: Color,
    // Iconic DualShock 4 face button colors
    pub ps_cross: Color,
    pub ps_circle: Color,
    pub ps_square: Color,
    pub ps_triangle: Color,
}

const fn mix(fg: Color, bg: Color, t: f32) -> Color {
    Color {
        r: bg.r + (fg.r - bg.r) * t,
        g: bg.g + (fg.g - bg.g) * t,
        b: bg.b + (fg.b - bg.b) * t,
        a: 1.0,
    }
}

impl AppPalette {
    pub const DARK: Self = Self {
        dark: true,
        background: Color::hex(0x0A0C10),
        surface: Color::hex(0x11151C),
        surface_elevated: Color::hex(0x181D26),
        surface_inset: Color::hex(0x0D1016),
        border: Color::hex(0x232936),
        border_strong: Color::hex(0x323B4D),
        text_primary: Color::hex(0xF3F6FC),
        text_secondary: Color::hex(0xA4AFC2),
        text_dim: Color::hex(0x6E7A90),
        accent: Color::hex(0x5CA0FF),
        accent_fill: Color::hex(0x256FE5),
        accent_soft: mix(Color::hex(0x256FE5), Color::hex(0x11151C), 0.22),
        success: Color::hex(0x4ADE80),
        success_soft: mix(Color::hex(0x22C55E), Color::hex(0x11151C), 0.18),
        warning: Color::hex(0xFBBF24),
        warning_soft: mix(Color::hex(0xF59E0B), Color::hex(0x11151C), 0.18),
        danger: Color::hex(0xF87171),
        danger_soft: mix(Color::hex(0xEF4444), Color::hex(0x11151C), 0.20),
        hover: Color::hex(0x1E2531),
        ps_cross: Color::hex(0x5E9BFF),
        ps_circle: Color::hex(0xFF6B7A),
        ps_square: Color::hex(0xD57CFF),
        ps_triangle: Color::hex(0x4CD6A2),
    };

    pub const LIGHT: Self = Self {
        dark: false,
        background: Color::hex(0xEEF2F7),
        surface: Color::hex(0xFFFFFF),
        surface_elevated: Color::hex(0xF5F7FB),
        surface_inset: Color::hex(0xE9EEF6),
        border: Color::hex(0xD8E0EC),
        border_strong: Color::hex(0xBFCBE0),
        text_primary: Color::hex(0x121826),
        text_secondary: Color::hex(0x516079),
        text_dim: Color::hex(0x7B889E),
        accent: Color::hex(0x1F63D6),
        accent_fill: Color::hex(0x256FE5),
        accent_soft: mix(Color::hex(0x256FE5), Color::hex(0xFFFFFF), 0.12),
        success: Color::hex(0x16A34A),
        success_soft: mix(Color::hex(0x22C55E), Color::hex(0xFFFFFF), 0.14),
        warning: Color::hex(0xD97706),
        warning_soft: mix(Color::hex(0xF59E0B), Color::hex(0xFFFFFF), 0.15),
        danger: Color::hex(0xDC2626),
        danger_soft: mix(Color::hex(0xEF4444), Color::hex(0xFFFFFF), 0.13),
        hover: Color::hex(0xEFF3F9),
        ps_cross: Color::hex(0x2563EB),
        ps_circle: Color::hex(0xE11D48),
        ps_square: Color::hex(0xA855F7),
        ps_triangle: Color::hex(0x059669),
    };

    pub fn for_dark(dark: bool) -> &'static Self {
        if dark { &Self::DARK } else { &Self::LIGHT }
    }

    pub fn to_cpui_theme(&self) -> Theme {
        let base = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let ink = if self.dark { WHITE } else { BLACK };

        Theme {
            background: self.background,
            foreground: self.text_primary,
            surface: self.surface_elevated,
            muted: self.hover,
            muted_foreground: self.text_secondary,
            border: self.border,
            border_strong: self.border_strong,
            accent: self.accent_fill,
            accent_hover: mix(ink, self.accent_fill, if self.dark { 0.12 } else { 0.08 }),
            accent_active: mix(BLACK, self.accent_fill, 0.14),
            accent_foreground: WHITE,
            secondary: self.surface_inset,
            secondary_foreground: self.text_primary,
            danger: self.danger,
            danger_hover: mix(ink, self.danger, 0.1),
            danger_active: mix(BLACK, self.danger, 0.12),
            danger_foreground: WHITE,
            success: self.success,
            success_foreground: if self.dark { self.background } else { WHITE },
            warning: self.warning,
            warning_foreground: if self.dark { self.background } else { WHITE },
            ring: self.accent.alpha(0.36),
            shadow: BLACK.alpha(if self.dark { 0.45 } else { 0.12 }),
            scrim: BLACK.alpha(if self.dark { 0.36 } else { 0.08 }),
            tooltip: self.surface_elevated,
            tooltip_foreground: self.text_primary,
            selection: self.accent_soft,
            radius_sm: 5.0,
            radius: RADIUS_ROW,
            radius_lg: RADIUS_CARD,
            ..base
        }
        .with_font_size(13.0)
    }
}

pub fn build_themes() -> (Theme, Theme) {
    (
        AppPalette::LIGHT.to_cpui_theme(),
        AppPalette::DARK.to_cpui_theme(),
    )
}

pub fn appearance_for_dark(dark: bool) -> Appearance {
    if dark {
        Appearance::Dark
    } else {
        Appearance::Light
    }
}
