//! `aildb compact FILE`.

use std::io::Write;
use std::path::Path;

use serde_json::json;

use aildb::error::Result;

pub fn run(file: &Path, out: &mut dyn Write) -> Result<()> {
    let done = aildb::store::compact(file)?;
    super::line(
        out,
        &json!({
            "records": done.records,
            "bytes_before": done.bytes_before,
            "bytes_after": done.bytes_after,
        }),
    )
}
