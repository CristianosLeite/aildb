//! The stop points of a writer. In the executable that is distributed
//! `stop` does nothing. With the feature `failpoints`, which only the
//! tests build, the process ends at the point that the variable
//! `AILDB_STOP` of its environment names, as a process that was killed
//! there would: without another byte written and with nothing undone.
//!
//! `fails` is for what a test cannot have the system refuse: with the
//! feature it says that the point which `fail` named is to fail, and
//! without it that none is.

#[cfg(not(feature = "failpoints"))]
#[inline(always)]
pub fn stop(_point: &str) {}

#[cfg(feature = "failpoints")]
pub fn stop(point: &str) {
    if std::env::var("AILDB_STOP").is_ok_and(|p| p == point) {
        std::process::abort();
    }
}

#[cfg(not(feature = "failpoints"))]
#[inline(always)]
pub fn fails(_point: &str) -> bool {
    false
}

#[cfg(feature = "failpoints")]
static FAILS: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Whether the point is the one a test said is to fail.
#[cfg(feature = "failpoints")]
pub fn fails(point: &str) -> bool {
    let named = FAILS.lock().unwrap_or_else(|e| e.into_inner());
    named.as_deref() == Some(point)
}

/// The point that is to fail in this process from now on, or none.
/// It is of the whole process: a test that names one is alone in its
/// file.
#[cfg(feature = "failpoints")]
pub fn fail(point: Option<&str>) {
    *FAILS.lock().unwrap_or_else(|e| e.into_inner()) = point.map(str::to_string);
}
