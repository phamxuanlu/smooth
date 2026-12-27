//! The pill's main panel: music, timer, things kept, the day.
use super::bar::{greeting, music_color};
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Home;
use smooth_core::date::{clock, countdown, minutes};
use smooth_core::i18n::{capital, long_date, tr, weekday_short};
use smooth_core::lunar::Lunar;
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};

const W: f32 = 456.0;
const PAD: f32 = 18.0;
const LIST: f32 = 186.0;

fn tabs(st: &State) -> Vec<Tab> {
    let h = &st.cfg.home;
    [(h.stash, Tab::Stash), (h.todo, Tab::Todo)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
}
/// The tab on show; the chosen one may have been switched off.
fn tab(st: &State) -> Option<Tab> {
    let t = tabs(st);
    t.iter().copied().find(|x| *x == st.tab).or(t.first().copied())
}
fn weeks(st: &State, month: bool) -> usize {
    if !month {
        return 1;
    }
    let first = smooth_core::date::Date::new(st.day.y, st.day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7)
}
/// How high a week is, and the line about the chosen day below.
fn week_height(st: &State) -> (f32, f32) {
    if st.cfg.home.lunar {
        (46.0, 24.0)
    } else {
        (40.0, 0.0)
    }
}

/// What is shown: what was chosen for Home, or only the calendar.
fn parts(st: &State, day: bool) -> (Home, Option<Tab>) {
    let h = &st.cfg.home;
    if day {
        (Home { media: false, timer: false, calendar: true, ..h.clone() }, None)
    } else {
        (h.clone(), tab(st))
    }
}

/// What there is room for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plan {
    h: f32,
    list: f32,
    month: bool,
    events: usize,
}
/// On a low screen the list gets shorter first, then the plans of the day, and at last the month becomes a week.
fn plan(st: &State, room: f32, day: bool) -> Plan {
    let (h, tab) = parts(st, day);
    let mut y = PAD + 50.0 + 12.0;
    if h.media && st.track.is_some() {
        y += 116.0 + 10.0;
    }
    if h.timer {
        y += 52.0 + 10.0;
    }
    let lists = tab.is_some();
    let (full, least) = if lists { (LIST, 100.0) } else { (0.0, 0.0) };
    if lists {
        y += 36.0 + 10.0 + 10.0;
    }
    let events = st.agenda(st.day).len().min(4);
    let with = |month: bool, events: usize| {
        let (week, line) = week_height(st);
        let below = if h.calendar { 34.0 + 22.0 + weeks(st, month) as f32 * week + line + 8.0 + events.max(1) as f32 * 40.0 + 8.0 + 40.0 + PAD - 4.0 } else { 0.0 };
        let list = (room - y - below).clamp(least, full);
        Plan { h: y + list + below, list, month, events }
    };
    let tries = [st.month, false].into_iter().flat_map(|m| (events.min(1)..=events).rev().map(move |e| (m, e)));
    let mut last = with(false, events.min(1));
    for (m, e) in tries {
        let p = with(m, e);
        if p.h <= room {
            return p;
        }
        last = p;
    }
    last
}

pub fn size(st: &State, ctx: Ctx, day: bool) -> (f32, f32) {
    let room = ctx.h - 24.0;
    (W, plan(st, room, day).h.min(room))
}

