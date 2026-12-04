//! Design tokens: every color and size the components use. No component
//! writes a color or a spacing by hand, so light and dark themes are only a
//! change of values here.

use apifast_domain::Method;
use eframe::egui::{self, Color32, CornerRadius, Stroke, Theme, ThemePreference};

/// Spacing, in points.
pub mod space {
    /// Between tightly related items.
    pub const XS: f32 = 2.0;
    /// Inside small controls.
    pub const S: f32 = 4.0;
    /// Between controls.
    pub const M: f32 = 8.0;
    /// Between groups.
    pub const L: f32 = 12.0;
    /// Around panels.
    pub const XL: f32 = 16.0;
}

/// Sizes of code, in points: the settings choose it, whatever the style.
pub mod text {
    /// Code, by default.
    pub const CODE: f32 = 12.0;
    /// Smallest and largest size of code.
    pub const CODE_RANGE: (f32, f32) = (9.0, 24.0);
}

/// Opacity of a badge's background tint, made of its own color.
pub const BADGE_TINT: f32 = 0.14;

/// Width of a method badge, so request names line up in lists.
pub const METHOD_BADGE_WIDTH: f32 = 52.0;

/// Colors of one theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Window background.
    pub background: Color32,
    /// Panels and inputs.
    pub surface: Color32,
    /// Borders and separators.
    pub border: Color32,
    /// Main text.
    pub text: Color32,
    /// Secondary text.
    pub text_muted: Color32,
    /// Focus, selection and primary actions.
    pub accent: Color32,
    /// `GET`
    pub get: Color32,
    /// `POST`
    pub post: Color32,
    /// `PUT`
    pub put: Color32,
    /// `PATCH`
    pub patch: Color32,
    /// `DELETE`
    pub delete: Color32,
    /// Other methods.
    pub other_method: Color32,
    /// 2xx
    pub success: Color32,
    /// 1xx and 3xx
    pub info: Color32,
    /// 4xx
    pub warning: Color32,
    /// 5xx and errors
    pub danger: Color32,
    /// A `{{variable}}` that is defined, drawn on a tint of itself.
    pub variable: Color32,
    /// A `{{variable}}` that is not defined, underlined.
    pub variable_missing: Color32,
    /// A tag whose value is made when sending: `{{$random}}`, `{{?Ask}}`,
    /// `{{process.env.X}}` and functions.
    pub variable_generated: Color32,
    /// Code: JSON keys, XML attribute names and SPARQL variables.
    pub syntax_key: Color32,
    /// Code: strings and attribute values.
    pub syntax_string: Color32,
    /// Code: numbers.
    pub syntax_number: Color32,
    /// Code: `true`, `false`, `null`, XML tag names and SPARQL keywords.
    pub syntax_keyword: Color32,
    /// Buttons' fill; `None`, egui's.
    pub button: Option<Color32>,
    /// Buttons' fill under the pointer; `None`, egui's.
    pub button_hover: Option<Color32>,
    /// Text fields' fill; `None`, `surface`.
    pub input: Option<Color32>,
    /// The frame of text fields and buttons; `None`, `border`.
    pub input_border: Option<Color32>,
    /// The frame of the focused text field; `None`, the accent.
    pub focus: Option<Color32>,
    /// Placeholders and other faint text; `None`, the text, faded.
    pub placeholder: Option<Color32>,
    /// What is selected: tree rows, chosen chips, selected text; `None`,
    /// a tint of the accent.
    pub selection: Option<Color32>,
    /// The bars around the content (sidebar, top and status bars); `None`,
    /// the background. Always `background` or `surface`, which the text
    /// colors are checked on.
    pub sidebar: Option<Color32>,
}

/// The shapes and type of a style, the same in both themes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Badges and chips.
    pub radius_small: u8,
    /// Buttons, inputs and panels.
    pub radius_medium: u8,
    /// Windows, menus and popups.
    pub radius_large: u8,
    /// Badges and secondary labels, in points.
    pub text_small: f32,
    /// Body text and buttons, in points.
    pub text_body: f32,
    /// Headings, in points.
    pub text_heading: f32,
    /// The height of buttons, text fields and lists' rows with the normal
    /// density.
    pub control_height: f32,
    /// The font of the interface (not of code).
    pub font: UiFont,
}

/// The font the interface is written with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiFont {
    /// egui's own.
    Default,
    /// [Inter](https://rsms.me/inter/), included (SIL Open Font License).
    Inter,
}

/// Inter, under the SIL Open Font License 1.1 (`assets/fonts`).
const INTER: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");

/// The name Inter is installed under.
const INTER_FONT: &str = "apifast-inter";

/// The light theme of the original style.
pub const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xf7, 0xf7, 0xf8),
    surface: Color32::from_rgb(0xff, 0xff, 0xff),
    border: Color32::from_rgb(0xd9, 0xdb, 0xe0),
    text: Color32::from_rgb(0x1f, 0x23, 0x28),
    text_muted: Color32::from_rgb(0x5c, 0x63, 0x6e),
    accent: Color32::from_rgb(0x1b, 0x55, 0xb3),
    get: Color32::from_rgb(0x15, 0x69, 0x2b),
    post: Color32::from_rgb(0x8a, 0x51, 0x00),
    put: Color32::from_rgb(0x1b, 0x55, 0xb3),
    patch: Color32::from_rgb(0x7a, 0x3e, 0xc0),
    delete: Color32::from_rgb(0xa8, 0x24, 0x24),
    other_method: Color32::from_rgb(0x4d, 0x56, 0x63),
    success: Color32::from_rgb(0x15, 0x69, 0x2b),
    info: Color32::from_rgb(0x1b, 0x55, 0xb3),
    warning: Color32::from_rgb(0x8a, 0x51, 0x00),
    danger: Color32::from_rgb(0xa8, 0x24, 0x24),
    variable: Color32::from_rgb(0x0b, 0x6e, 0x74),
    variable_missing: Color32::from_rgb(0xa8, 0x24, 0x24),
    variable_generated: Color32::from_rgb(0x7a, 0x3e, 0xc0),
    syntax_key: Color32::from_rgb(0x1b, 0x55, 0xb3),
    syntax_string: Color32::from_rgb(0x15, 0x69, 0x2b),
    syntax_number: Color32::from_rgb(0x8a, 0x51, 0x00),
    syntax_keyword: Color32::from_rgb(0x9b, 0x2c, 0x6b),
    button: None,
    button_hover: None,
    input: None,
    input_border: None,
    focus: None,
    placeholder: None,
    selection: None,
    sidebar: None,
};

