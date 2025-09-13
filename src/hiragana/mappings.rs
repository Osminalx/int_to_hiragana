use once_cell::sync::Lazy;
use std::collections::HashMap;

pub fn num_map() -> HashMap<u32, &'static str> {
    vec![
        (0, "れい"),
        (1, "いち"),
        (2, "に"),
        (3, "さん"),
        (4, "よん"),
        (5, "ご"),
        (6, "ろく"),
        (7, "なな"),
        (8, "はち"),
        (9, "きゅう"),
        (10, "じゅう"),
        (100, "ひゃく"),
        (300, "さんびゃく"),
        (600, "ろっぴゃく"),
        (800, "はっぴゃく"),
        (1000, "せん"),
        (10000, "まん"),
        (100000000, "おく"),
    ]
    .into_iter()
    .collect()
}

pub static NUM_MAP: Lazy<HashMap<u32, &'static str>> = Lazy::new(|| num_map());
