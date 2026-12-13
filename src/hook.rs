//! The stop points of a writer. In the executable that is distributed
//! `stop` does nothing. With the feature `failpoints`, which only the
//! tests build, the process ends at the point that the variable
//! `AILDB_STOP` of its environment names, as a process that was killed
//! there would: without another byte written and with nothing undone.

#[cfg(not(feature = "failpoints"))]
#[inline(always)]
pub fn stop(_point: &str) {}

#[cfg(feature = "failpoints")]
pub fn stop(point: &str) {
    if std::env::var("AILDB_STOP").is_ok_and(|p| p == point) {
        std::process::abort();
    }
}