pub fn draw(ui: &mut Ui, day: bool) {
    let (st, c) = (ui.st, ui.c);
    let (h, tab) = parts(st, day);
    let plan = plan(st, ui.p.area().h, day);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(50.0);
    a.cut_top(12.0);
    let set = head.cut_right(36.0);
    ui.icon_button(set.center(34.0, 34.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    if let Some(r) = st.update.newer() {
        let b = head.cut_right(36.0).center(30.0, 30.0);
        ui.p.fill(b, 15.0, c.accent.alpha(0.18));
        ui.p.icon(g::DOWNLOAD, b, 14.0, c.accent);
        ui.spot(b, &tr("Update to {}").replace("{}", &r.version.to_string()), 15.0, Act::Open(What::Update));
        head.cut_right(8.0);
    }
    let time = st.clock(minutes(st.now));
    let w = ui.p.measure(&time, 30.0, 600) + 6.0;
    ui.right(&time, head.cut_right(w), 30.0, 600, c.text);
    head.cut_right(10.0);
    ui.text(&greeting(st), rect(head.x, head.y + 2.0, head.w, 26.0), 19.0, 600, c.text);
    ui.text(&capital(&long_date(st.today())), rect(head.x, head.y + 28.0, head.w, 18.0), 12.5, 400, c.dim);

    if h.media && st.track.is_some() {
        media(ui, a.cut_top(116.0));
        a.cut_top(10.0);
    }
    if h.timer {
        timer(ui, a.cut_top(52.0));
        a.cut_top(10.0);
    }
    if let Some(on) = tab {
        let items: Vec<_> = tabs(st)
            .into_iter()
            .map(|t| {
                let (name, n) = match t {
                    Tab::Stash => (tr("Stash"), 0),
                    Tab::Todo => (tr("To do"), st.todos.iter().filter(|t| !t.done).count()),
                };
                (if n > 0 { format!("{name}  {n}") } else { name.to_string() }, t == on, Act::Tab(t))
            })
            .collect();
        ui.segments(a.cut_top(36.0), &items);
        a.cut_top(10.0);
        let mut list = a.cut_top(plan.list);
        a.cut_top(10.0);
        if on == Tab::Todo {
            ui.field(list.cut_bottom(36.0), Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.0);
            list.cut_bottom(6.0);
        }
        let rows = rows(st, on);
        if rows == 0 {
            match on {
                Tab::Stash => ui.empty(list, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you")),
                Tab::Todo => ui.empty(list, g::TODO, tr("All done"), tr("Write down what you must not forget")),
            }
        } else {
            let extra = if on == Tab::Todo { 0.0 } else { 34.0 };
            ui.out.body = Some((list, rows as f32 * row_height(on) + extra));
        }
    }
    if h.calendar {
        calendar(ui, a, plan);
    }
}

fn player_target(st: &State, source: &str) -> Option<Act> {
    if source.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    if let Some(id) = smooth_core::tasks::media_owner(source, windows) {
        return Some(Act::App(id.to_owned()));
    }
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let idx = smooth_core::tasks::match_app(source, source, &apps)?;
    Some(Act::Launch(st.apps[idx].id.clone()))
}

fn media(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    let open = player_target(st, &t.app);
    ui.p.fill_gradient(r, 18.0, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.07))], true);
    let mut a = r.inset(12.0, 12.0);
    let cover = a.cut_left(92.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 13.0, 1.0),
        None => {
            ui.p.fill(cover, 13.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(44.0, 44.0));
        }
    }
    if let Some(act) = &open {
        let s = ui.spot(cover, tr("Open"), 13.0, act.clone());
        s.detail = t.title.clone();
    }
    a.cut_left(14.0);
    let mut top = a.cut_top(40.0);
    if t.sources > 1 {
        let b = top.cut_right(30.0);
        ui.icon_button(rect(b.x, b.y, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(smooth_platform::media::Cmd::Other));
    }
    let artist = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
    ui.text(&t.title, rect(top.x, top.y, top.w, 21.0), 14.5, 600, c.text);
    ui.text(artist, rect(top.x, top.y + 20.0, top.w, 18.0), 12.5, 400, c.dim);
    if let Some(act) = open {
        let tw = ui.p.measure(&t.title, 14.5, 600).max(ui.p.measure(artist, 12.5, 400));
        let hit = rect(top.x - 4.0, top.y, (tw + 8.0).min(top.w + 4.0), top.h);
        let s = ui.spot(hit, tr("Open"), 8.0, act);
        s.detail = t.title.clone();
    }
    let mut keys = a.cut_bottom(32.0);
    let now = t.now();
    if t.duration > 0.0 {
        let line = rect(a.x, a.y + 3.0, a.w, 14.0);
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = (now / t.duration) as f32;
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, tint);
        if t.can_seek {
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, tint.mix(c.text, 0.3));
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
        let w = 56.0;
        ui.text(&countdown(now as i64), keys.cut_left(w), 11.5, 400, c.dim);
        ui.right(&countdown(t.duration as i64), keys.cut_right(w), 11.5, 400, c.dim);
    }
    use smooth_platform::media::Cmd;
    transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let m = keys.center(128.0, 32.0);
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| rect(m.x + x, m.y, 32.0, 32.0));
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
        let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

