//! Which title belongs to the video that plays.
//!
//! YouTube names the video under the pointer as soon as its preview starts, although the other one plays on, and does not
//! take that back afterwards. The length stays that of the video that really plays, so a new title counts only together
//! with a new length.

/// Title and length of one video come this close to each other, in either order. Seconds.
const TOGETHER: f64 = 3.0;

#[derive(Clone, Debug, Default)]
pub struct Playing {
    app: String,
    title: String,
    artist: String,
    length: f64,
    /// When the title was taken.
    titled: f64,
    /// Until when a title may follow the new length.
    until: f64,
    /// When a title came that did not seem to belong here.
    held: Option<f64>,
    /// That title was right after all.
    pass: bool,
}
impl Playing {
    /// To be told before every title, and whenever the times change. True if the title has to be read again.
    pub fn length(&mut self, app: &str, length: f64, now: f64) -> bool {
        if self.app != app {
            *self = Self { app: app.into(), length, ..Default::default() };
            return true;
        }
        if (self.length - length).abs() <= 0.3 {
            return false;
        }
        self.length = length;
        let last = self.held.take();
        self.pass = last.is_some();
        self.until = if now - last.unwrap_or(self.titled) < TOGETHER { 0.0 } else { now + TOGETHER };
        self.pass
    }
    /// Is this the title of what plays?
    pub fn takes(&mut self, title: &str, artist: &str, now: f64) -> bool {
        let pass = std::mem::take(&mut self.pass);
        if (self.title.as_str(), self.artist.as_str()) == (title, artist) {
            self.held = None;
            return true;
        }
        // Without a length there is nothing to go by: a radio station names its songs like this.
        if !(pass || self.title.is_empty() || self.length <= 0.0 || now < self.until || !browser(&self.app)) {
            self.held = Some(now);
            return false;
        }
        if !pass {
            self.until = 0.0;
        }
        (self.title, self.artist, self.titled, self.held) = (title.into(), artist.into(), now, None);
        true
    }
}

fn browser(app: &str) -> bool {
    let a = app.to_lowercase();
    let mut words = a.split(|c: char| !c.is_alphanumeric());
    // Firefox goes by a number of its own.
    let names = ["chrome", "chromium", "msedge", "microsoftedge", "firefox", "308046b0af4a39cb", "brave", "opera", "vivaldi"];
    words.any(|w| ["arc", "zen"].contains(&w) || names.iter().any(|b| w.starts_with(b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn started(app: &str) -> Playing {
        let mut p = Playing::default();
        assert!(p.length(app, 2924.5, 100.0));
        assert!(p.takes("Milky Way", "a", 100.0));
        p
    }
    #[test]
    fn a_preview_is_not_what_plays() {
        let mut p = started("Chrome");
        // Right after the click the pointer is still over the list.
        for (i, t) in ["Oceans", "Big Bang", "Starship"].iter().enumerate() {
            let now = 100.5 + i as f64 * 20.0;
            assert!(!p.length("Chrome", 2924.5, now));
            assert!(!p.takes(t, "b", now));
        }
        assert!(p.takes("Milky Way", "a", 200.0));
    }
    #[test]
    fn the_next_video_is_taken_in_any_order() {
        // The length first.
        let mut p = started("Chrome");
        assert!(!p.length("Chrome", 24.7, 200.0));
        assert!(p.takes("Next", "b", 200.4));
        assert!(!p.takes("Preview", "c", 200.9));
        // The title first.
        let mut p = started("Chrome");
        assert!(!p.takes("Next", "b", 200.0));
        assert!(p.length("Chrome", 24.7, 200.4));
        assert!(p.takes("Next", "b", 200.4));
        assert!(!p.takes("Preview", "c", 200.9));
        // No length in between.
        let mut p = started("Chrome");
        assert!(!p.length("Chrome", 0.0, 200.0));
        assert!(p.takes("Next", "b", 200.1));
        assert!(!p.length("Chrome", 24.7, 200.4));
        assert!(!p.takes("Preview", "c", 200.9));
        // After a preview whose title stayed, and then the length long before the title.
        let mut p = started("Chrome");
        assert!(!p.takes("Preview", "c", 150.0));
        assert!(p.length("Chrome", 24.7, 200.0));
        assert!(p.takes("Preview", "c", 200.0));
        assert!(p.takes("Next", "b", 201.0));
    }
    #[test]
    fn only_browsers_have_previews() {
        assert!(started("Spotify.exe").takes("Next", "b", 200.0));
        assert!(started("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify").takes("Next", "b", 200.0));
        assert!(!started("Chrome.UserData.Profile1").takes("Next", "b", 200.0));
        assert!(!started("MSEdge").takes("Next", "b", 200.0));
        let mut radio = Playing::default();
        radio.length("Chrome", 0.0, 1.0);
        assert!(radio.takes("One", "", 1.0) && radio.takes("Two", "", 200.0));
    }
}
