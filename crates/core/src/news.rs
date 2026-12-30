//! Headlines from the RSS and Atom feeds of newspapers.
use crate::date::Date;
use crate::toast::{attr, end_of_tag, plain};

/// Large newspapers whose feeds are known to work: name and address.
pub const PAPERS: [(&str, &str); 12] = [
    ("VnExpress", "https://vnexpress.net/rss/tin-noi-bat.rss"),
    ("Tuổi Trẻ", "https://tuoitre.vn/home.rss"),
    ("Thanh Niên", "https://thanhnien.vn/rss/home.rss"),
    ("Dân trí", "https://dantri.com.vn/rss/home.rss"),
    ("CafeF", "https://cafef.vn/home.rss"),
    ("BBC Tiếng Việt", "https://feeds.bbci.co.uk/vietnamese/rss.xml"),
    ("BBC News", "https://feeds.bbci.co.uk/news/world/rss.xml"),
    ("The Guardian", "https://www.theguardian.com/world/rss"),
    ("The New York Times", "https://rss.nytimes.com/services/xml/rss/nyt/World.xml"),
    ("Al Jazeera", "https://www.aljazeera.com/xml/rss/all.xml"),
    ("Deutsche Welle", "https://rss.dw.com/rdf/rss-en-top"),
    ("CNBC", "https://www.cnbc.com/id/100003114/device/rss/rss.html"),
];
/// Stories kept of one paper.
const EACH: usize = 20;
/// Those of one paper that count as its headlines.
const LEADS: usize = 3;

