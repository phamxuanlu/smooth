//! Prices of gold, oil, shares and currencies: what the services answer, and how a price is written.
use crate::i18n::{decimal_comma, language_code};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Something the user follows. Symbols are those of Yahoo Finance, or `vn:` and one of vang.today for gold sold in Vietnam.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Watch {
    pub symbol: String,
    /// Empty for those the program knows itself, so that they are in the user's language.
    pub name: String,
    /// On the island, and not only in its panel.
    pub bar: bool,
}
pub const GOLD_VN: &str = "vn:SJL1L10";
pub const RINGS_VN: &str = "vn:SJ9999";
/// What is offered without a search.
pub const POPULAR: [&str; 16] = [GOLD_VN, RINGS_VN, "GC=F", "SI=F", "BZ=F", "CL=F", "^VNINDEX.VN", "^GSPC", "^IXIC", "^DJI", "^N225", "USDVND=X", "EURVND=X", "EURUSD=X", "BTC-USD", "ETH-USD"];
/// Yahoo answers for no more than 20 at once.
pub const AT_ONCE: usize = 15;
pub const MOST: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub symbol: String,
    pub price: f64,
    /// What a shop pays for it, where that differs.
    pub buy: Option<f64>,
    /// Since the day before, in percent.
    pub change: Option<f32>,
    pub currency: String,
    /// The last days, each value between 0 and 1.
    pub trail: Vec<f32>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub symbol: String,
    pub name: String,
    pub place: String,
}

pub fn is_symbol(s: &str) -> bool {
    let s = s.strip_prefix("vn:").unwrap_or(s);
    (1..=24).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"^=.-&_".contains(&b))
}

fn real(v: &Value) -> Option<f64> {
    v.as_f64().filter(|v| v.is_finite())
}
/// Yahoo's `spark` answer.
pub fn quotes(json: &str) -> Vec<Quote> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let one = |r: &Value| {
        let x = &r["response"][0];
        let (m, close) = (&x["meta"], &x["indicators"]["quote"][0]["close"]);
        let price = real(&m["regularMarketPrice"])?;
        let past: Vec<f64> = close.as_array().into_iter().flatten().filter_map(real).chain([price]).collect();
        let (low, high) = past.iter().fold((f64::MAX, f64::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
        Some(Quote {
            symbol: r["symbol"].as_str()?.into(),
            price,
            buy: None,
            change: real(&m["regularMarketChangePercent"]).map(|c| c as f32),
            currency: m["currency"].as_str().unwrap_or("").into(),
            trail: past.iter().map(|v| if high > low { ((v - low) / (high - low)) as f32 } else { 0.5 }).collect(),
        })
    };
    v["spark"]["result"].as_array().into_iter().flatten().filter_map(one).collect()
}
/// The answer of vang.today: what shops in Vietnam pay and ask for a tael.
pub fn gold(json: &str) -> Vec<Quote> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let one = |(k, x): (&String, &Value)| {
        let price = real(&x["sell"]).filter(|p| *p > 0.0)?;
        let before = real(&x["change_sell"]).map(|c| (c, price - c)).filter(|c| c.1 > 0.0);
        Some(Quote {
            symbol: format!("vn:{k}"),
            price,
            buy: real(&x["buy"]).filter(|p| *p > 0.0),
            change: before.map(|(c, b)| (c / b * 100.0) as f32),
            currency: x["currency"].as_str().unwrap_or("").into(),
            trail: vec![],
        })
    };
    v["prices"].as_object().into_iter().flatten().filter_map(one).collect()
}
/// Yahoo's answer to a search, without options and the like, of which there are thousands.
pub fn found(json: &str) -> Vec<Found> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let one = |q: &Value| {
        let s = |k: &str| q[k].as_str().unwrap_or("").trim().to_string();
        let kind = s("quoteType");
        let symbol = Some(s("symbol")).filter(|x| is_symbol(x) && !x.starts_with("vn:") && !matches!(kind.as_str(), "OPTION" | "MUTUALFUND"))?;
        let name = [s("longname"), s("shortname"), symbol.clone()].into_iter().find(|n| !n.is_empty())?;
        Some(Found { symbol, name, place: s("exchDisp") })
    };
    v["quotes"].as_array().into_iter().flatten().filter_map(one).collect()
}

