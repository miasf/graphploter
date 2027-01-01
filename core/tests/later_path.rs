//! 行を答えに替える段（`core/src/derivatives/ahead.rs`）の後の、いつもの道（`core/src/unchecked.rs`）が、条件・文字の種類を確かめないまま
//! 真・偽と言わないこと。表は `data/later_path.tsv`（正しい主張と間違った主張の対。答えは手計算）。
//!
//! 全部の表で調べるのは `cargo run --profile fasttest --example step_conflicts -- 出力.tsv 4 --after`（2 分）

#[path = "common/tables.rs"]
mod tables;

use tables::{Entry, Verdict};

fn rows(text: &str) -> Vec<Entry> {
    tables::lines("行", text)
}

fn jobs() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get().min(8))
}

fn pairs() -> Vec<Entry> {
    let rows = rows(include_str!("data/later_path.tsv"));
    let count = |t: bool| rows.iter().filter(|e| e.truth == Some(t)).count();
    assert!(count(true) >= 35 && count(false) >= 35, "真 {}・偽 {}", count(true), count(false));
    [tables::with_own(&rows), rows].concat()
}

fn bad(rows: &[Entry], read: fn(&Entry) -> String, wrong: impl Fn(&Entry, Verdict) -> bool) -> Vec<String> {
    let got = tables::run(rows, jobs(), read);
    rows.iter().zip(got).filter_map(|(e, k)| {
        let k = k.expect("止まった行");
        wrong(e, tables::verdict(&k)).then(|| format!("{:?} {} ; {}\n    {k}", e.truth, e.before.join(" ; "), e.row))
    }).collect()
}

/// 段を使わない答えは、手で決めた答えの逆を言わない（「決められません」はよい）
#[test]
fn the_later_path_never_contradicts() {
    let bad = bad(&pairs(), tables::later, |e, v| v == if e.truth == Some(true) { Verdict::False } else { Verdict::True });
    assert!(bad.is_empty(), "{} 行が逆:\n{}", bad.len(), bad.join("\n"));
}

/// 画面と同じ読み方（段を使う）では、どの行も正しく答える
#[test]
fn every_row_is_answered() {
    let bad = bad(&pairs(), |e| tables::answers(e, true).0, |e, v| v != if e.truth == Some(true) { Verdict::True } else { Verdict::False });
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

/// 条件・種類に関係の無い主張は、段を使わなくても、真・偽と言い切る
#[test]
fn checked_answers_are_kept() {
    let text = "\
真	(a+b)^(2)=a^(2)+2ab+b^(2)
偽	(a+b)^(2)=a^(2)+b^(2)
真	c=3 ; a+c=c+a
真	a>0 ; (a+b)(a-b)=a^(2)-b^(2)
偽	(a+b)(a-b)=a^(2)+b^(2)
真	f(x)=x^(2) ; f(a+b)=a^(2)+2ab+b^(2)
偽	f(x)=x^(2) ; f(a+b)=f(a)+f(b)
真	gcd (a,b) lcm (a,b)=ab
偽	gcd (a,b)+ lcm (a,b)=a+b
真	@sum(k,1,n) k=((n(n+1))/(2))
偽	@sum(k,1,n) k=((n(n-1))/(2))
真	@diff(x) (x^(2))=2x
";
    let rows = rows(text);
    let bad = bad(&rows, tables::later, |e, v| v != if e.truth == Some(true) { Verdict::True } else { Verdict::False });
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

/// 上の行で式を決めた関数の等式は、文字を求める方程式として解を答える。どの値でも等しい式・値の無い文字の入った式は、方程式と言わない
#[test]
fn equations_of_a_given_function_are_solved() {
    let of = |line: &str| {
        let e = rows(line).pop().expect("行");
        tables::run(&[e.clone(), Entry { own: true, ..e }], 2, |e| tables::answers(e, true).0).into_iter().map(|k| k.expect("止まった行")).collect::<Vec<_>>()
    };
    for (line, want) in [
        ("f(t)=t^(2)-2 ; f(t)=0", "t の方程式"),
        ("f(s)=s^(2)-5s+6 ; f(s)=0", "s の方程式"),
        ("f(t)=t^(2)-2 ; g(t)=t ; f(t)=g(t)", "t の方程式"),
        ("h(u)=u^(2)-u ; h(u)=6", "u の方程式"),
        ("f(t)=t^(2)-2 ; f(t)=t", "実数の解は 2 個: t = -1、2"),
        ("f(t)=t^(3)-3t ; f'(t)=0", "t の方程式"),
        ("f(t)=t^(3)-3t ; f'(t)=0", "実数の解は 2 個: t = -1、1"),
        ("f(t)=t^(2)+1 ; f(t)=0", "実数の解はありません"),
        ("f(t)=cos t ; f(t)=0", "解は t = π/2 + π n（n は整数）"),
        ("f(t)=t^(2)-2 ; g(t)=t*t-2 ; f(t)=g(t)", "（真）"),
        ("f(t)=t^(2)-2 ; f(3)=7", "成り立つ（真）"),
        ("f(t)=t^(2)-2 ; f(3)=8", "成り立たない（偽）"),
    ] {
        for k in of(line) {
            assert!(k.contains(want), "{line}\n    {k}");
            assert!(!want.contains("方程式") || !k.contains("（偽）"), "{line}\n    {k}");
        }
    }
}