/// What a feed is called: the name of the paper, or where it comes from.
pub fn paper(url: &str) -> String {
    match PAPERS.iter().find(|p| p.1 == url) {
        Some(p) => p.0.into(),
        None => {
            let host = url.split("//").nth(1).unwrap_or(url).split(['/', '?', '#']).next().unwrap_or(url);
            host.strip_prefix("www.").unwrap_or(host).into()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Story {
    pub title: String,
    pub link: String,
    /// In UTC; 0 if the paper does not say.
    pub at: i64,
    /// The address of the feed.
    pub feed: String,
    /// Its turn in the feed: papers put first what matters most.
    pub turn: usize,
}

/// The stories of a feed, in its order.
pub fn stories(xml: &str, feed: &str) -> Vec<Story> {
    let mut out: Vec<Story> = vec![];
    let mut rest = xml;
    while let Some((name, start)) = ["item", "entry"].into_iter().filter_map(|n| Some((n, open(rest, n)?.0))).min_by_key(|x| x.1) {
        let Some((_, item, after)) = element(&rest[start..], name) else { break };
        rest = after;
        let words = |n: &str| element(item, n).map(|e| text(e.1)).filter(|t| !t.is_empty());
        let (Some(title), Some(link)) = (words("title"), link(item)) else { continue };
        if out.iter().any(|s| s.link == link) {
            continue;
        }
        let at = ["pubDate", "dc:date", "published", "updated"].iter().find_map(|n| moment(&words(n)?)).unwrap_or(0);
        out.push(Story { title, link, at, feed: feed.into(), turn: out.len() });
        if out.len() == EACH {
            break;
        }
    }
    out
}
/// Everything, newest first.
pub fn merge(feeds: impl IntoIterator<Item = Vec<Story>>) -> Vec<Story> {
    let mut seen = std::collections::HashSet::new();
    let mut v: Vec<Story> = feeds.into_iter().flatten().filter(|s| seen.insert(s.link.clone())).collect();
    v.sort_by_key(|s| (std::cmp::Reverse(s.at), s.turn));
    v
}
/// The first stories of every paper, by turns.
pub fn leads(all: &[Story]) -> Vec<&Story> {
    let mut v: Vec<&Story> = all.iter().filter(|s| s.turn < LEADS).collect();
    v.sort_by_key(|s| s.turn);
    v
}

/// Where a tag of that name starts, and what comes after the name.
fn open<'a>(s: &'a str, name: &str) -> Option<(usize, &'a str)> {
    let mut at = 0;
    loop {
        let i = at + s[at..].find('<')?;
        at = i + 1;
        if let Some(after) = s[at..].strip_prefix(name).filter(|a| a.starts_with(|c: char| c.is_whitespace() || matches!(c, '>' | '/'))) {
            return Some((i, after));
        }
    }
}
/// The first element of that name: its attributes, what is in it, and what follows.
fn element<'a>(s: &'a str, name: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let (_, after) = open(s, name)?;
    let end = end_of_tag(after)?;
    let (tag, inside) = (&after[..end], &after[end + 1..]);
    if tag.ends_with('/') {
        return Some((tag, "", inside));
    }
    let close = inside.find(&format!("</{name}>"))?;
    Some((tag, &inside[..close], &inside[close..]))
}
/// Only what a browser opens: feeds are written by others.
fn link(item: &str) -> Option<String> {
    let mut rest = item;
    while let Some((tag, inside, after)) = element(rest, "link") {
        rest = after;
        let to = match attr(tag, "href") {
            Some(h) if attr(tag, "rel").is_none_or(|r| r == "alternate") => h,
            Some(_) => continue,
            None => text(inside),
        };
        let web = ["https://", "http://"].iter().any(|p| to.starts_with(p));
        if web && !to.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"') {
            return Some(to);
        }
    }
    None
}
fn text(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix("<![CDATA[").and_then(|t| t.strip_suffix("]]>")).unwrap_or(s);
    // Some encode their words twice.
    plain(&plain(s)).replace("&nbsp;", " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `Sun, 27 Dec 2026 20:21:00 +0700`, `2026-12-27T13:31:07Z`, and what else is found in feeds.
pub fn moment(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.get(4..5) == Some("-") {
        let day = Date::parse(s.get(..10)?)?;
        let (time, zone) = s.get(11..).map_or(("0:00", ""), |t| t.split_at(t.find(['Z', '+', '-']).unwrap_or(t.len())));
        return Some(day.at(0) + clock(time)? - offset(zone));
    }
    let mut w = s.split([' ', ',']).filter(|w| !w.is_empty()).peekable();
    if w.peek()?.contains('/') {
        // Month first and without a zone: only seen in Vietnam, whose time it is.
        let d: Vec<i32> = w.next()?.split('/').map_while(|n| n.parse().ok()).collect();
        let [m, d, y] = d[..] else { return None };
        let mut t = clock(w.next()?)?;
        match w.next() {
            Some("PM") if t < 12 * 3600 => t += 12 * 3600,
            Some("AM") if t >= 12 * 3600 => t -= 12 * 3600,
            _ => {}
        }
        return Some(date(y, m, d)?.at(0) + t - 7 * 3600);
    }
    w.next_if(|x| x.starts_with(char::is_alphabetic));
    let d = w.next()?.parse().ok()?;
    let month = w.next()?.get(..3)?.to_ascii_lowercase();
    let m = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"].iter().position(|x| *x == month)? as i32 + 1;
    let y = w.next()?.parse().ok()?;
    let t = w.next().map_or(Some(0), clock)?;
    Some(date(if (0..100).contains(&y) { 2000 + y } else { y }, m, d)?.at(0) + t - w.next().map_or(0, offset))
}
fn date(y: i32, m: i32, d: i32) -> Option<Date> {
    // Also so that nothing overflows, whatever a feed says.
    let day = (1970..=9999).contains(&y).then(|| format!("{y:04}-{m:02}-{d:02}"))?;
    Date::parse(&day)
}
fn clock(s: &str) -> Option<i64> {
    let mut n = s.split([':', '.']).map(|x| x.parse::<i64>().ok());
    let (h, m, s) = (n.next()??, n.next()??, n.next().flatten().unwrap_or(0));
    ((0..24).contains(&h) && (0..60).contains(&m) && (0..=60).contains(&s)).then(|| h * 3600 + m * 60 + s)
}
/// Seconds ahead of UTC: `+0700`, `+07:00`, `+07`, `GMT`, `EST`.
fn offset(z: &str) -> i64 {
    let hours = match z {
        "EDT" => -4,
        "EST" | "CDT" => -5,
        "CST" | "MDT" => -6,
        "MST" | "PDT" => -7,
        "PST" => -8,
        _ => 0,
    };
    let Some(n) = z.strip_prefix(['+', '-']) else { return hours * 3600 };
    let n: String = n.chars().filter(char::is_ascii_digit).collect();
    let at = |a, b| n.get(a..b).and_then(|x: &str| x.parse::<i64>().ok()).unwrap_or(0);
    (at(0, 2) * 3600 + at(2, 4) * 60) * if z.starts_with('-') { -1 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times_of_all_papers() {
        let at = Date::new(2026, 12, 27).at(13 * 60 + 21);
        for s in [
            "Sun, 27 Dec 2026 20:21:00 +0700",
            "Sun, 27 Dec 26 20:21:00 +0700",
            "Sun, 27 Dec 2026 20:21:00 +07",
            "Sun, 27 Dec 2026 13:21:00 GMT",
            "27 Dec 2026 08:21 EST",
            "12/27/2026 8:21:00 PM",
            "2026-12-27T13:21:00Z",
            "2026-12-27T20:21:00.000+07:00",
        ] {
            assert_eq!(moment(s), Some(at), "{s}");
        }
        assert_eq!(moment("12/27/2026 12:05:00 AM"), Some(Date::new(2026, 12, 26).at(17 * 60 + 5)));
        for s in ["", "today", "Sun, 27", "31 Feb 2026 10:00", "1 Jan 2026 9000000000000000000:00", "13/40/2026 1:00", "2026-12-27T99:00Z", "1/2/2026", "1 Jan 2000000000 1:00", "ąąąąą-"] {
            assert_eq!(moment(s), None, "{s}");
        }
    }
    #[test]
    fn reads_the_kinds_of_feeds() {
        let rss = r#"<rss><channel><title>Paper</title><link>https://x.vn</link><items/>
            <item><title><![CDATA[ Giá vàng &#039;tăng&#039;  mạnh ]]></title><link><![CDATA[https://x.vn/a.htm]]></link><pubDate>Sun, 27 Dec 2026 20:21:00 +0700</pubDate></item>
            <item><title>Tom &amp; Jerry</title><link>https://x.vn/b?p=1&amp;q=2</link></item>
            <item><title>Again</title><link>https://x.vn/a.htm</link></item>
            <item><title>Runs a program</title><link>file:///C:/Windows/calc.exe</link></item>
            <item><title></title><link>https://x.vn/c</link></item></channel></rss>"#;
        let v = stories(rss, "f");
        assert_eq!(
            v.iter().map(|s| (s.title.as_str(), s.link.as_str(), s.turn)).collect::<Vec<_>>(),
            [("Giá vàng 'tăng' mạnh", "https://x.vn/a.htm", 0), ("Tom & Jerry", "https://x.vn/b?p=1&q=2", 1)]
        );
        assert!(v[0].at > 0 && v[1].at == 0);
        let atom = r#"<feed><entry a="b>c"><title type="html">Hi</title><link rel="self" href="https://x/self"/><link rel="alternate" href="https://x/1"/><updated>2026-12-27T13:21:00Z</updated></entry></feed>"#;
        assert_eq!(stories(atom, "f")[0].link, "https://x/1");
        let rdf = r#"<rdf:RDF><items><rdf:li/></items><item rdf:about="https://d/1"><title>D</title><link>https://d/1</link><dc:date>2026-12-27T13:21:00Z</dc:date></item></rdf:RDF>"#;
        assert_eq!((stories(rdf, "f").len(), stories(rdf, "f")[0].at > 0), (1, true));
    }
    #[test]
    fn the_newest_first_and_the_headlines_by_turns() {
        let s = |link: &str, at, turn| Story { title: link.into(), link: link.into(), at, feed: String::new(), turn };
        let all = merge([(0..5).map(|i| s(&format!("a{i}"), 100 - i as i64, i)).collect(), vec![s("b0", 98, 0), s("a0", 5, 1)]]);
        assert_eq!(all.iter().map(|s| s.link.as_str()).collect::<Vec<_>>(), ["a0", "a1", "b0", "a2", "a3", "a4"]);
        assert_eq!(leads(&all).iter().map(|s| s.link.as_str()).collect::<Vec<_>>(), ["a0", "b0", "a1", "a2"]);
    }
    #[test]
    fn papers_have_names() {
        assert_eq!((paper(PAPERS[0].1).as_str(), paper("https://www.example.com/rss?x=1").as_str(), paper("x").as_str()), ("VnExpress", "example.com", "x"));
    }
}
