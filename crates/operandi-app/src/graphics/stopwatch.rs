//! THROWAWAY (diag branch): named time sums on the drawing thread.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::Instant;
thread_local!(static SUMS: RefCell<BTreeMap<&'static str, (f64, u64)>> = const { RefCell::new(BTreeMap::new()) });
pub(crate) struct Scope(&'static str, Instant);
pub(crate) fn scope(name: &'static str) -> Scope {
    Scope(name, Instant::now())
}
impl Drop for Scope {
    fn drop(&mut self) {
        let ms = self.1.elapsed().as_secs_f64() * 1e3;
        SUMS.with_borrow_mut(|s| {
            let e = s.entry(self.0).or_default();
            e.0 += ms;
            e.1 += 1;
        });
    }
}
#[allow(dead_code)]
pub(crate) fn take() -> BTreeMap<&'static str, (f64, u64)> {
    SUMS.take()
}
