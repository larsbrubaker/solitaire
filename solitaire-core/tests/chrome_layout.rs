//! Isolate the process-wide input profile from parallel game layout tests.
use agg_gui::geometry::Size;
use agg_gui::input_profile::{set_input_profile, InputProfile};
use agg_gui::widgets::menu::TOUCH_MIN;
use solitaire_core::ui::layout::*;

/// The tests in this binary also share the input profile with each other.
fn profile_guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Return every process-global this module reads to a known desktop
/// baseline. The input profile is a process-wide atomic, so pin it
/// explicitly; the touch latch and `ux_scale` are thread-local. Mirrors
/// agg-gui's menu-test `desktop()` helper.
fn desktop() {
    set_input_profile(InputProfile::Desktop);
    agg_gui::touch_state::clear_last_touch_event_for_testing();
    agg_gui::ux_scale::set_ux_scale(1.0);
}

/// Declare a mobile-touch profile so the chrome grows to touch sizing.
fn mobile() {
    agg_gui::touch_state::clear_last_touch_event_for_testing();
    set_input_profile(InputProfile::MobileIOS);
    agg_gui::ux_scale::set_ux_scale(1.0);
}

#[test]
fn desktop_uses_standard_layout() {
    let _g = profile_guard();
    desktop();
    let strip_h = strip_height();
    // Pin the desktop strip height: 36 px button + 2×6 px pad = 48,
    // the historical constant, and taller than the 26 px menu bar.
    assert_eq!(strip_h, 48.0);
    let l = compute(Size::new(1024.0, 720.0));
    assert_eq!(l.mode, ChromeMode::Standard);
    // Menu and HUD share one strip at the TOP of the viewport
    // (Y-up: high y near `viewport.height`). Menu takes the
    // left `MENU_AREA_W` pixels; HUD takes the remainder.
    let strip_y = 720.0 - strip_h;
    assert_eq!(l.strip_rect.x, 0.0);
    assert_eq!(l.strip_rect.y, strip_y);
    assert_eq!(l.strip_rect.width, 1024.0);
    assert_eq!(l.strip_rect.height, strip_h);
    assert_eq!(l.menu_rect.y, strip_y);
    assert_eq!(l.menu_rect.x, 0.0);
    assert_eq!(l.menu_rect.width, MENU_AREA_W);
    assert_eq!(l.menu_rect.height, strip_h);
    assert_eq!(l.hud_rect.y, strip_y);
    assert_eq!(l.hud_rect.x, MENU_AREA_W);
    assert_eq!(l.hud_rect.width, 1024.0 - MENU_AREA_W);
    assert_eq!(l.hud_rect.height, strip_h);
    // Playfield fills everything below the strip.
    assert_eq!(l.playfield_rect.x, PLAY_PAD);
    assert_eq!(l.playfield_rect.y, PLAY_PAD);
    assert_eq!(l.playfield_rect.width, 1024.0 - PLAY_PAD * 2.0);
    assert_eq!(l.playfield_rect.height, 720.0 - strip_h - PLAY_PAD * 2.0);
    desktop();
}

#[test]
fn portrait_touch_profile_grows_strip_and_shrinks_playfield() {
    let _g = profile_guard();
    // Desktop baseline first so the deltas are meaningful.
    desktop();
    // Desktop menu sliver stays pinned at exactly MENU_AREA_W.
    assert_eq!(menu_area_width(), MENU_AREA_W);
    let desk = compute(Size::new(720.0, 1024.0));
    assert_eq!(desk.menu_rect.width, MENU_AREA_W);

    mobile();
    // Buttons floor at the 44 px touch minimum, so the strip grows
    // to contain them: 44 + 2×6 = 56 px.
    assert_eq!(hud_button_height(), TOUCH_MIN);
    assert_eq!(strip_height(), TOUCH_MIN + STRIP_VPAD * 2.0);
    let touch = compute(Size::new(720.0, 1024.0));
    assert!(
        touch.strip_rect.height > desk.strip_rect.height,
        "touch strip must be taller than desktop"
    );
    assert_eq!(touch.strip_rect.width, 720.0, "strip stays full-width");
    assert_eq!(touch.menu_rect.height, touch.strip_rect.height);
    assert_eq!(touch.hud_rect.height, touch.strip_rect.height);
    // The menu sliver widens with the touch menu font so the larger
    // "Menu" label keeps its proportions instead of clipping.
    assert!(
        menu_area_width() > MENU_AREA_W,
        "touch menu sliver must grow past the desktop width"
    );
    assert!(
        touch.menu_rect.width > desk.menu_rect.width,
        "growing menu sliver must widen the menu rect on touch"
    );
    // The taller chrome eats into the playfield — intended; the
    // pile layout adapts to the smaller rect.
    assert!(
        touch.playfield_rect.height < desk.playfield_rect.height,
        "growing chrome must shrink the playfield on touch"
    );
    desktop();
}

