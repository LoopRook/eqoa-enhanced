// Copyright LoopRook. SPDX-License-Identifier: AGPL-3.0-or-later
//! What the host's own tests reach of the build that is running them: the mods it ships, the examples beside them, the
//! test helpers and the slots it sets. The tests name them here (`crate::test_build`), not by the build's own folder.
pub(crate) use crate::fork_ext::{bundled, example_mods, host_slots, perf_alloc, report_label, session_replay};
