//! 環・体・加群（文書 42 の ST8）のテストの道具。式は計算エンジンの文
#![allow(dead_code)]

#[path = "sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
pub use sets::Sets;

/// 新しく打った行のページ
pub fn page(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

/// 真偽の行
#[track_caller]
pub fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// 種類の文に `word` が入る
#[track_caller]
pub fn says(s: &Sets, rows: &[(&str, &str)]) {
    for (row, word) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(word), "{row}: {got} に {word} が無い");
    }
}

/// 値の行
#[track_caller]
pub fn values(s: &Sets, rows: &[(&str, f64)]) {
    for (row, v) in rows {
        s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert_eq!(s.mesh(row).values()[5], *v, "{row}");
    }
}

/// 断る行と、その理由の言葉
#[track_caller]
pub fn refuses(s: &Sets, rows: &[(&str, &str)]) {
    for (row, word) in rows {
        let e = s.read(row).err().unwrap_or_else(|| panic!("{row} は断るはず"));
        assert!(e.contains(word), "{row}: {e} に {word} が無い");
    }
}

#[track_caller]
pub fn scene(s: &Sets, row: &str) -> Scene {
    match s.plot(row) {
        Ok(Plot::Scene(s)) => {
            s.check().unwrap_or_else(|e| panic!("{row}: {e}"));
            *s
        }
        Ok(_) => panic!("{row}: 図が Scene でない"),
        Err(e) => panic!("{row}: {e}"),
    }
}

/// 注のどれかに `word` が入る
#[track_caller]
pub fn notes(s: &Sets, rows: &[(&str, &str)]) {
    for (row, word) in rows {
        let n = scene(s, row).notes;
        assert!(n.iter().any(|t| t.contains(word)), "{row}: {n:?} に {word} が無い");
    }
}
