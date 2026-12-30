//! All notifications, in a panel as high as the screen.
use super::home::ago;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::{Align, TextStyle};
use smooth_core::i18n::{pair, tr};
use smooth_core::rect;
use smooth_platform::notify::Note;

pub const W: f32 = 400.0;
const PAD: f32 = 18.0;
const GAP: f32 = 8.0;
/// Around the words of a card: the picture on the left, the cross on the right.
const LEFT: f32 = 56.0;
const RIGHT: f32 = 14.0;
/// The button for the older ones of the same sender.
const MORE: f32 = 32.0;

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

/// With others behind it, a card says so in a line of its own.
fn whole(sh: &Shared, st: &State, row: &NoteRow, w: f32) -> f32 {
    height(sh, &st.notes[row.i], w).1 + if row.group.is_some() { MORE } else { 0.0 }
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
        let all: f32 = st.note_rows().iter().map(|row| whole(sh, st, row, a.w) + GAP).sum();
        ui.out.body = Some((a, all - GAP));
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for row in st.note_rows() {
        let n = &st.notes[row.i];
        let text = height(ui.p.shared(), n, a.w).0;
        let r = a.cut_top(whole(ui.p.shared(), st, &row, a.w));
        a.cut_top(GAP);
        ui.card(r);
        ui.spot(r, &pair(n.whole_sender(), format!("{}. {}", n.title, n.body)), 14.0, Act::NoteOpen(n.id)).alt = super::note::about(st, n, false).unwrap_or(Act::None);
        ui.sender(n, rect(r.x + 12.0, r.y + 12.0, 32.0, 32.0));
        let close = rect(r.right() - 34.0, r.y + 6.0, 28.0, 28.0);
        if row.open || row.behind.is_empty() {
            ui.icon_button(close, g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
        } else {
            ui.icon_button(close, g::CLOSE, tr("Dismiss all"), Act::NotesDismiss(std::iter::once(n.id).chain(row.behind.iter().copied()).collect()));
        }
        ui.right(&ago(st, n.at), rect(r.right() - 100.0, r.y + 12.0, 62.0, 16.0), 11.5, 400, c.faint);
        ui.headline(&n.title, n.source.as_deref(), rect(r.x + LEFT, r.y + 10.0, r.w - LEFT - 104.0, 20.0), 13.0);
        ui.p.text(&words(n), rect(r.x + LEFT, r.y + 32.0, r.w - LEFT - RIGHT, text), TextStyle { size: 12.5, weight: 400, align: Align::Left, color: c.dim, wrap: true });
        if let Some(from) = row.group {
            let label = if row.open { tr("Only the newest").to_string() } else { format!("{} (+{})", tr("Show all of them"), row.behind.len()) };
            let w = ui.p.measure(&label, 12.0, 600).ceil() + 40.0;
            let b = rect(r.x + LEFT - 10.0, r.bottom() - MORE - 4.0, w.min(r.w - LEFT), 26.0);
            ui.p.icon(if row.open { g::UP } else { g::DOWN }, rect(b.right() - 26.0, b.y, 20.0, b.h), 10.0, c.dim);
            ui.text(&label, rect(b.x + 10.0, b.y, b.w - 36.0, b.h), 12.0, 600, c.dim);
            ui.spot(b, &label, 13.0, Act::Unfold(from)).detail = n.app.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};

    fn notes(n: u32) -> Vec<Note> {
        (1..=n)
            .map(|id| Note { id, app: "Mail".into(), aumid: String::new(), title: "Hi".into(), body: String::new(), at: 0, face: None, click: None, source: None, tray: None, asks: false })
            .collect()
    }

    #[test]
    fn many_notifications_do_not_push_the_button_to_clear_them_out_of_sight() {
        let easel = Easel::new();
        let mut st = state();
        let clear = |out: &Out| out.spots.iter().find(|s| matches!(s.act, Act::NotesClear)).map(|s| s.r);
        let ctx = screen(1080.0);
        assert!(clear(&easel.draw(&st, ctx, (W, ctx.h - 16.0), draw)).is_none(), "nothing to clear");
        st.notes = notes(5);
        let out = easel.draw(&st, ctx, (W, ctx.h - 16.0), draw);
        let (list, total) = out.body.unwrap();
        assert!(clear(&out).unwrap().bottom() <= list.y);
        assert!(clear(&easel.draw(&st, ctx, (list.w, total), body)).is_none(), "one is enough");
    }
    #[test]
    fn older_ones_of_a_sender_wait_behind_the_newest() {
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        st.notes = notes(5);
        assert_eq!(st.note_rows().len(), 5, "one sender needs no group");
        st.notes[1].app = "Clock".into();
        let shown = |st: &State| easel.draw(st, ctx, (W - 2.0 * PAD, 900.0), body).spots.iter().filter_map(|s| if let Act::NoteOpen(id) = s.act { Some(id) } else { None }).collect::<Vec<_>>();
        assert_eq!(shown(&st), [1, 2]);
        let all = easel.draw(&st, ctx, (W - 2.0 * PAD, 900.0), body).spots.into_iter().find_map(|s| if let Act::NotesDismiss(ids) = s.act { Some(ids) } else { None });
        assert_eq!(all, Some(vec![1, 3, 4, 5]), "what cannot be seen goes as well");
        st.unfolded = st.note_rows()[0].group.clone();
        assert_eq!(shown(&st), [1, 3, 4, 5, 2]);
    }
}
