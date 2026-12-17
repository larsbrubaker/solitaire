//! Chrome layout — picks where the menu bar, HUD, and playfield
//! sit based on the current viewport size. The menu button and
//! the HUD action-button row share a SINGLE strip across the TOP
//! of the viewport: the "Menu" cascade button sits in a left-side
//! sliver and the action buttons centre-align across the
//! remaining width. The playfield fills the entire area below
//! the strip.
//!
//! Every chrome widget reads its own `Rect` out of `compute()` —
//! `OverlayStack` still hands every child the full viewport
//! bounds, and each widget restricts its paint + hit-test to its
//! slice.

use agg_gui::geometry::{Rect, Size};

/// Width reserved at the LEFT of the chrome strip for the "Menu"
/// cascade button. Sized to fit the label + padding + a little
/// gutter so the action buttons start with a clean margin.
pub const MENU_AREA_W: f64 = 110.0;
/// Breathing room between the playfield and the chrome/window edges so
/// cards never paint flush against the UI frame.
pub const PLAY_PAD: f64 = 12.0;
/// Vertical padding above + below the HUD action buttons inside the
/// combined chrome strip. The strip height derives from the button
/// height plus twice this pad (see [`strip_height`]) so the strip
/// always contains the buttons — on desktop (36 px button) that lands
/// on the historical 48 px strip; on touch (44 px button) it grows.
pub const STRIP_VPAD: f64 = 6.0;

/// Height of a HUD action button in logical px. Floors at the 44 px
/// touch minimum when a touch input profile is active (or a real touch
/// has fired this session), matching agg-gui's menu touch metrics.
/// Queried per layout, never cached: the touch latch can flip at
/// runtime after the first touch.
///
/// The profile is the shell's call. In the browser it comes from the
/// operating system (`input_profile_from_hint`): phones and tablets get
/// the touch sizes from the first frame, and a Windows, Linux or ChromeOS
/// machine keeps the desktop sizes even when its screen takes touch. The
/// first-touch latch needs a shell that delivers touches as touches (the
/// native one does); the web shell delivers every pointer as a mouse, so
/// there only the profile turns the touch sizes on.
pub fn hud_button_height() -> f64 {
    if agg_gui::input_profile::touch_ui_active() {
        agg_gui::widgets::menu::TOUCH_MIN
    } else {
        36.0
    }
}

/// Combined chrome strip height — single row hosting both the menu
/// cascade button (left) and the HUD action buttons (right). Derived
/// from the current HUD button height plus vertical padding, and never
/// shorter than the current menu-bar height so the centred menu bar
/// always fits. Query per layout for the same runtime-latch reason as
/// [`hud_button_height`].
pub fn strip_height() -> f64 {
    let content = hud_button_height() + STRIP_VPAD * 2.0;
    content.max(agg_gui::widgets::menu::menu_bar_height())
}

/// Effective width of the left "Menu" sliver, scaled so the label keeps
/// its desktop proportions when the touch menu font grows. The menu bar
/// grows its text by the same ratio its height grows (`menu_bar_height()
/// / BAR_H`): 1.0 on desktop — leaving [`MENU_AREA_W`] at exactly 110 —
/// and >1 once touch sizing is active, so the larger "Menu" label never
/// clips. Query per layout for the same runtime-latch reason as
/// [`strip_height`].
pub fn menu_area_width() -> f64 {
    let ratio = agg_gui::widgets::menu::menu_bar_height() / agg_gui::widgets::menu::MENU_BAR_H;
    MENU_AREA_W * ratio
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeMode {
    /// Menu bar + HUD strip stacked at the bottom of the viewport;
    /// playfield gets everything above. The only mode we ship —
    /// `ChromeMode` is kept as an enum for forward-compat
    /// (alternative chrome layouts can be added later) but every
    /// `compute()` result is `Standard` for now.
    Standard,
}

#[derive(Clone, Copy, Debug)]
pub struct ChromeLayout {
    pub mode: ChromeMode,
    /// Full-width chrome strip spanning the whole top of the viewport
    /// (the union of `menu_rect` + `hud_rect`). This is the ONE
    /// continuous bar the felt-layer painter fills so the menu cascade
    /// button and the HUD action buttons read as a single strip rather
    /// than two mismatched boxes.
    pub strip_rect: Rect,
    /// Rect where the menu bar paints (Y-up logical coords, origin
    /// at the bottom-left of the viewport).
    pub menu_rect: Rect,
    /// Rect where the HUD paints. Horizontal strip in Standard;
    /// vertical column in Sidebar.
    pub hud_rect: Rect,
    /// Rect available to the game playfield. The game's
    /// `playfield_transform` letterboxes 1024×720 inside this.
    pub playfield_rect: Rect,
}

/// Decide the chrome layout for the given viewport. Returns a
/// single top-of-viewport strip split horizontally: the left
/// `MENU_AREA_W` pixels host the "Menu" cascade button, the rest
/// of the strip is the HUD action-button row. The playfield
/// inherits everything below the strip.
pub fn compute(viewport: Size) -> ChromeLayout {
    let w = viewport.width;
    let h = viewport.height;
    // In landscape spend the whole touch target on the button itself.
    // The menu bar may need more height at larger accessibility scales.
    let wide = w > h && agg_gui::input_profile::touch_ui_active();
    let strip_h = if wide {
        hud_button_height().max(agg_gui::widgets::menu::menu_bar_height())
    } else {
        strip_height()
    };
    let pad = if wide { 4.0 } else { PLAY_PAD };
    // Y-up: top of the viewport is at y = h. Strip occupies
    // [h - strip_h, h].
    let strip_y = (h - strip_h).max(0.0);
    let strip_rect = Rect::new(0.0, strip_y, w, strip_h);
    // Keep space for the compact controls on narrow phones.
    let menu_w = if wide {
        88.0
    } else {
        menu_area_width().min((w - 300.0).max(88.0))
    }
    .min(w);
    let menu_rect = Rect::new(0.0, strip_y, menu_w, strip_h);
    let hud_rect = Rect::new(menu_w, strip_y, (w - menu_w).max(0.0), strip_h);
    // Playfield occupies the rest of the viewport (below the
    // chrome strip in Y-up), with a small gutter on all sides.
    let playfield_rect = Rect::new(
        pad,
        pad,
        (w - pad * 2.0).max(0.0),
        (h - strip_h - pad * 2.0).max(0.0),
    );
    ChromeLayout {
        mode: ChromeMode::Standard,
        strip_rect,
        menu_rect,
        hud_rect,
        playfield_rect,
    }
}
