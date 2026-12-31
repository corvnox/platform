// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared environment fixture for Linux material tests.

use std::collections::HashMap;

pub(super) fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}
