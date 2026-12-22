use web_sys::window;

const STORAGE_KEY: &str = "tetra_learn_stats_v1";

const STRATEGY_KEYS: [&str; 6] = ["tki3", "mko", "pco", "tspin", "lst", "downstack"];

#[derive(Debug, Clone, Copy, Default)]
pub struct StrategyStat {
    pub hits: u32,
    pub attempts: u32,
    pub best_streak: u32,
    pub completions: u32, // openers concluídos (para TKI-3, MKO, PCO)
}

#[derive(Debug, Clone)]
pub struct StatsStore {
    entries: [(&'static str, StrategyStat); 6],
}

impl Default for StatsStore {
    fn default() -> Self {
        Self {
            entries: STRATEGY_KEYS.map(|k| (k, StrategyStat::default())),
        }
    }
}

impl StatsStore {
    pub fn load() -> Self {
        let mut store = Self::default();
        let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) else {
            return store;
        };
        let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
            return store;
        };

        for line in raw.lines() {
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let Some(stat) = store.get_mut(key) else {
                continue;
            };
            let mut parts = val.split(',');
            if let Some(v) = parts.next().and_then(|s| s.parse::<u32>().ok()) {
                stat.hits = v;
            }
            if let Some(v) = parts.next().and_then(|s| s.parse::<u32>().ok()) {
                stat.attempts = v;
            }
            if let Some(v) = parts.next().and_then(|s| s.parse::<u32>().ok()) {
                stat.best_streak = v;
            }
            if let Some(v) = parts.next().and_then(|s| s.parse::<u32>().ok()) {
                stat.completions = v;
            }
        }
        store
    }

    pub fn save(&self) {
        let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) else {
            return;
        };
        let mut out = String::new();
        for (i, (key, stat)) in self.entries.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            out.push_str(&format!(
                "{key}={},{},{},{}",
                stat.hits, stat.attempts, stat.best_streak, stat.completions
            ));
        }
        let _ = storage.set_item(STORAGE_KEY, &out);
    }

    pub fn get(&self, key: &str) -> StrategyStat {
        self.entries
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, s)| *s)
            .unwrap_or_default()
    }

    fn get_mut(&mut self, key: &str) -> Option<&mut StrategyStat> {
        self.entries
            .iter_mut()
            .find(|(k, _)| *k == key)
            .map(|(_, s)| s)
    }

    pub fn record_hit(&mut self, key: &str, current_streak: u32) {
        if let Some(stat) = self.get_mut(key) {
            stat.hits = stat.hits.saturating_add(1);
            stat.attempts = stat.attempts.saturating_add(1);
            if current_streak > stat.best_streak {
                stat.best_streak = current_streak;
            }
            self.save();
        }
    }

    pub fn record_miss(&mut self, key: &str) {
        if let Some(stat) = self.get_mut(key) {
            stat.attempts = stat.attempts.saturating_add(1);
            self.save();
        }
    }

    pub fn record_completion(&mut self, key: &str) {
        if let Some(stat) = self.get_mut(key) {
            stat.completions = stat.completions.saturating_add(1);
            self.save();
        }
    }

    pub fn reset_all(&mut self) {
        *self = Self::default();
        self.save();
    }
}