/// The dark theme of the original style.
pub const DARK: Palette = Palette {
    background: Color32::from_rgb(0x16, 0x18, 0x1c),
    surface: Color32::from_rgb(0x1f, 0x22, 0x27),
    border: Color32::from_rgb(0x33, 0x37, 0x3e),
    text: Color32::from_rgb(0xe6, 0xe8, 0xeb),
    text_muted: Color32::from_rgb(0x9a, 0xa1, 0xac),
    accent: Color32::from_rgb(0x6c, 0xa6, 0xff),
    get: Color32::from_rgb(0x5f, 0xd0, 0x7e),
    post: Color32::from_rgb(0xf2, 0xb5, 0x4a),
    put: Color32::from_rgb(0x6c, 0xa6, 0xff),
    patch: Color32::from_rgb(0xc3, 0x9b, 0xff),
    delete: Color32::from_rgb(0xff, 0x7b, 0x72),
    other_method: Color32::from_rgb(0xa8, 0xb0, 0xbb),
    success: Color32::from_rgb(0x5f, 0xd0, 0x7e),
    info: Color32::from_rgb(0x6c, 0xa6, 0xff),
    warning: Color32::from_rgb(0xf2, 0xb5, 0x4a),
    danger: Color32::from_rgb(0xff, 0x7b, 0x72),
    variable: Color32::from_rgb(0x5c, 0xcf, 0xd4),
    variable_missing: Color32::from_rgb(0xff, 0x7b, 0x72),
    variable_generated: Color32::from_rgb(0xc3, 0x9b, 0xff),
    syntax_key: Color32::from_rgb(0x6c, 0xa6, 0xff),
    syntax_string: Color32::from_rgb(0x8f, 0xd1, 0x9e),
    syntax_number: Color32::from_rgb(0xf2, 0xb5, 0x4a),
    syntax_keyword: Color32::from_rgb(0xff, 0x8f, 0xc8),
    button: None,
    button_hover: None,
    input: None,
    input_border: None,
    focus: None,
    placeholder: None,
    selection: None,
    sidebar: None,
};

/// A family of looks: palettes for both themes, shapes and type.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Style {
    /// apifast's own, the default.
    #[default]
    Original,
    /// Warm, flat and dark gray, with an amber accent: after Bruno.
    Amber,
    /// Neutral grays, Inter and an orange accent: after Postman.
    Ember,
}

impl Style {
    /// Every style, in the order the settings show them.
    pub const ALL: [Self; 3] = [Self::Original, Self::Amber, Self::Ember];

    /// How `settings.yml` writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Amber => "amber",
            Self::Ember => "ember",
        }
    }

    /// The style `settings.yml` writes as `text`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == text)
    }

    /// Its shapes and type.
    pub fn shape(self) -> &'static Shape {
        match self {
            Self::Original => &ORIGINAL_SHAPE,
            Self::Amber => &AMBER_SHAPE,
            Self::Ember => &EMBER_SHAPE,
        }
    }

    /// Its palette for `theme` with `accent`.
    pub fn palette(self, accent: Accent, theme: Theme) -> &'static Palette {
        let palettes = match self {
            Self::Original => &ORIGINAL_PALETTES,
            Self::Amber => &AMBER_PALETTES,
            Self::Ember => &EMBER_PALETTES,
        };
        let (light, dark) = &palettes[accent as usize];
        match theme {
            Theme::Light => light,
            Theme::Dark => dark,
        }
    }
}

/// The color of focus, selection and primary actions, as the settings
/// choose it. Each has a light and a dark tone that reach WCAG AA in every
/// style.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Accent {
    /// The style's own: the default.
    #[default]
    Style,
    /// Blue: the original style's own.
    Blue,
    /// Green.
    Green,
    /// Teal.
    Teal,
    /// Purple.
    Purple,
    /// Pink.
    Pink,
    /// Orange.
    Orange,
}

impl Accent {
    /// Every accent, in the order the settings show them.
    pub const ALL: [Self; 7] = [
        Self::Style,
        Self::Blue,
        Self::Green,
        Self::Teal,
        Self::Purple,
        Self::Pink,
        Self::Orange,
    ];

    /// How `settings.yml` writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Style => "style",
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Teal => "teal",
            Self::Purple => "purple",
            Self::Pink => "pink",
            Self::Orange => "orange",
        }
    }

    /// The accent `settings.yml` writes as `text`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.as_str() == text)
    }
}

/// `base` with `accent` as its accent.
const fn with_accent(base: Palette, accent: Color32) -> Palette {
    Palette { accent, ..base }
}

/// The palettes of a style for each accent, in the order of
/// [`Accent::ALL`]: its own, then `light` and `dark`'s blue, green, teal,
/// purple, pink and orange.
const fn accents(
    light: Palette,
    dark: Palette,
    light_accents: [Color32; 6],
    dark_accents: [Color32; 6],
) -> [(Palette, Palette); 7] {
    let [lb, lg, lt, lp, lk, lo] = light_accents;
    let [db, dg, dt, dp, dk, d_o] = dark_accents;
    [
        (light, dark),
        (with_accent(light, lb), with_accent(dark, db)),
        (with_accent(light, lg), with_accent(dark, dg)),
        (with_accent(light, lt), with_accent(dark, dt)),
        (with_accent(light, lp), with_accent(dark, dp)),
        (with_accent(light, lk), with_accent(dark, dk)),
        (with_accent(light, lo), with_accent(dark, d_o)),
    ]
}

