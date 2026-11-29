//! A pane header: the title (with a dim parent folder) and badges, or an error notice in
//! place of the badges, over a hairline. A lead chevron sits left of the title: `‹` is Back in the compact tier, and in the
//! medium tier `‹` hides the list and `›` shows it.

use std::cell::RefCell;
use std::ops::Range;

use fmc::theme::Palette;
use opentui::prelude::*;

use super::styled::{Measure, Seg, color, content, width};

/// The text between two breadcrumb segments. Since v0.19.0.
const CRUMB_SEP: &str = " › ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeKind {
    Pill,
    Quiet,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub text: String,
    pub kind: BadgeKind,
}

impl Badge {
    pub fn quiet(text: &str) -> Self {
        Self { text: text.into(), kind: BadgeKind::Quiet }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeaderState {
    pub title: String,
    pub parent: Option<String>,
    pub badges: Vec<Badge>,
    pub focused: bool,
    pub notice: Option<String>,
    /// The chevron left of the title: `‹` goes Back in compact; in medium `‹` hides the list and `›` shows it.
    pub lead: Option<String>,
    /// The folder's breadcrumb, from the browsed root down, which replaces the title and the parent. The last segment is
    /// the folder itself. Since v0.19.0.
    pub trail: Option<Vec<String>>,
}

impl HeaderState {
    pub fn title_segments(&self, p: &Palette) -> Vec<Seg> {
        let mut parts = Vec::new();
        if let Some(parent) = &self.parent {
            parts.push(Seg::new(parent.clone(), p.dim));
        }
        let title = Seg::new(self.title.clone(), if self.focused { p.text } else { p.muted });
        parts.push(if self.focused { title.bold() } else { title });
        parts
    }

    pub fn badge_segments(&self, p: &Palette) -> Vec<Seg> {
        if let Some(notice) = &self.notice {
            return vec![Seg::new(notice.clone(), p.error).bold()];
        }
        let mut segments = Vec::new();
        for badge in &self.badges {
            if !segments.is_empty() {
                segments.push(Seg::plain(" "));
            }
            segments.push(match badge.kind {
                BadgeKind::Pill => Seg::new(format!(" {} ", badge.text), p.accent_ink).on(p.accent).bold(),
                BadgeKind::Quiet => Seg::new(badge.text.clone(), p.dim),
            });
        }
        segments
    }
}

/// The breadcrumb as the title shows it in `room` cells: the segments that fit, from the last one back, behind a `…` when
/// the first are cut. Returns the segments, and each shown folder's index in `names` with its cells. Since v0.19.0.
pub fn trail_segments(
    names: &[String],
    focused: bool,
    room: usize,
    p: &Palette,
    measure: Measure<'_>,
) -> (Vec<Seg>, Vec<(usize, Range<usize>)>) {
    let last = names.len().saturating_sub(1);
    let widths: Vec<usize> = names.iter().map(|name| measure(name)).collect();
    let sep = measure(CRUMB_SEP);
    let ellipsis = measure("…");
    // The cells from `start` on, with the `…` and its separator ahead of them when `start` is past the first segment.
    let width_from = |start: usize| {
        let names_width: usize = widths[start..].iter().sum();
        let separators = sep * (names.len() - start).saturating_sub(1);
        names_width + separators + if start > 0 { ellipsis + sep } else { 0 }
    };
    let start = (0..names.len()).find(|&start| width_from(start) <= room).unwrap_or(last);
    let mut segments = Vec::new();
    let mut cells = Vec::new();
    let mut at = 0;
    if start > 0 {
        segments.push(Seg::new("…", p.dim));
        segments.push(Seg::new(CRUMB_SEP, p.dim));
        at += ellipsis + sep;
    }
    for (index, name) in names.iter().enumerate().skip(start) {
        if index > start {
            segments.push(Seg::new(CRUMB_SEP, p.dim));
            at += sep;
        }
        segments.push(match (index == last, focused) {
            (true, true) => Seg::new(name.clone(), p.text).bold(),
            (true, false) => Seg::new(name.clone(), p.muted),
            (false, _) => Seg::new(name.clone(), p.dim),
        });
        cells.push((index, at..at + widths[index]));
        at += widths[index];
    }
    (segments, cells)
}

pub struct PaneHeader {
    pub root: View,
    lead: Text,
    title: Text,
    badges: Text,
    /// The breadcrumb segments the last paint shows, each with its index in the trail and its cells. Since v0.19.0.
    crumbs: RefCell<Vec<(usize, Range<usize>)>>,
}

impl PaneHeader {
    pub fn new(app: &App) -> Self {
        let root = View::new(app)
            .height(2)
            .width(Length::percent(100.0))
            .row()
            .shrink(0.0)
            .padding_x(1)
            .border_sides(Sides::BOTTOM);
        let lead = Text::new(app, "").height(1).shrink(0.0).wrap(WrapMode::None).selectable(false).visible(false);
        let title =
            Text::new(app, "").height(1).grow(1.0).shrink(1.0).min_width(0).wrap(WrapMode::None).selectable(false);
        let badges =
            Text::new(app, "").height(1).shrink(0.0).margin_edge(Edge::Left, 1).wrap(WrapMode::None).selectable(false);
        root.add(&lead).add(&title).add(&badges);
        Self { root, lead, title, badges, crumbs: RefCell::new(Vec::new()) }
    }

    /// The breadcrumb segment at screen column `x`, or `None` outside the segments. Since v0.19.0.
    pub fn crumb_at(&self, x: u16) -> Option<usize> {
        let left = self.title.rect().screen_x;
        let at = (f64::from(x) - left).floor();
        if at < 0.0 {
            return None;
        }
        let at = at as usize;
        self.crumbs.borrow().iter().find(|(_, cells)| cells.contains(&at)).map(|(index, _)| *index)
    }

    /// Runs `handler` on a press on the lead chevron.
    pub fn on_lead_press(&self, handler: impl FnMut(&mut Cx<'_>, &MouseEvent) + 'static) {
        self.lead.on_mouse(handler);
    }

    /// Runs `handler` on a press on the title. A one-cell chevron is hard to hit with a finger, so the title beside it
    /// is a target too; the handler decides which tier it acts in.
    pub fn on_title_press(&self, handler: impl FnMut(&mut Cx<'_>, &MouseEvent) + 'static) {
        self.title.on_mouse(handler);
    }

    /// Draws the header in `pane` cells: the title takes what the lead and the badges leave, and a breadcrumb is cut to
    /// fit it. Since v0.19.0.
    pub fn paint(&self, state: &HeaderState, p: &Palette, measure: Measure<'_>, pane: usize) {
        self.root.border_color(color(p.border));
        self.lead.visible(state.lead.is_some());
        let mut lead_cells = 0;
        if let Some(lead) = &state.lead {
            // The chevron is accent text with two columns after it: one column ran it into the title.
            self.lead.set_text(content(&[Seg::new(format!("{lead}  "), p.accent)], p.text));
            lead_cells = measure(lead) + 2;
        }
        // The badges sit one cell after the title, and the header pads each side by one.
        let badges = width(&state.badge_segments(p), measure);
        let room = pane.saturating_sub(2 + lead_cells + if badges > 0 { badges + 1 } else { 0 });
        let title = match &state.trail {
            Some(names) => {
                let (segments, cells) = trail_segments(names, state.focused, room, p, measure);
                *self.crumbs.borrow_mut() = cells;
                segments
            }
            None => {
                self.crumbs.borrow_mut().clear();
                state.title_segments(p)
            }
        };
        self.title.set_text(content(&title, p.text));
        self.badges.set_text(content(&state.badge_segments(p), p.text));
    }
}

#[cfg(test)]
#[path = "header_tests.rs"]
mod tests;
