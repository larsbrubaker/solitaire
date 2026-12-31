//! The same library is home and the way back to every suspended table.
mod art;
pub(super) mod list;
use super::{
    app_model::{Screen, SharedModel},
    layout,
    theme::*,
};
use crate::{games::GameKind, platform};
use agg_gui::{
    color::Color,
    draw_ctx::DrawCtx,
    event::{Event, EventResult, Key, Modifiers, MouseButton},
    geometry::{Point, Rect, Size},
    text::Font,
    widget::Widget,
    widgets::{TextField, TextFieldTheme},
};
use list::{Hit, ListLayout};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

pub(super) const FEATURED: [GameKind; 4] = [
    GameKind::Klondike,
    GameKind::FreeCell,
    GameKind::Spider,
    GameKind::MomsSolitaire,
];
pub(super) fn featured(id: &str) -> bool {
    FEATURED.iter().any(|kind| kind.slug() == id)
}
const TABS: [&str; 3] = ["All", "Favorites", "Recent"];

struct Entry {
    id: String,
    name: String,
    game: Option<GameKind>,
    index: usize,
}
fn load(key: &str) -> Vec<String> {
    platform::storage_load(key)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
fn save(key: &str, ids: &[String]) {
    if let Ok(text) = serde_json::to_string(ids) {
        platform::storage_save(key, &text);
    }
}
fn normalized(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

pub struct TitleWidget {
    art: art::Art,
    bounds: Rect,
    cursor: super::cursor::Cursor,
    children: Vec<Box<dyn Widget>>,
    model: SharedModel,
    font: Arc<Font>,
    bold: Arc<Font>,
    icons: Arc<Font>,
    query: Rc<RefCell<String>>,
    page: Rc<Cell<usize>>,
    tab: usize,
    games: Vec<Entry>,
    favorites: Vec<String>,
    recent: Vec<String>,
    hover: Option<Point>,
    press: Option<Point>,
}
pub(super) fn area(size: Size) -> Rect {
    let mut r = layout::compute(size).playfield_rect;
    let w = r.width.min(1080.);
    r.x += (r.width - w) / 2.;
    r.width = w;
    r
}
fn wide(a: Rect) -> bool {
    a.width > 570. || a.height < 355.
}
fn banner_height(a: Rect) -> f64 {
    if a.height < 390. {
        54.
    } else if a.width < 570. {
        78.
    } else {
        108.
    }
}
pub(super) fn search(a: Rect) -> Rect {
    let w = if wide(a) {
        (a.width * 0.405).min(365.)
    } else {
        a.width
    };
    let y = if wide(a) {
        a.top() - banner_height(a) / 2. - 20.
    } else {
        a.top() - banner_height(a) - 54.
    };
    Rect::new(a.right() - w, y, w, 44.)
}
fn tab_rect(a: Rect, i: usize) -> Rect {
    let w = a.width.min(620.) / TABS.len() as f64;
    let y = if wide(a) {
        a.top() - banner_height(a) - 52.
    } else {
        search(a).y - 50.
    };
    Rect::new(a.x + i as f64 * w, y, w - 3., 44.)
}
impl TitleWidget {
    pub fn new(model: SharedModel, font: Arc<Font>) -> Self {
        let query = Rc::new(RefCell::new(String::new()));
        let page = Rc::new(Cell::new(0));
        let reset = page.clone();
        let field = TextField::new(font.clone())
            .with_font_size(17.)
            .with_padding(12.)
            .with_placeholder("Search games")
            .with_text_cell(query.clone())
            .with_autocorrect(false)
            .with_theme(TextFieldTheme {
                background: Some(PAPER),
                text_color: Some(INK),
                placeholder_color: Some(MUTED),
                border_color: Some(Color::from_rgb8(180, 199, 188)),
                border_color_focused: Some(FELT),
                cursor_color: Some(INK),
                border_radius: Some(10.),
                ..Default::default()
            })
            .on_change(move |_| reset.set(0));
        let mut games: Vec<_> = FEATURED
            .into_iter()
            .map(|g| Entry {
                id: g.slug().into(),
                name: g.display_name().into(),
                game: Some(g),
                index: 0,
            })
            .collect();
        if let Some(state) = &model.borrow().collection {
            games.extend(
                state
                    .games
                    .iter()
                    .enumerate()
                    .filter(|(_, (id, _))| !featured(id))
                    .map(|(index, (id, name))| Entry {
                        id: id.clone(),
                        name: name.clone(),
                        game: None,
                        index,
                    }),
            );
        }
        let bold =
            Arc::new(Font::from_slice(include_bytes!("../../assets/Nunito_Bold.ttf")).unwrap());
        Self {
            art: art::Art::new(),
            model,
            font,
            bold,
            icons: super::load_fa_font(),
            games,
            children: vec![Box::new(field)],
            query,
            page,
            tab: 0,
            bounds: Rect::default(),
            cursor: Default::default(),
            favorites: load("library-stars"),
            recent: load("library-recent"),
            hover: None,
            press: None,
        }
    }
    fn area(&self) -> Rect {
        area(Size::new(self.bounds.width, self.bounds.height))
    }
    fn results(&self) -> Vec<usize> {
        let q = normalized(&self.query.borrow());
        let mut indices: Vec<_> = self
            .games
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                let matches = normalized(&e.name).contains(&q)
                    || (e.id == "canfield" && "ohhell".contains(&q));
                matches
                    && match self.tab {
                        1 => self.favorites.contains(&e.id),
                        2 => self.recent.contains(&e.id),
                        _ => true,
                    }
            })
            .map(|(i, _)| i)
            .collect();
        if self.tab == 2 {
            indices.sort_by_key(|&i| self.recent.iter().position(|s| *s == self.games[i].id));
        }
        indices
    }
    fn list(&self, items: &[usize]) -> ListLayout {
        ListLayout::new(self.area(), items.len(), self.page.get())
    }
    fn open(&mut self, i: usize) {
        let e = &self.games[i];
        self.recent.retain(|s| s != &e.id);
        self.recent.insert(0, e.id.clone());
        self.recent.truncate(12);
        save("library-recent", &self.recent);
        let mut m = self.model.borrow_mut();
        if let Some(kind) = e.game {
            m.resume(kind);
        } else {
            m.open_collection_game(e.index);
        }
    }
    fn resume_target(&self) -> Option<(usize, Rect)> {
        let id = self.recent.first()?;
        let i = self.games.iter().position(|e| e.id == *id)?;
        let a = self.area();
        let w = (a.width - 94.).clamp(120., 288.);
        let strip = layout::compute(Size::new(self.bounds.width, self.bounds.height)).strip_rect;
        Some((
            i,
            Rect::new(a.right() - w, strip.y + (strip.height - 44.) / 2., w, 44.),
        ))
    }
    fn click(&mut self, p: Point) {
        if let Some((i, r)) = self.resume_target() {
            if r.contains(p) {
                self.open(i);
                return;
            }
        }
        let r = self.area();
        for i in 0..TABS.len() {
            if tab_rect(r, i).contains(p) {
                self.tab = i;
                self.page.set(0);
                return;
            }
        }
        let items = self.results();
        let l = self.list(&items);
        match l.hit(p) {
            Some(Hit::Game(n)) => {
                let i = items[n];
                if l.games
                    .iter()
                    .any(|(r, k)| *k == n && p.x >= r.right() - 44. && p.y >= r.top() - 44.)
                {
                    let id = &self.games[i].id;
                    if self.favorites.contains(id) {
                        self.favorites.retain(|s| s != id);
                    } else {
                        self.favorites.push(id.clone());
                    }
                    save("library-stars", &self.favorites);
                } else {
                    self.open(i);
                }
            }
            Some(Hit::Previous) => self.page.set(l.page_after(l.pages - 1)),
            Some(Hit::Next) => self.page.set(l.page_after(1)),
            None => {}
        }
    }
    fn position_field(&mut self) {
        let r = search(self.area());
        self.children[0].set_bounds(r);
    }
}
impl Widget for TitleWidget {
    fn type_name(&self) -> &'static str {
        "TitleWidget"
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, b: Rect) {
        self.bounds = b;
        self.position_field();
    }
    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }
    fn children_mut(&mut self) -> &mut Vec<Box<dyn Widget>> {
        &mut self.children
    }
    fn layout(&mut self, size: Size) -> Size {
        self.position_field();
        let r = search(self.area());
        self.children[0].layout(Size::new(r.width, r.height));
        size
    }
    fn is_visible(&self) -> bool {
        self.model.borrow().screen == Screen::Title
    }
    fn paint(&mut self, c: &mut dyn DrawCtx) {
        let a = self.area();
        let items = self.results();
        let list = self.list(&items);
        self.page.set(list.page);
        c.set_font(self.bold.clone());
        self.art.header(c, a, self.bounds);
        c.set_font(self.bold.clone());
        if let Some((i, r)) = self.resume_target() {
            let e = &self.games[i];
            fill(c, Rect::new(r.x, r.y + 3., r.width, 38.), 19., GOLD);
            label(
                c,
                Rect::new(r.x + 10., r.y, r.width - 20., 44.),
                &format!("Resume {}", e.name),
                16.,
                INK,
                true,
            );
        }
        if a.width > 800. {
            label(
                c,
                Rect::new(a.right() - 175., tab_rect(a, 0).y, 175., 44.),
                &format!(
                    "{} {}",
                    items.len(),
                    if items.len() == 1 { "game" } else { "games" }
                ),
                16.,
                MUTED,
                true,
            );
        }
        for (i, name) in TABS.iter().enumerate() {
            let r = tab_rect(a, i);
            let active = self.tab == i;
            if active || self.hover.is_some_and(|p| r.contains(p)) {
                fill(c, r, 10., if active { GOLD } else { PAPER });
            }
            label(
                c,
                Rect::new(r.x + 4., r.y, r.width - 8., r.height),
                name,
                16.,
                INK,
                true,
            );
        }
        if items.is_empty() {
            label(
                c,
                Rect::new(a.x, list.title.y - 70., a.width, 60.),
                match self.tab {
                    1 => "Star games to see them here.",
                    2 => "Your recent games will appear here.",
                    _ => "No games found. Try another search.",
                },
                18.,
                MUTED,
                true,
            );
        }
        let model = self.model.borrow();
        for &(r, n) in &list.games {
            let e = &self.games[items[n]];
            let starred = self.favorites.contains(&e.id);
            let resume = self.recent.contains(&e.id)
                || if let Some(k) = e.game {
                    model.parked.contains_key(&k)
                } else {
                    model.collection.as_ref().is_some_and(|s| s.has_hand(&e.id))
                };
            let focus = self.cursor.current().is_some_and(|p| r.contains(p));
            if focus {
                fill(
                    c,
                    Rect::new(r.x - 3., r.y - 3., r.width + 6., r.height + 6.),
                    12.,
                    GOLD,
                );
            }
            let hovered = focus || self.hover.is_some_and(|p| r.contains(p));
            if r.height >= 82. && e.game.is_some() {
                self.art.tile(c, r, items[n], hovered);
                c.set_font(self.bold.clone());
                label(
                    c,
                    Rect::new(
                        r.x + 8.,
                        r.y + if resume { 20. } else { 10. },
                        r.width - 16.,
                        26.,
                    ),
                    &e.name,
                    21.,
                    PAPER,
                    true,
                );
                if resume {
                    c.set_font(self.font.clone());
                    label(
                        c,
                        Rect::new(r.x, r.y + 3., r.width, 20.),
                        "Resume",
                        14.,
                        CREAM,
                        true,
                    );
                }
                c.set_font(self.icons.clone());
                label(
                    c,
                    Rect::new(r.right() - 34., r.top() - 33., 32., 32.),
                    super::icons::STAR,
                    16.,
                    if starred {
                        GOLD
                    } else {
                        Color::from_rgba8(255, 255, 255, 155)
                    },
                    true,
                );
                continue;
            }
            let bg = if hovered {
                Color::from_rgb8(220, 234, 223)
            } else {
                PAPER
            };
            fill(c, r, 10., bg);
            let w = r.width - 58.;
            let sub = if resume {
                "Resume"
            } else if e.id == "canfield" {
                "Includes Oh Hell"
            } else {
                ""
            };
            let h = if sub.is_empty() {
                r.height
            } else {
                r.height / 2.
            };
            c.set_font(self.bold.clone());
            label(
                c,
                Rect::new(r.x + 13., r.top() - h, w, h),
                &e.name,
                18.,
                INK,
                false,
            );
            if !sub.is_empty() {
                c.set_font(self.font.clone());
                label(
                    c,
                    Rect::new(r.x + 13., r.y + 2., w, h - 2.),
                    sub,
                    14.,
                    if resume { FELT } else { MUTED },
                    false,
                );
            }
            c.set_font(self.icons.clone());
            label(
                c,
                Rect::new(r.right() - 44., r.top() - 44., 44., 44.),
                super::icons::STAR,
                17.,
                if starred {
                    Color::from_rgb8(164, 97, 4)
                } else {
                    Color::from_rgb8(164, 184, 175)
                },
                true,
            );
        }
        c.set_font(self.bold.clone());
        if let Some((prev, mid, next)) = list.pager {
            for (r, t) in [(prev, "Previous"), (next, "Next")] {
                fill(
                    c,
                    r,
                    10.,
                    if self.hover.is_some_and(|p| r.contains(p)) {
                        GOLD
                    } else {
                        PAPER
                    },
                );
                label(c, r, t, 16., INK, true);
            }
            label(
                c,
                mid,
                &format!("{} / {}", list.page + 1, list.pages),
                16.,
                MUTED,
                true,
            );
        }
    }
    fn on_event(&mut self, event: &Event) -> EventResult {
        match event {
            Event::MouseDown {
                pos,
                button: MouseButton::Left,
                ..
            } => self.press = Some(*pos),
            Event::MouseUp {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(start) = self.press.take() {
                    if (start.x - pos.x).hypot(start.y - pos.y) < 8. {
                        self.click(*pos);
                    } else if (start.x - pos.x).abs() > 60. {
                        let l = self.list(&self.results());
                        self.page
                            .set(l.page_after(if start.x > pos.x { 1 } else { l.pages - 1 }));
                    }
                }
            }
            Event::MouseMove { pos } => self.hover = Some(*pos),
            // The press ended without a release.
            Event::MouseCaptureLost => self.press = None,
            _ => return EventResult::Ignored,
        }
        agg_gui::animation::request_draw();
        EventResult::Consumed
    }
    fn on_unconsumed_key(&mut self, key: &Key, _: Modifiers) -> EventResult {
        if !self.is_visible() {
            return EventResult::Ignored;
        }
        let items = self.results();
        let l = self.list(&items);
        match key {
            _ if self.cursor.navigate(key, l.games.iter().map(|g| g.0)) => {}
            Key::Enter if !items.is_empty() => {
                let n = l
                    .games
                    .iter()
                    .find(|g| self.cursor.current().is_some_and(|p| g.0.contains(p)))
                    .unwrap_or(&l.games[0])
                    .1;
                self.open(items[n]);
            }
            Key::PageDown => self.page.set(l.page_after(1)),
            Key::PageUp => self.page.set(l.page_after(l.pages - 1)),
            _ => return EventResult::Ignored,
        }
        agg_gui::animation::request_draw();
        EventResult::Consumed
    }
}

#[test]
fn library_lists_each_game_once() {
    let (_, model) = super::build_solitaire_app();
    let font =
        Arc::new(Font::from_slice(include_bytes!("../../assets/Nunito_Regular.ttf")).unwrap());
    let library = TitleWidget::new(model, font);
    let mut titles = std::collections::HashSet::new();
    for entry in &library.games {
        assert!(
            titles.insert(normalized(&entry.name)),
            "duplicate {}",
            entry.name
        );
    }
    assert_eq!(titles.len(), 55);
    for kind in FEATURED {
        *library.query.borrow_mut() = kind.display_name().into();
        let results = library.results();
        // A substring search for Spider also finds Baby Spiderette.
        assert_eq!(library.games[results[0]].game, Some(kind));
    }
}
