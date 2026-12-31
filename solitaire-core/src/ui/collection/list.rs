//! Where the game list's title, buttons and paging go. Painting and
//! hit-testing both work from this, so a tap always lands on what is drawn.
use agg_gui::geometry::{Point, Rect};

/// Smallest button height: a comfortable finger target.
const MIN_H: f64 = 44.;
const MAX_H: f64 = 60.;
const MAX_W: f64 = 230.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hit {
    /// Open the game at this index.
    Game(usize),
    Previous,
    Next,
}

pub(super) struct ListLayout {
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
        let short = area.height < 400.;
        let gap = if short { 6. } else { 10. };
        let title_h = if short { 40. } else { 72. };
        let cols = ((area.width / 165.) as usize).clamp(2, 5);
        let width = ((area.width + gap) / cols as f64 - gap).clamp(1., MAX_W);
        let fit = |room: f64| (((room + gap) / (MIN_H + gap)) as usize).max(1);

        let mut room = area.height - title_h;
        let mut rows = fit(room);
        let paged = rows * cols < count;
        if paged {
            room -= MIN_H + gap;
            rows = fit(room);
        } else {
            rows = count.div_ceil(cols).max(1);
        }
        let per_page = rows * cols;
        let pages = count.div_ceil(per_page).max(1);
        let page = page.min(pages - 1);
        let height = ((room + gap) / rows as f64 - gap).clamp(1., MAX_H);

        let grid_w = cols as f64 * (width + gap) - gap;
        let grid_h = rows as f64 * (height + gap) - gap;
        let x = area.x + (area.width - grid_w) / 2.;
        let top = area.y + area.height - (room - grid_h).max(0.) / 2.;
        let title = Rect::new(area.x, top - title_h, area.width, title_h);
        let games = (page * per_page..count)
            .take(per_page)
            .enumerate()
            .map(|(cell, game)| {
                let (row, col) = (cell / cols, cell % cols);
                let x = x + col as f64 * (width + gap);
                let y = title.y - height - row as f64 * (height + gap);
                (Rect::new(x, y, width, height), game)
            })
            .collect();
        let pager = paged.then(|| {
            let y = title.y - grid_h - gap - MIN_H;
            let w = (grid_w * 0.34).min(MAX_W);
            (
                Rect::new(x, y, w, MIN_H),
                Rect::new(x + w, y, grid_w - 2. * w, MIN_H),
                Rect::new(x + grid_w - w, y, w, MIN_H),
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

    pub fn hit(&self, p: Point) -> Option<Hit> {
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
