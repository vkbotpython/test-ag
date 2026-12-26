#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    Dark,
    Light,
}

// Палитра и смешивание цветов нужны только окну GPUI.
#[cfg(feature = "gui")]
#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: u32,
    pub panel: u32,
    pub panel_2: u32,
    pub border: u32,
    pub border_missing: u32,
    pub text: u32,
    pub muted: u32,
    pub green: u32,
    pub blue: u32,
    pub yellow: u32,
    pub red: u32,
    pub input_bg: u32,
    pub pill_bg: u32,
    pub green_soft: u32,
    pub blue_soft: u32,
    pub red_soft: u32,
    pub neutral_btn: u32,
    pub dark_btn: u32,
    pub warn_btn: u32,
    pub on_accent: u32,
    pub switch_knob: u32,
    pub hover_bg: u32,
    pub card_hover: u32,
    pub donate_bg: u32,
    pub donate_border: u32,
    pub overlay: u32,
    pub shadow: u32,
}

#[cfg(feature = "gui")]
const DARK_THEME: Theme = Theme {
    bg: 0x0b0f17,
    panel: 0x121826,
    panel_2: 0x171f30,
    border: 0x263149,
    border_missing: 0x3a2430,
    text: 0xe5e7eb,
    muted: 0x94a3b8,
    green: 0x30d158,
    blue: 0x38bdf8,
    yellow: 0xfacc15,
    red: 0xf87171,
    input_bg: 0x0f1624,
    pill_bg: 0x1b2233,
    green_soft: 0x12291a,
    blue_soft: 0x102a3f,
    red_soft: 0x2b161b,
    neutral_btn: 0x334155,
    dark_btn: 0x1e293b,
    warn_btn: 0x4b3f1a,
    on_accent: 0x0b0f17,
    switch_knob: 0xf1f5f9,
    hover_bg: 0x1a2335,
    card_hover: 0x1a263b,
    donate_bg: 0x0f1f1a,
    donate_border: 0x1f5f3a,
    overlay: 0x000000cc,
    shadow: 0x000000b3,
};

#[cfg(feature = "gui")]
const LIGHT_THEME: Theme = Theme {
    bg: 0xf1f5fa,
    panel: 0xffffff,
    panel_2: 0xffffff,
    border: 0xd6dfec,
    border_missing: 0xf1c4cd,
    text: 0x0f172a,
    muted: 0x5b6b82,
    green: 0x16a34a,
    blue: 0x0284c7,
    yellow: 0xb45309,
    red: 0xdc2626,
    input_bg: 0xf8fafc,
    pill_bg: 0xeaf0f8,
    green_soft: 0xdcfce7,
    blue_soft: 0xe0f2fe,
    red_soft: 0xfee2e2,
    neutral_btn: 0xe2e8f0,
    dark_btn: 0xedf2f8,
    warn_btn: 0xfef3c7,
    on_accent: 0xffffff,
    switch_knob: 0xffffff,
    hover_bg: 0xeef3f9,
    card_hover: 0xf8fafc,
    donate_bg: 0xf0fdf4,
    donate_border: 0x86efac,
    overlay: 0x0f172a99,
    shadow: 0x0f172a33,
};

#[cfg(feature = "gui")]
impl ThemeKind {
    pub fn theme(self) -> Theme {
        match self {
            ThemeKind::Dark => DARK_THEME,
            ThemeKind::Light => LIGHT_THEME,
        }
    }
}

#[cfg(feature = "gui")]
impl ThemeKind {
    pub fn toggled(self) -> Self {
        match self {
            ThemeKind::Dark => ThemeKind::Light,
            ThemeKind::Light => ThemeKind::Dark,
        }
    }
}

/// Blend two 0xRRGGBB colors: `t = 0` gives `a`, `t = 1` gives `b`.
#[cfg(feature = "gui")]
pub fn mix_color(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |shift: u32| -> u32 {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        (ca + (cb - ca) * t).round() as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// Turns a 0xRRGGBB color plus an alpha byte into an 0xRRGGBBAA color.
#[cfg(feature = "gui")]
pub fn with_alpha(color: u32, alpha: u8) -> u32 {
    ((color & 0x00ff_ffff) << 8) | alpha as u32
}

/// Smoothly blends two themes. Works for both RGB colors (0xRRGGBB) and
/// RGBA colors (0xRRGGBBAA) because every channel is interpolated independently.
#[cfg(feature = "gui")]
pub fn lerp_theme(from: Theme, to: Theme, t: f32) -> Theme {
    let blend = |a: u32, b: u32| -> u32 {
        let channel = |shift: u32| -> u32 {
            let ca = ((a >> shift) & 0xff) as f32;
            let cb = ((b >> shift) & 0xff) as f32;
            (ca + (cb - ca) * t).round() as u32
        };
        (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
    };

    Theme {
        bg: blend(from.bg, to.bg),
        panel: blend(from.panel, to.panel),
        panel_2: blend(from.panel_2, to.panel_2),
        border: blend(from.border, to.border),
        border_missing: blend(from.border_missing, to.border_missing),
        text: blend(from.text, to.text),
        muted: blend(from.muted, to.muted),
        green: blend(from.green, to.green),
        blue: blend(from.blue, to.blue),
        yellow: blend(from.yellow, to.yellow),
        red: blend(from.red, to.red),
        input_bg: blend(from.input_bg, to.input_bg),
        pill_bg: blend(from.pill_bg, to.pill_bg),
        green_soft: blend(from.green_soft, to.green_soft),
        blue_soft: blend(from.blue_soft, to.blue_soft),
        red_soft: blend(from.red_soft, to.red_soft),
        neutral_btn: blend(from.neutral_btn, to.neutral_btn),
        dark_btn: blend(from.dark_btn, to.dark_btn),
        warn_btn: blend(from.warn_btn, to.warn_btn),
        on_accent: blend(from.on_accent, to.on_accent),
        switch_knob: blend(from.switch_knob, to.switch_knob),
        hover_bg: blend(from.hover_bg, to.hover_bg),
        card_hover: blend(from.card_hover, to.card_hover),
        donate_bg: blend(from.donate_bg, to.donate_bg),
        donate_border: blend(from.donate_border, to.donate_border),
        overlay: blend(from.overlay, to.overlay),
        shadow: blend(from.shadow, to.shadow),
    }
}
