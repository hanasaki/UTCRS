// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub type Sink = dyn FnMut(&model::Event) -> anyhow::Result<()>;