/// `3,651.50`, `1.0704`, `26.500`: as many digits after the point as say something.
pub fn price(v: f64) -> String {
    number(v, digits(v))
}
fn digits(v: f64) -> usize {
    let size = v.abs();
    if size >= 10_000.0 || size >= 1000.0 && v.fract() == 0.0 {
        0
    } else if size >= 10.0 {
        2
    } else {
        4
    }
}
pub fn number(v: f64, digits: usize) -> String {
    match language_code() {
        _ if !decimal_comma() => written(v, digits, ',', '.'),
        "cs" | "fr" | "hu" | "pl" | "ru" => written(v, digits, '\u{a0}', ','),
        _ => written(v, digits, '.', ','),
    }
}
fn written(v: f64, digits: usize, between: char, point: char) -> String {
    let s = format!("{:.digits$}", v.abs());
    let (whole, rest) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = if v < 0.0 { "-".to_string() } else { String::new() };
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(between);
        }
        out.push(c);
    }
    if !rest.is_empty() {
        out.push(point);
        out.push_str(rest);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_prices() {
        let v = quotes(
            r#"{"spark":{"result":[
            {"symbol":"GC=F","response":[{"meta":{"currency":"USD","regularMarketPrice":3651.5,"regularMarketChangePercent":0.132},"indicators":{"quote":[{"close":[3600.0,null,3700.0]}]}}]},
            {"symbol":"USDVND=X","response":[{"meta":{"currency":"VND","regularMarketPrice":25990.0},"indicators":{"quote":[{}]}}]},
            {"symbol":"NONE","response":[{"meta":{}}]}],"error":null}}"#,
        );
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].price, v[0].change, &v[0].trail[..]), (3651.5, Some(0.132), &[0.0, 1.0, 0.515][..]));
        assert_eq!((v[1].change, &v[1].trail[..]), (None, &[0.5][..]));
        assert!(quotes("").is_empty() && quotes(r#"{"spark":{"result":null,"error":{}}}"#).is_empty());
    }
    #[test]
    fn reads_gold_in_vietnam() {
        let v = gold(r#"{"success":true,"prices":{"SJL1L10":{"name":"SJC 9999","buy":131500000,"sell":135500000,"change_buy":0,"change_sell":500000,"currency":"VND"},"X":{"sell":0}}}"#);
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].symbol.as_str(), v[0].price, v[0].buy), (GOLD_VN, 135.5e6, Some(131.5e6)));
        assert!((v[0].change.unwrap() - 0.37).abs() < 0.001);
    }
    #[test]
    fn a_search_leaves_out_options() {
        let v = found(
            r#"{"quotes":[{"symbol":"VNM.VN","shortname":"VIETNAM DAIRY","longname":"Vietnam Dairy Products","exchDisp":"VSE","quoteType":"EQUITY"},{"symbol":"FPTE","quoteType":"EQUITY"},
            {"symbol":"VNM270617P00017000","quoteType":"OPTION"},{"symbol":"a b","quoteType":"EQUITY"},{"quoteType":"EQUITY"}]}"#,
        );
        assert_eq!(v.iter().map(|f| (f.symbol.as_str(), f.name.as_str())).collect::<Vec<_>>(), [("VNM.VN", "Vietnam Dairy Products"), ("FPTE", "FPTE")]);
    }
    #[test]
    fn symbols() {
        assert!(POPULAR.iter().all(|s| is_symbol(s)));
        assert!(!["", "vn:", "a b", "x?y=1&z", "ą", "a/b"].iter().any(|s| is_symbol(s)));
    }
    #[test]
    fn prices_in_words() {
        let show = |v: &[f64]| v.iter().map(|v| written(*v, digits(*v), ',', '.')).collect::<Vec<_>>().join(" ");
        assert_eq!(show(&[3651.5, 1.0704, 25990.0, 1573.14, 53200.0, 50539.15, 80.63, 135.5e6, 999.0]), "3,651.50 1.0704 25,990 1,573.14 53,200 50,539 80.63 135,500,000 999.00");
        assert_eq!(written(-1234.56, 1, '.', ','), "-1.234,6");
    }
}