/// Which machines the browser build sizes for fingers: the profile the
/// web shell sets from the user agent and `(pointer: coarse)`. A phone
/// and an iPad get the tall strip; a Windows laptop whose touchscreen
/// makes Chrome report a coarse pointer keeps the desktop strip.
#[test]
fn browser_profile_sizes_phones_for_touch_and_touchscreen_desktops_for_the_mouse() {
    use agg_gui::input_profile::input_profile_from_hint;
    let _g = profile_guard();
    let strip_for = |user_agent: &str, pointer_coarse: bool| {
        desktop();
        set_input_profile(input_profile_from_hint(user_agent, pointer_coarse));
        strip_height()
    };
    let touch = TOUCH_MIN + STRIP_VPAD * 2.0;
    let iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15";
    let android = "Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 Mobile";
    let ipad_as_mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15";
    let windows = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/142";
    assert_eq!(strip_for(iphone, true), touch);
    assert_eq!(strip_for(android, true), touch);
    assert_eq!(strip_for(ipad_as_mac, true), touch);
    assert_eq!(strip_for(ipad_as_mac, false), 48.0, "a Mac with a mouse");
    assert_eq!(strip_for(windows, false), 48.0);
    assert_eq!(strip_for(windows, true), 48.0, "a touchscreen laptop");
    desktop();
}

#[test]
fn landscape_phone_uses_top_strip_without_extra_padding() {
    let _g = profile_guard();
    desktop();
    // ~iPhone in landscape (logical pixels): 844 × 390. Same
    // top-strip layout as desktop — menu on the left, HUD
    // action buttons on the right, playfield below.
    let l = compute(Size::new(844.0, 390.0));
    assert_eq!(l.mode, ChromeMode::Standard);
    let strip_y = 390.0 - strip_height();
    assert_eq!(l.menu_rect.y, strip_y);
    assert_eq!(l.hud_rect.y, strip_y);
    assert!(l.playfield_rect.height > 0.0);
    mobile();
    let phone = compute(Size::new(844.0, 390.0));
    assert_eq!(phone.strip_rect.height, TOUCH_MIN);
    assert_eq!(phone.hud_rect.height, hud_button_height());
    assert_eq!(
        phone.playfield_rect,
        agg_gui::geometry::Rect::new(4., 4., 836., 338.)
    );
    desktop();
}

#[test]
fn portrait_phone_stays_in_standard_layout() {
    let _g = profile_guard();
    // Portrait phone is tall — the top-strip layout still
    // applies. Playfield gets all the vertical room it can.
    let l = compute(Size::new(390.0, 844.0));
    assert_eq!(l.mode, ChromeMode::Standard);
}

#[test]
fn cramped_non_landscape_window_stays_standard() {
    let _g = profile_guard();
    desktop();
    let strip_y = 690.0 - strip_height();
    let l = compute(Size::new(654.0, 690.0));
    assert_eq!(l.mode, ChromeMode::Standard);
    assert_eq!(l.menu_rect.y, strip_y);
    assert_eq!(l.hud_rect.y, strip_y);
    assert_eq!(l.playfield_rect.x, PLAY_PAD);
    assert_eq!(l.playfield_rect.width, 654.0 - PLAY_PAD * 2.0);
    desktop();
}