/// The original style's accents: colors of its palettes, which already
/// reach WCAG AA.
static ORIGINAL_PALETTES: [(Palette, Palette); 7] = accents(
    LIGHT,
    DARK,
    [
        LIGHT.accent,
        LIGHT.get,
        LIGHT.variable,
        LIGHT.patch,
        LIGHT.syntax_keyword,
        LIGHT.post,
    ],
    [
        DARK.accent,
        DARK.get,
        DARK.variable,
        DARK.patch,
        DARK.syntax_keyword,
        DARK.post,
    ],
);

static AMBER_PALETTES: [(Palette, Palette); 7] = accents(
    AMBER_LIGHT,
    AMBER_DARK,
    AMBER_LIGHT_ACCENTS,
    AMBER_DARK_ACCENTS,
);

static EMBER_PALETTES: [(Palette, Palette); 7] = accents(
    EMBER_LIGHT,
    EMBER_DARK,
    EMBER_LIGHT_ACCENTS,
    EMBER_DARK_ACCENTS,
);

/// The original style's shapes and type.
const ORIGINAL_SHAPE: Shape = Shape {
    radius_small: 4,
    radius_medium: 6,
    radius_large: 10,
    text_small: 11.0,
    text_body: 13.0,
    text_heading: 17.0,
    control_height: 26.0,
    font: UiFont::Default,
};

/// Bruno's sizes: 13 px text, 4 and 6 px corners, taller fields (its URL
/// bar is 34 px, the comfortable density here).
const AMBER_SHAPE: Shape = Shape {
    radius_small: 4,
    radius_medium: 6,
    radius_large: 8,
    text_small: 11.0,
    text_body: 13.0,
    text_heading: 16.0,
    control_height: 30.0,
    font: UiFont::Inter,
};

/// Postman's sizes (Aether's tokens): 12 px text, 4 and 6 px corners.
const EMBER_SHAPE: Shape = Shape {
    radius_small: 4,
    radius_medium: 6,
    radius_large: 8,
    text_small: 11.0,
    text_body: 12.0,
    text_heading: 15.0,
    control_height: 28.0,
    font: UiFont::Inter,
};

// The palettes of the styles after other clients: their own colors (Bruno's
// themes, Postman's Aether tokens), with the lightness of each text color
// moved just enough to reach WCAG AA, as the tests below check.

/// The dark theme of [`Style::Amber`], from Bruno's dark theme.
const AMBER_DARK: Palette = Palette {
    background: Color32::from_rgb(0x1a, 0x1a, 0x1a),
    surface: Color32::from_rgb(0x22, 0x22, 0x24),
    border: Color32::from_rgb(0x33, 0x33, 0x33),
    text: Color32::from_rgb(0xcc, 0xcc, 0xcc),
    text_muted: Color32::from_rgb(0xaa, 0xaa, 0xaa),
    accent: Color32::from_rgb(0xe4, 0xae, 0x49),
    get: Color32::from_rgb(0x73, 0xe8, 0x9a),
    post: Color32::from_rgb(0x79, 0xc8, 0xf6),
    put: Color32::from_rgb(0xf6, 0xab, 0x79),
    patch: Color32::from_rgb(0xf6, 0xab, 0x79),
    delete: Color32::from_rgb(0xe0, 0x65, 0x52),
    other_method: Color32::from_rgb(0x52, 0xe0, 0xc9),
    success: Color32::from_rgb(0x73, 0xe8, 0x9a),
    info: Color32::from_rgb(0x8b, 0xc2, 0xf9),
    warning: Color32::from_rgb(0xf6, 0xab, 0x79),
    danger: Color32::from_rgb(0xe6, 0x80, 0x70), // from #da462f
    variable: Color32::from_rgb(0x73, 0xe8, 0x9a),
    variable_missing: Color32::from_rgb(0xe0, 0x65, 0x52), // from #da462f
    variable_generated: Color32::from_rgb(0xd6, 0x91, 0xed),
    syntax_key: Color32::from_rgb(0x8b, 0xc2, 0xf9),
    syntax_string: Color32::from_rgb(0xe6, 0xbf, 0x89),
    syntax_number: Color32::from_rgb(0xe4, 0x96, 0xdd),
    syntax_keyword: Color32::from_rgb(0xf3, 0x81, 0x72),
    button: Some(Color32::from_rgb(0x26, 0x26, 0x28)),
    button_hover: Some(Color32::from_rgb(0x30, 0x30, 0x33)),
    input: Some(Color32::from_rgb(0x1a, 0x1a, 0x1a)),
    input_border: Some(Color32::from_rgb(0x33, 0x33, 0x33)),
    focus: Some(Color32::from_rgb(0xbc, 0x90, 0x40)),
    placeholder: Some(Color32::from_rgb(0x70, 0x70, 0x70)),
    selection: Some(Color32::from_rgb(0x26, 0x29, 0x2b)),
    sidebar: None,
};
/// The other accents of `AMBER_DARK`: blue, green, teal, purple, pink and orange.
const AMBER_DARK_ACCENTS: [Color32; 6] = [
    Color32::from_rgb(0x8b, 0xc2, 0xf9), // blue
    Color32::from_rgb(0x73, 0xe8, 0x9a), // green
    Color32::from_rgb(0x52, 0xe0, 0xc9), // teal
    Color32::from_rgb(0xb9, 0x9d, 0xf1), // purple
    Color32::from_rgb(0xe4, 0x96, 0xdd), // pink
    Color32::from_rgb(0xf6, 0xab, 0x79), // orange
];

