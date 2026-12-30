//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use crate::layout::Place;
use crate::markets::{self, Watch};
use crate::news;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// What gets an icon of its own on the bar. `Profile`: windows that name themselves differently, as those of the
    /// profiles of a browser do.
    IconPer { App, Profile, Window }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, the icon of each app with its number, or also words.
    Detail { Rings, Icons, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    /// Memory, processor and disks in one.
    System,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Markets,
    News,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::System,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Markets,
        Island::News,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub markets: Markets,
    pub news: Papers,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    /// Where the user has put the islands, and how wide. Without any places they are a row in the middle.
    pub places: BTreeMap<Island, Place>,
    pub widths: BTreeMap<Island, f32>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    pub icon_per: IconPer,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    /// Switch an island on or off. The one for the whole computer takes the place of those it sums up.
    pub fn toggle_island(&mut self, i: Island) {
        if self.order.contains(&i) {
            return self.order.retain(|x| *x != i);
        }
        let parts = [Island::Disk, Island::Memory, Island::Cpu];
        let Some(at) = self.order.iter().position(|x| i == Island::System && parts.contains(x)) else { return self.order.push(i) };
        if let Some(p) = self.places.get(&self.order[at]).copied() {
            self.places.insert(i, p);
        }
        self.order[at] = i;
        self.order.retain(|x| !parts.contains(x));
    }
    /// Remember a row of islands, each with its left edge and width, on a screen of that width.
    pub fn keep(&mut self, row: &[(Island, f32, f32)], width: f32, margin: f32) {
        for (i, x, w) in row {
            self.places.insert(*i, Place::of(*x, *w, width, margin));
        }
        // The order follows, for when the row is in the middle again. Who is not on show keeps its turn.
        let mut row = row.to_vec();
        row.sort_by(|a, b| a.1.total_cmp(&b.1));
        let shown: Vec<Island> = row.iter().map(|r| r.0).filter(|i| self.order.contains(i)).collect();
        let mut next = shown.iter();
        for o in self.order.iter_mut().filter(|o| shown.contains(o)) {
            *o = *next.next().unwrap();
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    /// The days of the Vietnamese lunar calendar next to the others.
    pub lunar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub units: Units,
    /// The town on the bar.
    pub town: Option<Town>,
    /// The others, in the panel only.
    pub more: Vec<Town>,
}
impl WeatherCfg {
    /// More than this do not fit into the panel.
    pub const MOST: usize = 8;
    pub fn towns(&self) -> impl Iterator<Item = &Town> {
        self.town.iter().chain(&self.more)
    }
    pub fn add(&mut self, t: Town) {
        if self.towns().count() >= Self::MOST || self.towns().any(|x| x.same(&t)) {
            return;
        }
        match self.town {
            None => self.town = Some(t),
            Some(_) => self.more.push(t),
        }
    }
    /// When the one on the bar goes, the next takes its place.
    pub fn remove(&mut self, t: &Town) {
        self.more.retain(|x| !x.same(t));
        if self.town.as_ref().is_some_and(|x| x.same(t)) {
            self.town = (!self.more.is_empty()).then(|| self.more.remove(0));
        }
    }
    /// Puts a town on the bar, and the one that was there first among the others.
    pub fn lead(&mut self, t: &Town) {
        if let Some(i) = self.more.iter().position(|x| x.same(t)) {
            let t = self.more.remove(i);
            if let Some(was) = self.town.replace(t) {
                self.more.insert(0, was);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            places: BTreeMap::new(),
            widths: BTreeMap::new(),
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            icon_per: IconPer::App,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, lunar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { units: Units::Celsius, town: None, more: vec![] }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
/// The island with prices.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Markets {
    pub watch: Vec<Watch>,
}
impl Default for Markets {
    fn default() -> Self {
        let w = |s: &str, bar| Watch { symbol: s.into(), name: String::new(), bar };
        Self { watch: vec![w("GC=F", true), w("BZ=F", true), w("^GSPC", false), w("EURUSD=X", false), w("BTC-USD", false)] }
    }
}
impl Markets {
    pub fn follows(&self, symbol: &str) -> bool {
        self.watch.iter().any(|w| w.symbol == symbol)
    }
    pub fn follow(&mut self, symbol: &str, name: &str) {
        if !self.follows(symbol) {
            self.watch.push(Watch { symbol: symbol.into(), name: name.into(), bar: false });
        }
    }
}
/// The island with headlines.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Papers {
    /// Addresses of their feeds.
    pub papers: Vec<String>,
}
impl Default for Papers {
    fn default() -> Self {
        Self { papers: ["BBC News", "The Guardian"].iter().filter_map(|n| news::PAPERS.iter().find(|p| p.0 == *n)).map(|p| p.1.into()).collect() }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            markets: section(&t, "markets"),
            news: section(&t, "news"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.bar.places.retain(|_, p| p.off.is_finite());
        self.bar.widths.retain(|_, w| w.is_finite() && *w > 0.0);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        let more = std::mem::take(&mut self.weather.more);
        more.into_iter().for_each(|t| self.weather.add(t));
        let mut seen = std::collections::HashSet::new();
        self.markets.watch.retain(|w| markets::is_symbol(&w.symbol) && seen.insert(w.symbol.clone()));
        self.markets.watch.truncate(markets::MOST);
        let mut seen = std::collections::HashSet::new();
        self.news.papers.retain(|p| p.starts_with("https://") && seen.insert(p.clone()));
        self.news.papers.truncate(30);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_several_towns() {
        let town = |name: &str, lat| Town { name: name.into(), region: String::new(), lat, lon: 105.0 };
        let (a, b, c) = (town("A", 1.0), town("B", 2.0), town("C", 3.0));
        let mut w = WeatherCfg::default();
        for t in [&a, &b, &c, &b] {
            w.add(t.clone());
        }
        let names = |w: &WeatherCfg| w.towns().map(|t| t.name.as_str()).collect::<String>();
        assert_eq!(names(&w), "ABC");
        w.lead(&c);
        assert_eq!(names(&w), "CAB");
        w.remove(&c);
        assert_eq!(names(&w), "AB");
        let mut cfg = Config { weather: w.clone(), ..Default::default() };
        assert_eq!(Config::parse(&toml::to_string(&cfg).unwrap()).weather, w);
        // A file from before there could be several, and one somebody has written too much into.
        let old = "[weather]\nunits = \"celsius\"\n[weather.town]\nname = \"A\"\nregion = \"\"\nlat = 1.0\nlon = 105.0";
        assert_eq!(names(&Config::parse(old).weather), "A");
        cfg.weather.more = (0..20).map(|i| town("D", 10.0 + (i / 2) as f64)).collect();
        cfg.repair();
        assert_eq!(names(&cfg.weather), "ADDDDDDD");
        w.remove(&a);
        w.remove(&b);
        assert_eq!(names(&w), "");
    }
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn a_layout_of_ones_own_is_kept() {
        use Island::*;
        let mut c = Config::default();
        c.bar.order = vec![Status, Cpu, Pill, Github, Apps];
        c.bar.widths.insert(Apps, 400.0);
        c.bar.icon_per = IconPer::Window;
        // Without GitHub, for which there was no room.
        c.bar.keep(&[(Apps, 8.0, 400.0), (Pill, 860.0, 200.0), (Status, 1100.0, 200.0), (Cpu, 1800.0, 112.0)], 1920.0, 8.0);
        assert_eq!(c.bar.order, [Apps, Pill, Status, Github, Cpu]);
        assert_eq!(c.bar.places.len(), 4);
        assert_eq!(c.bar.places[&Cpu].x(112.0, 2560.0, 8.0), 2440.0);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.widths.insert(Pill, f32::NAN);
        c.repair();
        assert_eq!(c.bar.widths.len(), 1);
    }
    #[test]
    fn what_is_followed_is_kept_once() {
        let mut c = Config::default();
        c.markets.follow("FPT.VN", "FPT");
        c.markets.follow("FPT.VN", "other");
        c.markets.watch.push(Watch { symbol: "no good".into(), ..Default::default() });
        c.news.papers = vec!["https://a/rss".into(), "http://b/rss".into(), "https://a/rss".into()];
        c.repair();
        assert_eq!((c.markets.watch.len(), c.news.papers.len()), (6, 1));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // None at all is a choice too.
        c.markets.watch.clear();
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn one_island_takes_the_place_of_those_it_sums_up() {
        use Island::*;
        let mut b = Bar { order: vec![Apps, Disk, Memory, Cpu, Pill, Status], ..Default::default() };
        b.places.insert(Disk, Place { from: crate::layout::Anchor::Middle, off: 80.0 });
        b.toggle_island(System);
        assert_eq!((&b.order[..], b.places[&System].off), (&[Apps, System, Pill, Status][..], 80.0));
        // They can still stand next to it.
        b.toggle_island(Cpu);
        b.toggle_island(System);
        assert_eq!(b.order, [Apps, Pill, Status, Cpu]);
        b.order.pop();
        b.toggle_island(System);
        assert_eq!(b.order, [Apps, Pill, Status, System]);
    }
    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