fn timer(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(10.0, 9.0);
    if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        let ring = a.cut_left(34.0);
        ui.p.ring(ring.cx(), ring.cy(), 13.0, 3.2, left / t.total.max(1) as f32, c.accent, c.track);
        a.cut_left(10.0);
        ui.text(&countdown(left.ceil() as i64), a.cut_left(86.0), 20.0, 600, c.text);
        ui.icon_button(a.cut_right(34.0), g::CLOSE, tr("End"), Act::TimerStop);
        a.cut_right(4.0);
        let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.icon_button(a.cut_right(34.0), gl, l, Act::TimerPause);
        ui.text(if t.focus { tr("Focus: alerts are quiet") } else { tr("Timer") }, a, 12.5, 400, c.dim);
        return;
    }
    let focus = a.cut_right(118.0);
    let m = st.cfg.home.focus_minutes;
    ui.button(focus, Some(g::FOCUS), &format!("{} {m}", tr("Focus")), Kind::Primary, Act::Focus);
    a.cut_right(8.0);
    for n in [15, 5] {
        ui.button(a.cut_right(if n > 9 { 62.0 } else { 55.0 }), None, &format!("{n} {}", tr("min")), Kind::Normal, Act::Timer(n * 60)).label = format!("{} {n} {}", tr("Timer"), tr("min"));
        a.cut_right(6.0);
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.p.icon(g::TIMER, a.cut_left(20.0), 15.0, c.dim);
    a.cut_left(6.0);
    ui.edit(a, Field::Timer, tr("Timer: 1h 30…"), 13.0);
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => st.todos.len(),
    }
}
fn row_height(t: Tab) -> f32 {
    match t {
        Tab::Stash => 46.0,
        Tab::Todo => 36.0,
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} {}", s / 60, tr("min")),
        3600..=86399 => format!("{} {}", s / 3600, tr("h")),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days"),
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = tab(st) else { return };
    let mut a = ui.p.area();
    let h = row_height(t);
    match t {
        Tab::Stash => {
            for i in &st.stash.items {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let title = super::clips::title(i);
                let sub = if matches!(i.kind, StashKind::Code { .. }) { super::clips::about(i) } else { String::new() };
                let s = ui.spot(hit, &format!("{}: {title}", tr("Copy")), 12.0, Act::StashCopy(i.id));
                s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
                s.take = Some(i.id);
                r.cut_left(6.0);
                super::clips::tile(ui, i, r.cut_left(34.0).center(34.0, 34.0), 9.0);
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::StashDelete(i.id));
                if i.pinned {
                    ui.p.icon(g::PIN, r.cut_right(20.0), 12.0, c.accent);
                }
                ui.right(&ago(st, i.at), r.cut_right(58.0), 11.5, 400, c.faint);
                r.cut_right(8.0);
                if sub.is_empty() {
                    ui.text(&title, r, 13.0, 400, c.text);
                } else {
                    ui.text(&title, rect(r.x, r.y + 5.0, r.w, 20.0), 14.0, 600, c.text);
                    ui.text(&sub, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
            let [more, clear] = a.center(a.w.min(340.0), 28.0).columns(2, 8.0)[..] else { return };
            ui.button(more, None, tr("Show everything"), Kind::Quiet, Act::Open(What::Clips));
            ui.button(clear, None, tr("Clear everything"), Kind::Quiet, Act::StashClear);
        }
        Tab::Todo => {
            for (i, t) in st.todos.iter().enumerate() {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let s = ui.spot(hit, &t.text, 10.0, Act::TodoDone(i));
                s.role = Role::Toggle(t.done);
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.faint);
                }
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::TodoDelete(i));
                ui.text(&t.text, r, 13.0, 400, if t.done { c.faint } else { c.text });
            }
        }
    }
}