/// The light theme of [`Style::Amber`], from Bruno's light theme.
const AMBER_LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xff, 0xff, 0xff),
    surface: Color32::from_rgb(0xf8, 0xf8, 0xf8),
    border: Color32::from_rgb(0xe5, 0xe5, 0xe5),
    text: Color32::from_rgb(0x34, 0x34, 0x34),
    text_muted: Color32::from_rgb(0x66, 0x66, 0x66),
    accent: Color32::from_rgb(0x95, 0x5a, 0x10), // from #d37f17
    get: Color32::from_rgb(0x2a, 0x7f, 0x4d),    // from #2e8a54
    post: Color32::from_rgb(0x8d, 0x43, 0xb1),
    put: Color32::from_rgb(0xa0, 0x63, 0x0d), // from #c67a10
    patch: Color32::from_rgb(0x8d, 0x43, 0xb1),
    delete: Color32::from_rgb(0xc4, 0x45, 0x31), // from #ce4f3b
    other_method: Color32::from_rgb(0x29, 0x7b, 0x78), // from #2e8a87
    success: Color32::from_rgb(0x26, 0x71, 0x45), // from #2e8a54
    info: Color32::from_rgb(0x31, 0x64, 0xa8),   // from #346ab2
    warning: Color32::from_rgb(0x8d, 0x57, 0x0b), // from #c67a10
    danger: Color32::from_rgb(0xad, 0x3d, 0x2b), // from #ce4f3b
    variable: Color32::from_rgb(0x26, 0x71, 0x45), // from #2e8a54
    variable_missing: Color32::from_rgb(0xc4, 0x45, 0x31), // from #ce4f3b
    variable_generated: Color32::from_rgb(0x8d, 0x43, 0xb1),
    syntax_key: Color32::from_rgb(0x34, 0x6a, 0xb2),
    syntax_string: Color32::from_rgb(0x96, 0x5d, 0x2c),
    syntax_number: Color32::from_rgb(0xb8, 0x3d, 0x7e),
    syntax_keyword: Color32::from_rgb(0xb9, 0x46, 0x55),
    button: Some(Color32::from_rgb(0xf8, 0xf8, 0xf8)),
    button_hover: Some(Color32::from_rgb(0xef, 0xef, 0xef)),
    input: Some(Color32::from_rgb(0xff, 0xff, 0xff)),
    input_border: Some(Color32::from_rgb(0xe5, 0xe5, 0xe5)),
    focus: None,
    placeholder: Some(Color32::from_rgb(0x9b, 0x9b, 0x9b)),
    selection: Some(Color32::from_rgb(0xea, 0xea, 0xea)),
    sidebar: Some(Color32::from_rgb(0xf8, 0xf8, 0xf8)),
};
/// The other accents of `AMBER_LIGHT`: blue, green, teal, purple, pink and orange.
const AMBER_LIGHT_ACCENTS: [Color32; 6] = [
    Color32::from_rgb(0x33, 0x69, 0xb0), // blue
    Color32::from_rgb(0x27, 0x75, 0x47), // green
    Color32::from_rgb(0x26, 0x73, 0x71), // teal
    Color32::from_rgb(0x6a, 0x4a, 0xb5), // purple
    Color32::from_rgb(0xb0, 0x3a, 0x79), // pink
    Color32::from_rgb(0x94, 0x5b, 0x0c), // orange
];

/// The dark theme of [`Style::Ember`], from Postman's dark theme.
const EMBER_DARK: Palette = Palette {
    background: Color32::from_rgb(0x21, 0x21, 0x21),
    surface: Color32::from_rgb(0x26, 0x26, 0x26),
    border: Color32::from_rgb(0x3b, 0x3b, 0x3b),
    text: Color32::from_rgb(0xff, 0xff, 0xff),
    text_muted: Color32::from_rgb(0xa6, 0xa6, 0xa6),
    accent: Color32::from_rgb(0xff, 0x91, 0x68),
    get: Color32::from_rgb(0x6b, 0xdd, 0x9a),
    post: Color32::from_rgb(0xff, 0xe4, 0x7e),
    put: Color32::from_rgb(0x74, 0xae, 0xf6),
    patch: Color32::from_rgb(0xc0, 0xa8, 0xe1),
    delete: Color32::from_rgb(0xf7, 0x9a, 0x8e),
    other_method: Color32::from_rgb(0xf1, 0x5e, 0xb0),
    success: Color32::from_rgb(0x9d, 0xde, 0xb9),
    info: Color32::from_rgb(0x9f, 0xc0, 0xfa),
    warning: Color32::from_rgb(0xff, 0xe0, 0x83),
    danger: Color32::from_rgb(0xf9, 0xa9, 0x9a),
    variable: Color32::from_rgb(0xff, 0x91, 0x68),
    variable_missing: Color32::from_rgb(0xf9, 0xa9, 0x9a),
    variable_generated: Color32::from_rgb(0xc0, 0xa8, 0xe1),
    syntax_key: Color32::from_rgb(0x74, 0xae, 0xf6),
    syntax_string: Color32::from_rgb(0x6b, 0xdd, 0x9a),
    syntax_number: Color32::from_rgb(0xff, 0xe4, 0x7e),
    syntax_keyword: Color32::from_rgb(0xf1, 0x5e, 0xb0),
    button: Some(Color32::from_rgb(0x3b, 0x3b, 0x3b)),
    button_hover: Some(Color32::from_rgb(0x47, 0x47, 0x47)),
    input: Some(Color32::from_rgb(0x21, 0x21, 0x21)),
    input_border: Some(Color32::from_rgb(0x52, 0x52, 0x52)),
    focus: None,
    placeholder: Some(Color32::from_rgb(0x6b, 0x6b, 0x6b)),
    selection: Some(Color32::from_rgb(0x30, 0x30, 0x30)),
    sidebar: None,
};
/// The other accents of `EMBER_DARK`: blue, green, teal, purple, pink and orange.
const EMBER_DARK_ACCENTS: [Color32; 6] = [
    Color32::from_rgb(0x6f, 0xa0, 0xf4), // blue
    Color32::from_rgb(0x6b, 0xdd, 0x9a), // green
    Color32::from_rgb(0x5f, 0xd3, 0xc8), // teal
    Color32::from_rgb(0xc0, 0xa8, 0xe1), // purple
    Color32::from_rgb(0xf2, 0x67, 0xb5), // pink
    Color32::from_rgb(0xff, 0xb2, 0x94), // orange
];

