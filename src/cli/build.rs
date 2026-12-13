//! `aildb build FILE`.

use std::io::Write;
use std::path::Path;

use serde_json::json;

use aildb::build::{Input, build};
use aildb::error::Result;

pub fn run(file: &Path, input: &Input, out: &mut dyn Write) -> Result<()> {
    let built = build(file, input)?;
    super::line(
        out,
        &json!({
            "records": built.records,
            "dimension": built.dimension,
            "measure": input.measure.name(),
            "bytes": built.bytes,
        }),
    )
}
