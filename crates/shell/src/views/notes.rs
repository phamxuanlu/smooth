//! All notifications, in a panel as high as the screen.
use super::home::ago;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::{Align, TextStyle};
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_platform::notify::Note;

pub const W: f32 = 400.0;
const PAD: f32 = 18.0;
const GAP: f32 = 8.0;
/// Around the words of a card: the picture on the left, the cross on the right.
const LEFT: f32 = 56.0;
const RIGHT: f32 = 14.0;

fn words(n: &Note) -> String {
    if n.body.is_empty() {
        n.app.clone()
    } else {
        n.body.replace('\n', " ")
    }
}
/// The height of the words, up to four lines, and of the whole card.
fn height(sh: &Shared, n: &Note, w: f32) -> (f32, f32) {
    let text = sh.measure(&words(n), 12.5, 400, Some(w - LEFT - RIGHT)).1.ceil().clamp(17.0, 68.0);
    (text, (text + 44.0).max(58.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(34.0);
    a.cut_top(12.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    if !st.notes.is_empty() {
        let label = tr("Clear everything");
        let w = ui.p.measure(label, 13.0, 600) + 26.0;
        head.cut_right(6.0);
        ui.button(head.cut_right(w).center(w, 30.0), None, label, Kind::Quiet, Act::NotesClear);
        head.cut_right(6.0);
    }
    ui.text(tr("Notifications"), head, 19.0, 600, c.text);
    if st.notes_denied {
        ui.empty(rect(a.x, a.y, a.w, a.h - 40.0), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
        ui.button(rect(a.cx() - 80.0, a.cy() + 30.0, 160.0, 32.0), None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
    } else if st.notes.is_empty() {
        ui.empty(a, g::BELL, tr("No notifications"), tr("Enjoy the quiet"));
    } else {
        let sh = ui.p.shared();
        let all: f32 = st.notes.iter().map(|n| height(sh, n, a.w).1 + GAP).sum();
        ui.out.body = Some((a, all - GAP));
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for n in &st.notes {
        let (text, h) = height(ui.p.shared(), n, a.w);
        let r = a.cut_top(h);
        a.cut_top(GAP);
        ui.card(r);
        ui.spot(r, &format!("{}: {}. {}", n.app, n.title, n.body), 14.0, Act::NoteOpen(n.id));
        ui.sender(n, rect(r.x + 12.0, r.y + 12.0, 32.0, 32.0));
        ui.icon_button(rect(r.right() - 34.0, r.y + 6.0, 28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
        ui.right(&ago(st, n.at), rect(r.right() - 100.0, r.y + 12.0, 62.0, 16.0), 11.5, 400, c.faint);
        ui.text(&n.title, rect(r.x + LEFT, r.y + 10.0, r.w - LEFT - 104.0, 20.0), 13.0, 600, c.text);
        ui.p.text(&words(n), rect(r.x + LEFT, r.y + 32.0, r.w - LEFT - RIGHT, text), TextStyle { size: 12.5, weight: 400, align: Align::Left, color: c.dim, wrap: true });
    }
}