/// The light theme of [`Style::Ember`], from Postman's light theme.
const EMBER_LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xff, 0xff, 0xff),
    surface: Color32::from_rgb(0xf9, 0xf9, 0xf9),
    border: Color32::from_rgb(0xe6, 0xe6, 0xe6),
    text: Color32::from_rgb(0x21, 0x21, 0x21),
    text_muted: Color32::from_rgb(0x6b, 0x6b, 0x6b),
    accent: Color32::from_rgb(0xc1, 0x3a, 0x09), // from #d03e0a
    get: Color32::from_rgb(0x00, 0x7f, 0x31),
    post: Color32::from_rgb(0x94, 0x68, 0x03), // from #ad7a03
    put: Color32::from_rgb(0x00, 0x53, 0xb8),
    patch: Color32::from_rgb(0x62, 0x34, 0x97),
    delete: Color32::from_rgb(0x8e, 0x1a, 0x10),
    other_method: Color32::from_rgb(0xa6, 0x14, 0x68),
    success: Color32::from_rgb(0x21, 0x72, 0x45), // from #247e4c
    info: Color32::from_rgb(0x25, 0x52, 0xaa),
    warning: Color32::from_rgb(0x7f, 0x5e, 0x0e), // from #a87d13
    danger: Color32::from_rgb(0x9f, 0x2f, 0x22),
    variable: Color32::from_rgb(0xb5, 0x36, 0x09), // from #d03e0a
    variable_missing: Color32::from_rgb(0x9f, 0x2f, 0x22),
    variable_generated: Color32::from_rgb(0x62, 0x34, 0x97),
    syntax_key: Color32::from_rgb(0x00, 0x53, 0xb8),
    syntax_string: Color32::from_rgb(0x00, 0x7f, 0x31),
    syntax_number: Color32::from_rgb(0x94, 0x68, 0x03), // from #ad7a03
    syntax_keyword: Color32::from_rgb(0xa6, 0x14, 0x68),
    button: Some(Color32::from_rgb(0xf2, 0xf2, 0xf2)),
    button_hover: Some(Color32::from_rgb(0xe6, 0xe6, 0xe6)),
    input: Some(Color32::from_rgb(0xff, 0xff, 0xff)),
    input_border: Some(Color32::from_rgb(0xc0, 0xc0, 0xc0)),
    focus: None,
    placeholder: Some(Color32::from_rgb(0xa6, 0xa6, 0xa6)),
    selection: Some(Color32::from_rgb(0xed, 0xed, 0xed)),
    sidebar: Some(Color32::from_rgb(0xf9, 0xf9, 0xf9)),
};
/// The other accents of `EMBER_LIGHT`: blue, green, teal, purple, pink and orange.
const EMBER_LIGHT_ACCENTS: [Color32; 6] = [
    Color32::from_rgb(0x2f, 0x66, 0xca), // blue
    Color32::from_rgb(0x00, 0x7a, 0x2f), // green
    Color32::from_rgb(0x0a, 0x75, 0x6e), // teal
    Color32::from_rgb(0x62, 0x34, 0x97), // purple
    Color32::from_rgb(0xa6, 0x14, 0x68), // pink
    Color32::from_rgb(0xa3, 0x55, 0x03), // orange
];

/// Where the context keeps the style [`apply_style`] last used.
fn style_id() -> egui::Id {
    egui::Id::unique("apifast-style")
}

/// The style the interface is drawn with: the one [`apply_style`] last
/// used.
pub fn style(ctx: &egui::Context) -> Style {
    ctx.data(|data| data.get_temp(style_id()))
        .unwrap_or_default()
}

/// The shapes and type the interface is drawn with.
pub fn shape(ctx: &egui::Context) -> &'static Shape {
    style(ctx).shape()
}

/// The palette for the theme `ui` is drawn with, its style and its accent:
/// the one whose accent is the visuals' link color, which [`visuals`] sets
/// to it.
pub fn palette(ui: &egui::Ui) -> &'static Palette {
    let visuals = ui.visuals();
    let theme = if visuals.dark_mode {
        Theme::Dark
    } else {
        Theme::Light
    };
    let style = style(ui.ctx());
    Accent::ALL
        .into_iter()
        .map(|accent| style.palette(accent, theme))
        .find(|p| p.accent == visuals.hyperlink_color)
        .unwrap_or_else(|| style.palette(Accent::Style, theme))
}

/// How much room there is between and inside controls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Density {
    /// Less room: more fits on screen.
    Compact,
    /// The default.
    #[default]
    Normal,
    /// More room: easier to aim at.
    Comfortable,
}

impl Density {
    /// Every density, in the order the settings show them.
    pub const ALL: [Self; 3] = [Self::Compact, Self::Normal, Self::Comfortable];

