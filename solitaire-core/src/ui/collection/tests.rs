use super::*;
use crate::ui::{build_solitaire_app, load_default_font};
use agg_gui::{framebuffer::Framebuffer, geometry::Point, GfxCtx};

#[test]
fn collection_navigation_and_undo() {
    let (_, model) = build_solitaire_app();
    model.borrow_mut().screen = Screen::Collection;
    let mut widget = Collection::new(model, load_default_font());
    let (w, h) = (844, 390);
    widget.set_bounds(Rect::new(0., 0., w as f64, h as f64));
    let mut fb = Framebuffer::new(w, h);
    let render = |widget: &mut Collection, fb: &mut Framebuffer| {
        widget.paint(&mut GfxCtx::new(fb));
        assert!(widget.error.is_none(), "{:?}", widget.error);
    };
    let tap = |widget: &mut Collection, pred: fn(&Action) -> bool| {
        let r = widget.buttons.iter().find(|(_, a)| pred(a)).unwrap().0;
        widget.click(Point::new(r.x + r.width / 2., r.y + r.height / 2.));
    };
    render(&mut widget, &mut fb);
    let clock = widget
        .state
        .as_ref()
        .unwrap()
        .games
        .iter()
        .position(|g| g.0 == "clock")
        .unwrap();
    widget
        .state
        .as_mut()
        .unwrap()
        .action(Action::Open(clock))
        .unwrap();
    render(&mut widget, &mut fb);
    widget.click(Point::new(420., 180.));
    assert_eq!(
        widget.state.as_ref().unwrap().board.as_ref().unwrap().undo,
        1
    );
    render(&mut widget, &mut fb);
    tap(&mut widget, |a| matches!(a,Action::Send(v) if v[0]=="undo"));
    assert_eq!(
        widget.state.as_ref().unwrap().board.as_ref().unwrap().undo,
        0
    );
    tap(&mut widget, |a| matches!(a, Action::Rules));
    render(&mut widget, &mut fb);
    tap(&mut widget, |a| matches!(a, Action::Back));
    render(&mut widget, &mut fb);
    tap(&mut widget, |a| matches!(a, Action::List));
    render(&mut widget, &mut fb);
    tap(&mut widget, |a| matches!(a, Action::Open(_)));
    render(&mut widget, &mut fb);
    assert!(widget.transform.is_some());
}
