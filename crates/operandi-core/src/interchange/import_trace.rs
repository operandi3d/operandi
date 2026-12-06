//! DIAGNOSTIC ONLY (not for main): where an import's time goes, printed
//! when `OPERANDI_IMPORT_TRACE` is set.
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

static LAPS: Mutex<Option<(Instant, BTreeMap<&'static str, Duration>)>> = Mutex::new(None);

/// The time since the last lap (or the first call) goes to `label`.
pub(crate) fn lap(label: &'static str) {
    let mut laps = LAPS.lock().unwrap();
    let now = Instant::now();
    let (last, map) = laps.get_or_insert_with(|| (now, BTreeMap::new()));
    *map.entry(label).or_default() += now - *last;
    *last = now;
}

pub(crate) fn report() {
    if std::env::var_os("OPERANDI_IMPORT_TRACE").is_none() {
        return;
    }
    if let Some((_, map)) = LAPS.lock().unwrap().take() {
        for (label, d) in map {
            eprintln!("TRACE {label} {} ms", d.as_millis());
        }
    }
}
