//! Prices and headlines: what the islands and their panels show of the world outside.
use super::home::ago;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::{Align, TextStyle};
use smooth_core::color::{Color, Palette};
use smooth_core::config::Island;
use smooth_core::i18n::{percent, tr};
use smooth_core::markets::{number, price, Quote, Watch, GOLD_VN, RINGS_VN};
use smooth_core::news::{paper, Story};
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const HEAD: f32 = 44.0;
const ROW: f32 = 58.0;
/// No more than this fits on a bar next to other things.
const ON_BAR: usize = 4;

/// The names of those that are offered without a search.
pub fn known(symbol: &str) -> &'static str {
    match symbol {
        GOLD_VN => tr("SJC gold"),
        RINGS_VN => tr("SJC gold rings"),
        "GC=F" => tr("Gold"),
        "SI=F" => tr("Silver"),
        "BZ=F" => tr("Brent oil"),
        "CL=F" => tr("WTI oil"),
        "^VNINDEX.VN" => "VN-Index",
        "^GSPC" => "S&P 500",
        "^IXIC" => "Nasdaq",
        "^DJI" => "Dow Jones",
        "^N225" => "Nikkei 225",
        "USDVND=X" => "USD/VND",
        "EURVND=X" => "EUR/VND",
        "EURUSD=X" => "EUR/USD",
        "BTC-USD" => "Bitcoin",
        "ETH-USD" => "Ethereum",
        _ => "",
    }
}
pub fn name(w: &Watch) -> String {
    match known(&w.symbol) {
        _ if !w.name.is_empty() => w.name.clone(),
        "" => w.symbol.clone(),
        n => n.into(),
    }
}
/// What is on the island, as far as its price is known.
pub fn on_bar(st: &State) -> impl Iterator<Item = (&Watch, &Quote)> {
    st.cfg.markets.watch.iter().filter(|w| w.bar).filter_map(|w| Some((w, st.quote(&w.symbol)?))).take(ON_BAR)
}
/// A price for the bar: gold in Vietnam costs millions.
pub fn short(q: &Quote) -> String {
    if q.price < 1e7 {
        return price(q.price);
    }
    let m = q.price / 1e6;
    tr("{}M").replace("{}", &number(m, if (m * 10.0).fract().abs() < 1e-6 { 1 } else { 2 }))
}
pub fn change(q: &Quote) -> String {
    let Some(v) = q.change else { return String::new() };
    let v = if v.abs() < 0.005 { 0.0 } else { v };
    format!("{}{}", if v > 0.0 { "+" } else { "" }, percent(number(v as f64, 2)))
}
pub fn color(c: &Palette, q: &Quote) -> Color {
    match q.change {
        Some(v) if v >= 0.005 => c.good,
        Some(v) if v <= -0.005 => c.bad,
        _ => c.dim,
    }
}
/// The symbol, or where the price is from if that says nothing to anybody.
pub fn source(symbol: &str) -> &str {
    if symbol.starts_with("vn:") {
        "vang.today"
    } else {
        symbol
    }
}
/// Where to read more about it.
fn page(symbol: &str) -> String {
    match symbol.strip_prefix("vn:") {
        Some(_) => "https://www.vang.today/".into(),
        None => format!("https://finance.yahoo.com/quote/{}", smooth_core::search::encode(symbol)),
    }
}

/// The title of a panel, when it was last looked up, and the way to its settings.
fn head(ui: &mut Ui, a: &mut Rect, title: &str, right: &str) {
    let mut h = a.cut_top(HEAD);
    h.cut_bottom(HEAD - 32.0);
    ui.icon_button(h.cut_right(32.0).center(30.0, 30.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::World)));
    h.cut_right(8.0);
    let w = ui.p.measure(right, 12.0, 400) + 4.0;
    ui.right(right, h.cut_right(w), 12.0, 400, ui.c.faint);
    ui.text(title, h, 15.0, 600, ui.c.text);
}
fn nothing(ui: &mut Ui, mut a: Rect, glyph: char, chosen: bool) {
    let foot = a.cut_bottom(36.0);
    ui.empty(a, glyph, tr("Nothing to show yet"), "");
    if !chosen {
        ui.button(foot, None, tr("Choose sources"), Kind::Normal, Act::Open(What::Settings(Page::World)));
    }
}

