//! 「真」「偽」と答えた行を、判定の段とは別の道（`core/tests/recheck/`。文を自分で読み、文字に値を入れて両辺を数として計算する）で確かめ直す。
//!
//! - [`found_by_rechecking`]: 検算で見つけた間違いの行と、その仲間（`data/rechecked.tsv`）
//! - [`answers_hold_for_numbers`]: 表の行を一定の間隔で選び、今の版の答えを検算する。全部の行は `core/examples/recheck.rs`（`core/tests/recheck/README.md`）
//!
//! `data/recheck_readings.txt`: 検算の道具と、計算エンジンの読み方が違う行（手で確かめ、計算エンジンの答えが正しいもの）。欄は 理由 <TAB> 行

#[allow(dead_code)]
#[path = "common/sets.rs"]
mod sets;
#[path = "common/tables.rs"]
mod tables;
#[path = "recheck/mod.rs"]
mod recheck;

use recheck::{recheck, verdict, Found};
use sets::Sets;

const TABLE: &str = include_str!("data/rechecked.tsv");
const READINGS: &str = include_str!("data/recheck_readings.txt");

/// 一覧に、読む行も入れて読む（画面が条件の形の行を渡す形）
fn kind(line: &str) -> Result<String, String> {
    let mut rows: Vec<&str> = line.split(" ; ").collect();
    let row = *rows.last().unwrap();
    let mut s = Sets::new().set("line=true");
    rows.retain(|r| !r.starts_with('$') || !r.contains('='));
    for r in line.split(" ; ").filter_map(|r| r.strip_prefix('$')?.split_once('=')) {
        s = s.slider(r.0, r.1.parse().unwrap());
    }
    for r in rows {
        s = s.def(r);
    }
    s.read(row)
}

fn real(text: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split_once('\t').expect("欄が 2 つ"))
}

#[test]
fn found_by_rechecking() {
    graph_core::mesh::set_fixed_timing(true);
    let bad: Vec<String> = real(TABLE)
        .filter_map(|(want, line)| {
            let k = match kind(line) {
                Ok(k) => k,
                Err(e) if want.starts_with('非') => e,
                Err(e) => format!("誤り: {e}"),
            };
            let fine = match want {
                "真" => k.starts_with("成り立つ（真）"),
                "偽" => k.starts_with("成り立たない（偽）"),
                w => match (w.strip_prefix('文'), w.strip_prefix('非')) {
                    (Some(w), _) => k.contains(w),
                    (_, Some(w)) => !k.contains(w),
                    _ => panic!("答えの書き方が違う: {w}"),
                },
            };
            (!fine).then(|| format!("{line}\n    答え {want}、出たもの {k}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

/// 表の行から、この間隔で 1 行ずつ
const STEP: usize = 11;

#[test]
fn answers_hold_for_numbers() {
    let known: std::collections::HashSet<&str> = real(READINGS).map(|r| r.1).collect();
    let line = |e: &tables::Entry| e.sliders.iter().map(|(n, v)| format!("${n}={v}")).chain(e.before.iter().cloned()).chain([e.row.clone()]).collect::<Vec<_>>().join(" ; ");
    // 検算の道具が読める行だけを流す
    let rows: Vec<tables::Entry> = tables::all().into_iter().filter(|e| recheck::open(&line(e)).is_ok()).step_by(STEP).collect();
    let jobs = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let found = tables::run(&rows, jobs, |e| {
        let line = line(e);
        let k = kind(&line).ok()?;
        let said = verdict(&k)?;
        Some((line.clone(), k.clone(), recheck(&line, said, &k)))
    });
    let found: Vec<(String, String, Found)> = found.into_iter().flatten().flatten().collect();
    let agreed = found.iter().filter(|f| matches!(f.2, Found::Agree(_))).count();
    assert!(agreed >= 350, "確かめられた行が少ない: {agreed}");
    let bad: Vec<String> = found.iter().filter(|(l, _, f)| matches!(f, Found::FalseTrue(_) | Found::BadCase(_) | Found::NotBroken(_)) && !known.contains(l.as_str())).map(|(l, k, f)| format!("{l}\n    {k}\n    検算: {f:?}")).collect();
    assert!(bad.is_empty(), "{} 行の答えが、数を入れた検算と食い違う:\n{}", bad.len(), bad.join("\n"));
}

/// 検算の道具そのもの: 間違った答えを渡すと見つかる
#[test]
fn wrong_answers_are_caught() {
    let (yes, no) = ("成り立つ（真）", "成り立たない（偽）");
    for (line, truth) in [
        ("a+b=1 ; a^(2)+b^(2)>=((1)/(2))", true),
        ("a+b=1 ; a^(2)+b^(2)>=((2)/(3))", false),
        ("@forall(x) sin 2x=2 sin x cos x", true),
        ("@forall(x) sin 2x=2 sin x", false),
        ("A∈M_2(ℝ) ; @det (A^(T))= @det A", true),
        ("A∈M_2(ℝ) ; @det (2A)=2 @det A", false),
        ("a>0 ; @int(x,0,∞)(e^(-ax)) =((1)/(a))", true),
        ("a>0 ; @int(x,0,∞)(e^(-ax)) =a", false),
        ("@forall(z∈ℂ) @forall(w∈ℂ) abs(zw)= abs(z) abs(w)", true),
        ("@forall(z∈ℂ) @forall(w∈ℂ) abs(z+w)= abs(z)+ abs(w)", false),
        ("f(-x)=-f(x) ; @int(x,-2,2)(f(x)) =0", true),
        ("f(-x)=f(x) ; @int(x,-2,2)(f(x)) =0", false),
        ("@sum(n,1,∞) ((1)/(n^(2)))=((pi ^(2))/(6))", true),
        ("@sum(n,1,∞) ((1)/(n^(2)))=((pi ^(2))/(8))", false),
        ("@forall(n∈ℕ) mod(n^(3)-n,6)=0", true),
        ("@forall(n∈ℕ) mod(n^(3)-n,4)=0", false),
    ] {
        let (right, wrong) = (recheck(line, truth, if truth { yes } else { no }), recheck(line, !truth, if truth { no } else { yes }));
        assert!(matches!(right, Found::Agree(_)), "{line}: {right:?}");
        assert!(if truth { matches!(wrong, Found::Doubt(_)) } else { matches!(wrong, Found::FalseTrue(_)) }, "{line}: {wrong:?}");
    }
    let case = |line: &str, text: &str| recheck(line, false, &format!("{no}。反例: {text}"));
    assert!(matches!(case("n>=2 ; n^(2)>4", "n = 2 のとき"), Found::Agree(_)));
    assert!(matches!(case("n>=2 ; n^(2)>4", "n = 1 のとき"), Found::BadCase(_)));
    assert!(matches!(case("n>=2 ; n^(2)>4", "n = 3 のとき"), Found::NotBroken(_)));
}