    /// How `settings.yml` writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Normal => "normal",
            Self::Comfortable => "comfortable",
        }
    }

    /// The density `settings.yml` writes as `text`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.as_str() == text)
    }

    /// Spacing between items and padding inside buttons.
    pub fn spacing(self) -> (egui::Vec2, egui::Vec2) {
        match self {
            Self::Compact => (egui::vec2(space::S, space::XS), egui::vec2(space::S, 1.0)),
            Self::Normal => (
                egui::vec2(space::M, space::S),
                egui::vec2(space::M, space::S),
            ),
            Self::Comfortable => (
                egui::vec2(space::L, space::M),
                egui::vec2(space::L, space::M),
            ),
        }
    }

    /// The height of buttons, text fields and lists' rows, from `normal`,
    /// the style's: what is easy to aim at and to read in a field.
    pub fn control_height(self, normal: f32) -> f32 {
        match self {
            Self::Compact => normal - 4.0,
            Self::Normal => normal,
            Self::Comfortable => normal + 4.0,
        }
    }
}

/// How the interface looks, beyond the theme: what [`apply_style`] sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The palettes, shapes and type.
    pub style: Style,
    /// The accent color.
    pub accent: Accent,
    /// The room between and inside controls.
    pub density: Density,
    /// The size of code, in points.
    pub code_size: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            style: Style::default(),
            accent: Accent::default(),
            density: Density::default(),
            code_size: text::CODE,
        }
    }
}

/// A color written as `#rrggbb`, such as an environment's.
pub fn parse_color(color: &str) -> Option<Color32> {
    let hex = color.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
    Some(Color32::from_rgb(channel(0)?, channel(2)?, channel(4)?))
}

/// The color of text on the accent, as on a primary button: white on the
/// dark accents of the light theme, the background on the light accents of
/// the dark one.
pub fn on_accent(palette: &Palette) -> Color32 {
    if lightness(palette.accent) > lightness(palette.background) {
        palette.background
    } else {
        Color32::WHITE
    }
}

/// How light a color is, roughly: enough to tell a light one from a dark
/// one.
fn lightness(c: Color32) -> u32 {
    299 * u32::from(c.r()) + 587 * u32::from(c.g()) + 114 * u32::from(c.b())
}

/// Color of a method badge.
pub fn method_color(palette: &Palette, method: &Method) -> Color32 {
    match method {
        Method::Get => palette.get,
        Method::Post => palette.post,
        Method::Put => palette.put,
        Method::Patch => palette.patch,
        Method::Delete => palette.delete,
        _ => palette.other_method,
    }
}

/// Color of a status code, by class.
pub fn status_color(palette: &Palette, status: u16) -> Color32 {
    match status {
        200..=299 => palette.success,
        400..=499 => palette.warning,
        500..=599 => palette.danger,
        _ => palette.info,
    }
}

/// egui visuals built from `style`'s palette with `accent`.
pub fn visuals(theme: Theme, style: Style, accent: Accent) -> egui::Visuals {
    let p = style.palette(accent, theme);
    let shape = style.shape();
    let mut visuals = match theme {
        Theme::Dark => egui::Visuals::dark(),
        Theme::Light => egui::Visuals::light(),
    };
    visuals.panel_fill = p.background;
    // Windows take the background, so the fields in them (on `surface`)
    // stand out; with both on `surface` they vanish in the light theme.
    visuals.window_fill = p.background;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.extreme_bg_color = p.surface;
    visuals.override_text_color = Some(p.text);
    visuals.hyperlink_color = p.accent;
    visuals.selection.bg_fill = p.selection.unwrap_or_else(|| p.accent.gamma_multiply(0.35));
    visuals.selection.stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    // Text fields draw their frame with this stroke: without it, an empty
    // field cannot be seen.
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.input_border.unwrap_or(p.border));
    if let Some(fill) = p.button {
        visuals.widgets.inactive.weak_bg_fill = fill;
        visuals.widgets.inactive.bg_fill = fill;
    }
    if let Some(fill) = p.button_hover {
        visuals.widgets.hovered.weak_bg_fill = fill;
        visuals.widgets.hovered.bg_fill = fill;
    }
    if let Some(fill) = p.input {
        visuals.text_edit_bg_color = Some(fill);
    }
    if let Some(focus) = p.focus {
        // egui frames the focused text field with the selection's stroke.
        visuals.selection.stroke = Stroke::new(1.0, focus);
    }
    if let Some(placeholder) = p.placeholder {
        visuals.weak_text_color = Some(placeholder);
    }
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(shape.radius_medium);
    }
    // Windows, menus and popups: rounder than what is inside them.
    visuals.window_corner_radius = CornerRadius::same(shape.radius_large);
    visuals.menu_corner_radius = CornerRadius::same(shape.radius_large);
    visuals
}

/// Why a code font could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontProblem {
    /// The file could not be read, with the system's reason.
    Unreadable(String),
    /// The file is not a TTF or OTF font.
    NotAFont,
}

/// The name the code font is installed under.
const CODE_FONT: &str = "apifast-code";

/// Whether `bytes` start as a TrueType or OpenType font (or a collection).
pub fn is_font(bytes: &[u8]) -> bool {
    matches!(
        bytes.get(..4),
        Some([0, 1, 0, 0] | b"true" | b"OTTO" | b"ttcf")
    )
}

/// Writes the interface with `style`'s font, and code with the font in
/// `file`, before the included one (which stays for the characters it
/// lacks); with an empty `file`, with the included one only. On a problem
/// with `file`, nothing changes.
///
/// # Errors
///
/// If `file` cannot be read, or is not a font.
pub fn fonts(ctx: &egui::Context, style: Style, file: &str) -> Result<(), FontProblem> {
    let mut fonts = egui::FontDefinitions::default();
    if style.shape().font == UiFont::Inter {
        fonts.font_data.insert(
            INTER_FONT.to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(INTER)),
        );
        if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            proportional.insert(0, INTER_FONT.to_owned());
        }
    }
    let file = file.trim();
    if !file.is_empty() {
        let bytes = std::fs::read(file).map_err(|e| FontProblem::Unreadable(e.to_string()))?;
        if !is_font(&bytes) {
            return Err(FontProblem::NotAFont);
        }
        fonts.font_data.insert(
            CODE_FONT.to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        if let Some(monospace) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            monospace.insert(0, CODE_FONT.to_owned());
        }
    }
    ctx.set_fonts(fonts);
    Ok(())
}