fn calendar(ui: &mut Ui, mut a: Rect, plan: Plan) {
    let (st, c) = (ui.st, ui.c);
    let (month, lunar) = (plan.month, st.cfg.home.lunar);
    let (week_h, line) = week_height(st);
    let monday = st.cfg.general.week_starts_monday;
    let today = st.today();
    let mut head = a.cut_top(34.0);
    let step = |n: i64| Act::Day(if month { st.day.add_months(n as i32) } else { st.day.add(n * 7) });
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = smooth_core::i18n::month_year(st.day);
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(st.month);
    ui.p.icon(g::DOWN, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 14.0, 600, c.text);

    let first = if month { smooth_core::date::Date::new(st.day.y, st.day.m, 1) } else { st.day }.week_start(monday);
    let names = a.cut_top(22.0).columns(7, 4.0);
    for (i, r) in names.into_iter().enumerate() {
        ui.center(weekday_short(first.add(i as i64).weekday()).trim_end_matches('.'), r, 11.5, 400, c.faint);
    }
    for week in 0..weeks(st, month) {
        for (i, r) in a.cut_top(week_h).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let q = if lunar { r.center(44.0, 43.0) } else { r.center(36.0, 36.0) };
            if on {
                ui.p.fill(q, 12.0, c.accent);
            } else if d == today {
                ui.p.stroke(q, 12.0, 1.5, c.accent);
            }
            let col = if on {
                c.on_accent
            } else if month && d.m != st.day.m {
                c.faint
            } else {
                c.text
            };
            let mut name = long_date(d);
            if lunar {
                let l = Lunar::of(d);
                name = format!("{name}, {}", tr("Lunar calendar: {}").replace("{}", &l.text()));
                ui.center(&d.d.to_string(), rect(q.x, q.y + 2.0, q.w, 19.0), 13.5, 600, col);
                // A month that begins says which one it is; the days of the new and the full moon stand out.
                let day = if l.d == 1 || d.d == 1 { format!("{}/{}", l.d, l.m) } else { l.d.to_string() };
                let col = match l.d {
                    _ if on => c.on_accent,
                    1 | 15 if !(month && d.m != st.day.m) => c.accent,
                    _ if month && d.m != st.day.m => c.faint,
                    _ => c.dim,
                };
                ui.center(&day, rect(q.x, q.y + 20.0, q.w, 13.0), 10.0, if l.d == 1 || l.d == 15 { 600 } else { 400 }, col);
            } else {
                ui.center(&d.d.to_string(), rect(q.x, q.y - 1.0, q.w, q.h - 4.0), 13.5, 600, col);
            }
            for k in 0..st.agenda(d).len().min(3) {
                let n = st.agenda(d).len().min(3) as f32;
                ui.p.circle(q.cx() + (k as f32 - (n - 1.0) / 2.0) * 5.0, q.bottom() - if lunar { 5.5 } else { 6.5 }, 1.7, if on { c.on_accent } else { c.accent });
            }
            ui.spot(q, &name, 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    if lunar {
        let l = Lunar::of(st.day);
        ui.text(&tr("Lunar calendar: {}").replace("{}", &l.text()), a.cut_top(line).inset(4.0, 0.0), 12.0, 400, c.dim);
    }
    a.cut_top(8.0);
    let list = st.agenda(st.day);
    if list.is_empty() {
        ui.text(tr("Nothing planned"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.dim);
    }
    for (i, (start, end, title, place, own)) in list.iter().take(plan.events).enumerate() {
        let mut r = a.cut_top(40.0).inset(0.0, 2.0);
        ui.p.fill(r, 11.0, c.card);
        let all_day = end - start >= 86400 || minutes(*start) == 0 && (own.is_some() || end > start && minutes(*end) == 0);
        let past = if all_day { st.day < today } else { *end.max(start) < st.now };
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        let when = if all_day { tr("All day").to_string() } else { clock(minutes(*start), st.h24()) };
        ui.text(&when, r.cut_left(62.0), 12.5, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        if i + 1 == plan.events && list.len() > plan.events {
            ui.right(&format!("+{}", list.len() - plan.events), r.cut_right(34.0).inset(6.0, 0.0), 12.0, 600, c.dim);
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
    a.cut_top(8.0);
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(a.cut_top(40.0), Field::Agenda, hint, Some(g::ADD), 13.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everything_fits_on_every_screen() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        for lunar in [true, false] {
            st.cfg.home.lunar = lunar;
            // Six weeks, and more plans than are shown.
            st.day = smooth_core::date::Date::new(2026, 8, 5);
            st.own = (0..6).map(|i| smooth_core::store::OwnEvent { title: "x".into(), start: st.day.at(600 + i) }).collect();
            // The least a screen of 768 leaves, with music playing as well.
            for room in (744 - 126..1400).step_by(7) {
                let p = plan(&st, room as f32, false);
                assert!(p.h <= room as f32, "{p:?} in {room}");
                assert_eq!(plan(&st, p.h, false), p, "painted as it was measured");
            }
            let p = plan(&st, 1000.0, false);
            assert!(p.month && p.list >= 100.0);
        }
    }
    #[test]
    fn the_clock_opens_the_calendar_whatever_home_shows() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let all = plan(&st, 1000.0, true);
        let h = &mut st.cfg.home;
        (h.media, h.timer, h.stash, h.todo, h.calendar) = (false, false, false, false, false);
        assert_eq!(plan(&st, 1000.0, true), all);
        assert!(all.month && all.h > 300.0 && plan(&st, 1000.0, false).h < 100.0);
    }
}
