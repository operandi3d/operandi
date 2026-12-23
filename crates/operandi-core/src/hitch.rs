//! Throwaway stopwatches (diagnostics branch only; never merge).
use std::cell::RefCell;
use std::time::Instant;

thread_local! {
    static SUMS: RefCell<Vec<(&'static str, f64, u32)>> = const { RefCell::new(Vec::new()) };
}

pub struct Scope(&'static str, Instant);

pub fn scope(name: &'static str) -> Scope {
    Scope(name, Instant::now())
}

impl Drop for Scope {
    fn drop(&mut self) {
        let ms = self.1.elapsed().as_secs_f64() * 1e3;
        SUMS.with(|s| {
            let mut s = s.borrow_mut();
            match s.iter_mut().find(|e| e.0 == self.0) {
                Some(e) => {
                    e.1 += ms;
                    e.2 += 1;
                }
                None => s.push((self.0, ms, 1)),
            }
        });
    }
}

/// This thread's sums since the last take: name, milliseconds, calls.
pub fn take() -> Vec<(&'static str, f64, u32)> {
    SUMS.with(|s| std::mem::take(&mut *s.borrow_mut()))
}