/// Which theme the user wants.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    /// The one the system uses.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl ThemeChoice {
    /// As egui takes it.
    pub fn preference(self) -> ThemePreference {
        match self {
            Self::System => ThemePreference::System,
            Self::Light => ThemePreference::Light,
            Self::Dark => ThemePreference::Dark,
        }
    }
}

/// The frame of a field inside a table's cell: none, only room around the
/// text; the table's lines frame the cell.
pub fn cell_frame() -> egui::Frame {
    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 3))
}

/// Uses `choice` from the next frame on.
pub fn apply(ctx: &egui::Context, choice: ThemeChoice) {
    ctx.set_theme(choice.preference());
}

/// Installs both themes and follows the system's choice.
pub fn install(ctx: &egui::Context) {
    apply_style(ctx, Look::default());
    apply(ctx, ThemeChoice::System);
}

/// Uses `look` in both themes: their style, accent, spacing and code size.
/// The style's font is [`fonts`]' to set.
pub fn apply_style(ctx: &egui::Context, look: Look) {
    ctx.data_mut(|data| data.insert_temp(style_id(), look.style));
    ctx.set_visuals_of(Theme::Light, visuals(Theme::Light, look.style, look.accent));
    ctx.set_visuals_of(Theme::Dark, visuals(Theme::Dark, look.style, look.accent));
    let shape = look.style.shape();
    let (items, buttons) = look.density.spacing();
    let height = look.density.control_height(shape.control_height);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = items;
        style.spacing.button_padding = buttons;
        style.spacing.interact_size.y = height;
        // Every size of text comes from the style's shape.
        for (text_style, size) in [
            (egui::TextStyle::Small, shape.text_small),
            (egui::TextStyle::Body, shape.text_body),
            (egui::TextStyle::Button, shape.text_body),
            (egui::TextStyle::Heading, shape.text_heading),
        ] {
            style
                .text_styles
                .insert(text_style, egui::FontId::proportional(size));
        }
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::monospace(look.code_size),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2 relative luminance.
    fn luminance(c: Color32) -> f64 {
        let channel = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    /// Text colors must reach WCAG AA (4.5:1) on both backgrounds of their
    /// theme. Colors never carry meaning alone (badges show text too), but
    /// that text must be readable.
    /// Every style's palettes with its own accent, named.
    fn every_palette() -> Vec<(String, Palette)> {
        let mut palettes = Vec::new();
        for style in Style::ALL {
            for theme in [Theme::Light, Theme::Dark] {
                let name = format!("{style:?} {theme:?}");
                palettes.push((name, *style.palette(Accent::Style, theme)));
            }
        }
        palettes
    }

    #[test]
    fn text_colors_reach_wcag_aa_in_every_style_and_theme() {
        for (name, p) in every_palette() {
            let texts = [
                ("text", p.text),
                ("text_muted", p.text_muted),
                ("accent", p.accent),
                ("get", p.get),
                ("post", p.post),
                ("put", p.put),
                ("patch", p.patch),
                ("delete", p.delete),
                ("other_method", p.other_method),
                ("success", p.success),
                ("info", p.info),
                ("warning", p.warning),
                ("danger", p.danger),
                ("variable", p.variable),
                ("variable_missing", p.variable_missing),
                ("variable_generated", p.variable_generated),
                ("syntax_key", p.syntax_key),
                ("syntax_string", p.syntax_string),
                ("syntax_number", p.syntax_number),
                ("syntax_keyword", p.syntax_keyword),
            ];
            if let Some(bars) = p.sidebar {
                assert!(
                    bars == p.background || bars == p.surface,
                    "{name}: the bars' color is checked as background or surface"
                );
            }
            if let Some(placeholder) = p.placeholder {
                // Placeholders are faint on purpose, but must still be seen.
                for background in [p.background, p.surface] {
                    let ratio = contrast(placeholder, background);
                    assert!(ratio >= 2.0, "{name}: placeholder is {ratio:.2}:1");
                }
            }
            for (text, color) in texts {
                for (bg, background) in [("background", p.background), ("surface", p.surface)] {
                    let ratio = contrast(color, background);
                    assert!(ratio >= 4.5, "{name}: {text} on {bg} is {ratio:.2}:1");
                }
            }
        }
    }

    /// `color` at `alpha` over an opaque `background`, as egui blends a
    /// `gamma_multiply`'d fill.
    fn over(color: Color32, alpha: f32, background: Color32) -> Color32 {
        let tint = color.gamma_multiply(alpha);
        let mix = |fg: u8, bg: u8| {
            // Premultiplied: `fg` already carries the alpha.
            let blended = u16::from(fg) + u16::from(bg) * (255 - u16::from(tint.a())) / 255;
            u8::try_from(blended).unwrap_or(u8::MAX)
        };
        Color32::from_rgb(
            mix(tint.r(), background.r()),
            mix(tint.g(), background.g()),
            mix(tint.b(), background.b()),
        )
    }

    /// Status badges draw their text on a tint of the same color, which
    /// lowers the contrast: it must still reach WCAG AA.
    #[test]
    fn badge_text_reaches_wcag_aa_on_its_tint() {
        for (name, p) in every_palette() {
            for (status, color) in [
                ("success", p.success),
                ("info", p.info),
                ("warning", p.warning),
                ("danger", p.danger),
                ("variable", p.variable),
            ] {
                for background in [p.background, p.surface] {
                    let ratio = contrast(color, over(color, BADGE_TINT, background));
                    assert!(ratio >= 4.5, "{name}: {status} badge is {ratio:.2}:1");
                }
            }
        }
    }

    #[test]
    fn every_accent_reaches_wcag_aa_and_is_found_from_the_visuals() {
        for style in Style::ALL {
            for accent in Accent::ALL {
                for theme in [Theme::Light, Theme::Dark] {
                    let p = style.palette(accent, theme);
                    for background in [p.background, p.surface] {
                        let ratio = contrast(p.accent, background);
                        assert!(
                            ratio >= 4.5,
                            "{style:?} {accent:?} {theme:?} is {ratio:.2}:1"
                        );
                    }
                    let ratio = contrast(on_accent(p), p.accent);
                    assert!(
                        ratio >= 4.5,
                        "text on {style:?} {accent:?} {theme:?} is {ratio:.2}:1"
                    );
                    let mut found = None;
                    egui_kittest::Harness::new_ui(|ui| {
                        ui.ctx()
                            .data_mut(|data| data.insert_temp(style_id(), style));
                        *ui.visuals_mut() = visuals(theme, style, accent);
                        found = Some(*palette(ui));
                    })
                    .run();
                    assert_eq!(found.as_ref(), Some(p), "{style:?} {accent:?} {theme:?}");
                }
                assert_eq!(Accent::parse(accent.as_str()), Some(accent));
            }
            // The fixed accents differ from each other; the style's own may
            // be one of them, as blue is the original's.
            let accents: std::collections::HashSet<_> = Accent::ALL[1..]
                .iter()
                .map(|a| style.palette(*a, Theme::Light).accent)
                .collect();
            assert_eq!(
                accents.len(),
                Accent::ALL.len() - 1,
                "{style:?}: all different"
            );
            assert_eq!(Style::parse(style.as_str()), Some(style));
        }
    }

    /// egui writes what is selected (a chosen chip) with the selection's
    /// stroke, the focus color, on the selection's fill: in the styles with
    /// their own selection, it must be read.
    #[test]
    fn selected_text_reaches_wcag_aa_in_every_style() {
        for style in Style::ALL {
            for accent in Accent::ALL {
                for theme in [Theme::Light, Theme::Dark] {
                    let v = visuals(theme, style, accent);
                    let p = style.palette(accent, theme);
                    // The original style's tint of the accent stays as it
                    // was before styles existed.
                    let Some(fill) = p.selection else { continue };
                    debug_assert_eq!(fill, v.selection.bg_fill);
                    let ratio = contrast(v.selection.stroke.color, fill);
                    assert!(
                        ratio >= 4.5,
                        "{style:?} {accent:?} {theme:?}: selected text is {ratio:.2}:1"
                    );
                }
            }
        }
    }

    /// The original style is what apifast looked like before styles: its
    /// own accent is the blue one.
    #[test]
    fn the_original_style_keeps_its_look() {
        for theme in [Theme::Light, Theme::Dark] {
            assert_eq!(
                Style::Original.palette(Accent::Style, theme),
                Style::Original.palette(Accent::Blue, theme)
            );
        }
        assert_eq!(Style::Original.palette(Accent::Style, Theme::Light), &LIGHT);
        assert_eq!(Style::Original.palette(Accent::Style, Theme::Dark), &DARK);
        assert_eq!(
            Density::Normal.control_height(ORIGINAL_SHAPE.control_height),
            26.0
        );
    }

    #[test]
    fn the_style_is_read_from_the_context() {
        let ctx = egui::Context::default();
        assert_eq!(style(&ctx), Style::Original);
        apply_style(
            &ctx,
            Look {
                style: Style::Amber,
                ..Look::default()
            },
        );
        assert_eq!(style(&ctx), Style::Amber);
        assert_eq!(shape(&ctx), &AMBER_SHAPE);
        assert_eq!(fonts(&ctx, Style::Ember, ""), Ok(()));
    }

    #[test]
    fn only_font_files_are_taken_as_code_fonts() {
        assert!(is_font(&[0, 1, 0, 0, 9]));
        assert!(is_font(b"OTTO...."));
        assert!(!is_font(b"<svg"));
        assert!(!is_font(b"tr"));
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let text = dir.path().join("notes.txt");
        std::fs::write(&text, "hello").unwrap_or_else(|e| panic!("{e}"));
        let ctx = egui::Context::default();
        let text = text.display().to_string();
        assert_eq!(
            fonts(&ctx, Style::Original, &text),
            Err(FontProblem::NotAFont)
        );
        let missing = dir.path().join("missing.ttf").display().to_string();
        assert!(matches!(
            fonts(&ctx, Style::Original, &missing),
            Err(FontProblem::Unreadable(_))
        ));
        assert_eq!(fonts(&ctx, Style::Original, ""), Ok(()));
    }

    #[test]
    fn colors_are_read_from_hex() {
        assert_eq!(
            parse_color(" #22aa5F "),
            Some(Color32::from_rgb(0x22, 0xaa, 0x5f))
        );
        for bad in ["22aa55", "#22aa5", "#gg0000", "#ééé", ""] {
            assert_eq!(parse_color(bad), None, "{bad}");
        }
    }

    #[test]
    fn each_method_and_status_class_has_its_color() {
        let p = &LIGHT;
        assert_eq!(method_color(p, &Method::Get), p.get);
        assert_eq!(
            method_color(p, &Method::Custom("PURGE".into())),
            p.other_method
        );
        assert_eq!(status_color(p, 204), p.success);
        assert_eq!(status_color(p, 302), p.info);
        assert_eq!(status_color(p, 404), p.warning);
        assert_eq!(status_color(p, 503), p.danger);
    }
}