pub fn markets_height(st: &State) -> f32 {
    PAD * 2.0 + HEAD + if st.quotes.is_empty() { 180.0 } else { st.cfg.markets.watch.len() as f32 * ROW }
}
pub fn markets(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let when = if st.quotes.is_empty() { String::new() } else { ago(st, st.quoted) };
    head(ui, &mut a, super::settings::island_name(Island::Markets), &when);
    if st.quotes.is_empty() {
        nothing(ui, a, g::MARKETS, !st.cfg.markets.watch.is_empty());
    } else {
        ui.out.body = Some((a, st.cfg.markets.watch.len() as f32 * ROW));
    }
}
pub fn markets_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for w in &st.cfg.markets.watch {
        let r = a.cut_top(ROW).inset(0.0, 3.0);
        ui.card(r);
        let mut q = r.inset(14.0, 8.0);
        let name = name(w);
        let Some(v) = st.quote(&w.symbol) else {
            ui.text(&name, q, 13.0, 400, c.dim);
            continue;
        };
        let (now, moved) = (price(v.price), change(v));
        let mut p = q.cut_right(104.0);
        ui.right(&now, p.cut_top(20.0), 13.5, 600, c.text);
        ui.right(&moved, p, 12.0, 600, color(&c, v));
        q.cut_right(10.0);
        if v.trail.len() > 1 {
            ui.p.chart(q.cut_right(84.0).inset(0.0, 6.0), &v.trail, 1.6, color(&c, v), true);
            q.cut_right(12.0);
        }
        ui.text(&name, q.cut_top(20.0), 13.0, 600, c.text);
        let sub = match v.buy {
            Some(b) => tr("Shops buy at {}").replace("{}", &price(b)),
            None if v.currency.is_empty() => w.symbol.clone(),
            None => format!("{} · {}", w.symbol, v.currency),
        };
        ui.text(&sub, q, 11.5, 400, c.faint);
        ui.spot(r, &name, 16.0, Act::Url(page(&w.symbol))).detail = format!("{now} {moved}");
    }
}

/// The height of a title, up to three lines, and of the whole story.
fn story_height(sh: &Shared, s: &Story, w: f32) -> (f32, f32) {
    let text = sh.measure(&s.title, 13.5, 600, Some(w - 28.0)).1.ceil().clamp(18.0, 57.0);
    (text, text + 48.0)
}
pub fn news(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    head(ui, &mut a, tr("News"), "");
    if st.stories.is_empty() {
        return nothing(ui, a, g::NEWS, !st.cfg.news.papers.is_empty());
    }
    let sh = ui.p.shared();
    let all: f32 = st.stories.iter().map(|s| story_height(sh, s, a.w).1).sum();
    ui.out.body = Some((a, all));
}
pub fn news_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for s in &st.stories {
        let (text, h) = story_height(ui.p.shared(), s, a.w);
        let r = a.cut_top(h).inset(0.0, 3.0);
        // There can be hundreds.
        if !ui.p.sees(r) {
            ui.spot(r, &s.title, 16.0, Act::Url(s.link.clone()));
            continue;
        }
        ui.card(r);
        let mut q = r.inset(14.0, 9.0);
        let mut top = q.cut_top(18.0);
        if s.at > 0 {
            ui.right(&ago(st, s.at), top.cut_right(90.0), 11.5, 400, c.faint);
        }
        let from = paper(&s.feed);
        ui.text(&from, top, 11.5, 600, c.accent);
        ui.p.text(&s.title, rect(q.x, q.y + 3.0, q.w, text), TextStyle { size: 13.5, weight: 600, align: Align::Left, color: c.text, wrap: true });
        ui.spot(r, &s.title, 16.0, Act::Url(s.link.clone())).detail = from;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::markets::POPULAR;
    fn quote(price: f64, change: f32) -> Quote {
        Quote { symbol: "x".into(), price, buy: None, change: Some(change), currency: String::new(), trail: vec![] }
    }
    #[test]
    fn what_is_offered_has_a_name() {
        assert!(POPULAR.iter().all(|s| !known(s).is_empty()));
        assert_eq!(name(&Watch { symbol: "FPT.VN".into(), ..Default::default() }), "FPT.VN");
        assert_eq!(name(&Watch { symbol: "GC=F".into(), name: "Mine".into(), bar: false }), "Mine");
    }
    #[test]
    fn a_change_too_small_to_see_is_none() {
        assert!(!change(&quote(1.0, -0.001)).contains('-'));
        assert!(change(&quote(1.0, 0.2)).contains('+') && change(&quote(1.0, -0.2)).contains('-'));
    }
}
