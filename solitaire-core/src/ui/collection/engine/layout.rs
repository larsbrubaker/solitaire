//! Board coordinates are shared by drawing and pointer hit testing.
use super::*;
type Point = (f64, f64, f64);
impl Table {
    fn layout(&self) -> Vec<Layout> {
        let mut layout = self.g.layout.clone();
        let [w, h] = self.g.size;
        for a in &mut layout {
            // A stock lies square, as in the main games; its count is in the
            // status text.
            if self.kind(a.i) == "stock" && a.dx.abs() < 1. && a.dy.abs() < 1. {
                (a.dx, a.dy) = (0., 0.);
            }
            if a.flow.is_some() {
                continue;
            }
            if a.dy > 0. {
                a.fit.get_or_insert((h - a.y - 43.).max(0.));
            }
            if a.dx > 1. {
                a.fit_x.get_or_insert((w - a.x - 33.).max(0.));
            }
        }
        for group in layout
            .iter()
            .filter_map(|l| l.flow.clone())
            .collect::<std::collections::BTreeSet<_>>()
        {
            let mut row: Vec<_> = layout
                .iter_mut()
                .filter(|l| l.flow.as_ref() == Some(&group))
                .collect();
            let mut x = row[0].x;
            let gap = row[0].gap.unwrap_or(14.);
            let spread: f64 = row
                .iter()
                .map(|l| self.len(l.i).saturating_sub(1) as f64 * l.dx)
                .sum();
            let room = w - 8. - (x - 25.) - row.len() as f64 * 50. - (row.len() - 1) as f64 * gap;
            let squeeze = if spread > room {
                (room / spread).max(0.25)
            } else {
                1.
            };
            for l in &mut row {
                l.x = x;
                l.dx *= squeeze;
                x += 50. + self.len(l.i).saturating_sub(1) as f64 * l.dx + gap;
            }
        }
        layout
    }
    fn positions(&self, a: &Layout) -> Vec<Point> {
        let cs = &self.cards[a.i];
        if a.scatter {
            return cs.iter().map(|c| self.spots[c.id]).collect();
        }
        let start = cs.len().saturating_sub(a.fan_last.unwrap_or(cs.len()));
        let step = |c: &Card| {
            if c.up {
                a.dy
            } else {
                a.dy_down.unwrap_or(a.dy)
            }
        };
        let height: f64 = cs
            .iter()
            .take(cs.len().saturating_sub(1))
            .skip(start)
            .map(step)
            .sum();
        let squeeze = a
            .fit
            .filter(|&v| v > 0. && v < height)
            .map_or(1., |v| v / height);
        let gaps = cs.len().saturating_sub(start + 1) as f64;
        let dx = a
            .fit_x
            .filter(|&v| v > 0. && v < gaps * a.dx)
            .map_or(a.dx, |v| v / gaps);
        let (mut x, mut y) = (a.x, a.y);
        cs.iter()
            .enumerate()
            .map(|(i, c)| {
                let pt = (x, y, if a.turned { 90. } else { 0. });
                if i >= start {
                    x += dx;
                    y += step(c) * squeeze;
                }
                pt
            })
            .collect()
    }
    pub fn hit_test(&self, x: f64, y: f64) -> Option<(usize, Option<usize>)> {
        let inside = |(cx, cy, angle): Point| {
            let (s, c) = angle.to_radians().sin_cos();
            let (dx, dy) = (x - cx, y - cy);
            (dx * c + dy * s).abs() <= 25. && (dy * c - dx * s).abs() <= 35.
        };
        let mut slot = None;
        for a in self.layout().iter().rev() {
            for (i, pt) in self.positions(a).into_iter().enumerate().rev() {
                if inside(pt) {
                    return Some((a.i, Some(i)));
                }
            }
            if slot.is_none() && !a.no_slot && inside((a.x, a.y, if a.turned { 90. } else { 0. })) {
                slot = Some((a.i, None));
            }
        }
        slot
    }
}
impl Hand {
    pub fn board(&self, stats: &Value) -> Board {
        let t = &self.t;
        let g = t.g;
        let mut b = Board {
            title: &g.title,
            rules: &g.rules,
            size: g.size,
            seed: deal_id(t.seed),
            done: t.done(),
            undo: self.undo.len(),
            labels: g.labels.clone(),
            option: g.options.first().map_or("", |o| &o.label),
            choices: g
                .options
                .iter()
                .flat_map(|o| &o.choices)
                .enumerate()
                .map(|(i, (name, _))| (name.as_str(), i == t.opt))
                .collect(),
            buttons: g
                .buttons
                .iter()
                .enumerate()
                .map(|(i, name)| (name.as_str(), t.enabled(i)))
                .collect(),
            ..Board::default()
        };
        let mut marks = vec![];
        if matches!(t.id(), "gaps" | "moms") {
            for i in t.kept() {
                marks.push((i, 1, "m-placed"));
            }
        }
        if let Some((p, ms)) = &self.selection {
            for &m in ms {
                marks.push(if *p == m.to {
                    (m.from, m.n, "m-option")
                } else {
                    (m.to, 1, "m-option")
                });
            }
            marks.push((*p, if *p == ms[0].from { ms[0].n } else { 1 }, "m-chosen"));
        } else if let Some((m, _)) = &self.offer {
            marks.push((m.to, 1, "m-offer"));
        } else if !b.done {
            match t.id() {
                "moms" | "gaps" | "accordion" => {
                    for m in t.legal() {
                        let p = if t.id() == "accordion" { m.from } else { m.to };
                        if !marks.iter().any(|r| r.0 == p) {
                            marks.push((p, 1, "m-live"));
                        }
                    }
                }
                "clock" => marks.push((
                    t.at("pile0") + t.top(t.at("hand")).map_or(13, |c| c.r) - 1,
                    1,
                    "m-next",
                )),
                "spoilt" => {
                    if let Some(c) = t.top(t.at("hand")) {
                        marks.push((t.home(c), 1, "m-next"));
                    }
                }
                _ => {}
            }
        }
        for a in t.layout() {
            let pts = t.positions(&a);
            let slot = (a.x, a.y, if a.turned { 90. } else { 0. });
            if !a.no_slot {
                b.cards.push((slot.0, slot.1, slot.2, 0, 0));
            }
            for (i, &(x, y, angle)) in pts.iter().enumerate() {
                if !a.scatter && pts.get(i + 1) == Some(&pts[i]) {
                    continue;
                }
                let c = t.cards[a.i][i];
                b.cards
                    .push((x, y, angle, if c.up { c.r as i8 } else { -1 }, c.s));
            }
            for &(i, n, class) in &marks {
                if i == a.i {
                    let &(x, y, angle) = pts.last().unwrap_or(&slot);
                    let &(u, v, _) = pts.get(pts.len().saturating_sub(n)).unwrap_or(&slot);
                    b.rings.push((u, v, x, y, angle, class.into()));
                }
            }
        }
        self.describe(&mut b, stats);
        b
    }
}
