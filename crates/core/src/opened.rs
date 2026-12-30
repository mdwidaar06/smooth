//! What is opened from the search, so that what is meant most often comes first. It stays on this computer. Only what was
//! opened is kept, never what was typed.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Something opened is worth half after this many seconds.
const HALF: f64 = 30.0 * 86_400.0;
const MOST: usize = 400;
/// The most it adds. Enough to go before a slightly better name, not before one that was typed in full.
const BONUS: f64 = 200.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Opened(BTreeMap<String, Use>);
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Use {
    /// How often, with old times counting less.
    times: f64,
    at: i64,
}
impl Use {
    fn now(&self, now: i64) -> f64 {
        // The clock may have been set back.
        self.times.max(0.0) * 0.5f64.powf((now.saturating_sub(self.at)).max(0) as f64 / HALF)
    }
}
impl Opened {
    /// From the file it was in before. There is another in its place by now, or will be soon.
    pub fn earlier(text: &str) -> Option<Opened> {
        serde_json::from_str(text).ok().filter(|o: &Opened| !o.0.contains_key("picks"))
    }
    pub fn note(&mut self, key: &str, now: i64) {
        let u = self.0.entry(key.to_lowercase()).or_default();
        *u = Use { times: u.now(now) + 1.0, at: now };
        while self.0.len() > MOST {
            let least = self.0.iter().filter(|(k, _)| **k != key.to_lowercase()).min_by(|a, b| a.1.now(now).total_cmp(&b.1.now(now))).map(|(k, _)| k.clone());
            let Some(k) = least else { break };
            self.0.remove(&k);
        }
    }
    /// What to add to the score of something.
    pub fn bonus(&self, key: &str, now: i64) -> i32 {
        self.0.get(&key.to_lowercase()).map_or(0, |u| {
            let n = u.now(now);
            (BONUS * n / (n + 3.0)) as i32
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DAY: i64 = 86_400;
    #[test]
    fn grows_with_use_and_fades() {
        let mut h = Opened::default();
        assert_eq!(h.bonus("a", 0), 0);
        h.note("A", 0);
        let once = h.bonus("a", 0);
        assert_eq!(once, 50);
        (0..50).for_each(|_| h.note("a", 0));
        let often = h.bonus("a", 0);
        assert!(often > 150 && often < 200);
        assert!(h.bonus("a", 90 * DAY) < often && h.bonus("a", 3000 * DAY) == 0);
        assert_eq!(h.bonus("a", -DAY), often, "a clock that was set back");
    }
    #[test]
    fn keeps_the_strongest() {
        let mut h = Opened::default();
        (0..5).for_each(|_| h.note("often", 0));
        (0..MOST * 2).for_each(|i| h.note(&format!("once {i}"), i as i64));
        assert_eq!(h.0.len(), MOST);
        assert!(h.bonus("often", 0) > 0 && h.bonus(&format!("once {}", MOST * 2 - 1), 0) > 0);
    }
    #[test]
    fn survives_a_file() {
        let mut h = Opened::default();
        h.note(r"C:\a.txt", 5);
        assert_eq!(serde_json::from_str::<Opened>(&serde_json::to_string(&h).unwrap()).unwrap(), h);
    }
    #[test]
    fn moves_out_of_the_file_of_the_letters() {
        let mut h = Opened::default();
        h.note("notepad", 5);
        assert_eq!(Opened::earlier(&serde_json::to_string(&h).unwrap()), Some(h.clone()));
        let mut letters = crate::habits::Habits::default();
        assert_eq!(Opened::earlier(&serde_json::to_string(&letters).unwrap()), None);
        letters.learn("no", "notepad", 5);
        assert_eq!(Opened::earlier(&serde_json::to_string(&letters).unwrap()), None);
        // And what is left there does not disturb the letters.
        assert_eq!(serde_json::from_str::<crate::habits::Habits>(&serde_json::to_string(&h).unwrap()).unwrap(), Default::default());
    }
}
