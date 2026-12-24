// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub use relay_api::*;
pub fn relay(
    input: impl std::io::BufRead,
    mut output: impl std::io::Write,
) -> anyhow::Result<usize> {
    let mut n = 0;
    for l in input.lines() {
        let s = l?;
        schema::validate(&serde_json::from_str(&s)?)?;
        writeln!(output, "{s}")?;
        output.flush()?;
        n += 1
    }
    Ok(n)
}
