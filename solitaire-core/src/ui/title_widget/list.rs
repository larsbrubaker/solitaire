//! Where the game list's title, buttons and paging go. Painting and
//! hit-testing both work from this, so a tap always lands on what is drawn.
use agg_gui::geometry::{Point, Rect};

/// Smallest button height: a comfortable finger target.
const MIN_H: f64 = 44.;
const MAX_H: f64 = 60.;
const MAX_W: f64 = 470.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hit {
    /// Open the game at this index.
    Game(usize),
    Previous,
    Next,
}

pub(in crate::ui) struct ListLayout {
    pub title: Rect,
    pub games: Vec<(Rect, usize)>,
    /// Previous button, page number and Next button; absent when every
    /// game fits on one page.
    pub pager: Option<(Rect, Rect, Rect)>,
    pub page: usize,
    pub pages: usize,
}

impl ListLayout {
    /// Pages rather than scrolling: the browser build hands a finger to the
    /// app as a mouse, which cannot drag a `ScrollView`'s content.
    pub fn new(area: Rect, count: usize, page: usize) -> Self {
        let gap = if area.height < 400. { 6. } else { 10. };
        let title_h = area.top() - super::tab_rect(area, 0).y + gap;
        let title = Rect::new(area.x, area.top() - title_h, area.width, title_h);
        let room = (title.y - area.y).max(MIN_H);
        let feature = count == 55 && room >= 150.;
        let cols = ((area.width / 245.) as usize).clamp(1, 4);
        let width = ((area.width + gap) / cols as f64 - gap).min(MAX_W);
        let grid_w = cols as f64 * (width + gap) - gap;
        let x = area.x + (area.width - grid_w) * 0.5;
        let fit = |room: f64| ((room + gap) / (MIN_H + gap)).floor().max(0.) as usize;
        let paged = count > fit(room) * cols || feature;
        let usable = room - if paged { MIN_H + gap } else { 0. };
        let tile_cols = if area.width >= 600. { 4 } else { 2 };
        let tile_rows = 4 / tile_cols;
        let tile_h =
            ((usable + gap) / tile_rows as f64 - gap).min(if tile_rows == 1 { 160. } else { 124. });
        let feature = feature && tile_h >= 82.;
        let band = if feature {
            (tile_h + gap) * tile_rows as f64
        } else {
            0.
        };
        let first = if feature {
            4 + fit(usable - band) * cols
        } else {
            fit(usable).max(1) * cols
        };
        let per = fit(usable).max(1) * cols;
        let pages = 1 + count.saturating_sub(first).div_ceil(per);
        let page = page.min(pages - 1);
        let mut games = Vec::new();
        let mut top = title.y;
        if feature && page == 0 {
            let w = (area.width + gap) / tile_cols as f64 - gap;
            for i in 0..4 {
                let x = area.x + (i % tile_cols) as f64 * (w + gap);
                let y = top - (i / tile_cols) as f64 * (tile_h + gap) - tile_h;
                games.push((Rect::new(x, y, w, tile_h), i));
            }
            top -= band;
        }
        let start = if page == 0 {
            games.len()
        } else {
            first + (page - 1) * per
        };
        let end = count.min(if page == 0 { first } else { start + per });
        let rows = (end - start).div_ceil(cols).max(1);
        let height = ((usable - (title.y - top) + gap) / rows as f64 - gap).clamp(MIN_H, MAX_H);
        for (cell, i) in (start..end).enumerate() {
            let x = x + (cell % cols) as f64 * (width + gap);
            let y = top - height - (cell / cols) as f64 * (height + gap);
            games.push((Rect::new(x, y, width, height), i));
        }
        let pager = paged.then(|| {
            let w = (grid_w * 0.32).min(160.);
            (
                Rect::new(x, area.y, w, MIN_H),
                Rect::new(x + w, area.y, grid_w - 2. * w, MIN_H),
                Rect::new(x + grid_w - w, area.y, w, MIN_H),
            )
        });
        Self {
            title,
            games,
            pager,
            page,
            pages,
        }
    }

    /// The page `by` pages on, wrapping past the last.
    pub fn page_after(&self, by: usize) -> usize {
        (self.page + by) % self.pages
    }

    pub(super) fn hit(&self, p: Point) -> Option<Hit> {
        if let Some((previous, _, next)) = self.pager {
            if previous.contains(p) {
                return Some(Hit::Previous);
            }
            if next.contains(p) {
                return Some(Hit::Next);
            }
        }
        self.games
            .iter()
            .find(|(r, _)| r.contains(p))
            .map(|&(_, game)| Hit::Game(game))
    }
}

#[test]
fn library_fits_both_orientations_without_dropping_entries() {
    for (w, h) in [
        (320., 568.),
        (390., 844.),
        (568., 320.),
        (844., 390.),
        (1024., 768.),
        (1920., 1080.),
    ] {
        let a = super::area(agg_gui::geometry::Size::new(w, h));
        for count in [0, 1, 4, 12, 55, 59] {
            let mut seen = vec![];
            for page in 0..ListLayout::new(a, count, 0).pages {
                let l = ListLayout::new(a, count, page);
                for (r, i) in &l.games {
                    assert!(
                        r.height >= 44.
                            && r.y >= a.y - 0.01
                            && r.top() <= l.title.y + 0.01
                            && r.x >= a.x - 0.01
                            && r.right() <= a.right() + 0.01,
                        "{r:?}"
                    );
                    if let Some((prev, _, _)) = l.pager {
                        assert!(prev.top() <= r.y);
                    }
                    seen.push(*i);
                }
            }
            assert_eq!(seen, (0..count).collect::<Vec<_>>());
        }
    }
}
