//! 前の番号や自分自身を使って決める定義（数列・関数の列・場合分け・互いに使う決まり・集合・行列）の下の行。
//!
//! - 答えの表は `data/own_rules.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/own_rules.txt` は、画面が計算エンジンの文に直したもの
//!   （同じ順。web の `latexOwnRules.test.ts` が、今の変換と同じかを見る。作り直しも同じファイルの `--write`）
//! - 答えの「中」は、始めの値が無いなどで決まらない行（真とも偽とも言わない）。「真?」「偽?」は、反対の答えを言わないことだけを見る
//! - 右辺に自分が残る定義の下のどの行も終わること（`self_calls.rs` の守り）は、[`definitions_that_return_to_themselves_end`] が形を掛け合わせて見る
#[path = "../examples/row_table.rs"]
#[allow(dead_code)]
mod row_table;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// 行を、表を流す道具と同じ読み方で読む。行ごとに新しいスレッドで、並べて流す。落ちた行は「止まった」
fn all<T: Sync>(rows: &[T], line: impl Fn(&T) -> String + Sync) -> Vec<[String; 4]> {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![<[String; 4]>::default(); rows.len()]));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get().min(8)) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(r) = rows.get(k) else { break };
                let text = line(r);
                let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || row_table::answer("line all view=10 value 値", &text)).unwrap().join();
                done.lock().unwrap()[k] = got.unwrap_or_else(|_| ["止まった".into(), String::new(), String::new(), String::new()]);
            });
        }
    });
    done.into_inner().unwrap()
}

/// 数だけの行 `a_0=1` は、画面と同じくスライダー
fn slid(rows: &str) -> String {
    let parts: Vec<&str> = rows.split(" ; ").collect();
    let last = parts.len() - 1;
    let one = |(k, r): (usize, &&str)| match r.split_once('=') {
        Some((n, v)) if k < last && !n.contains('(') && v.trim().parse::<f64>().is_ok() => format!("${}={}", n.replace(['_', '{', '}', ' '], ""), v.trim()),
        _ => r.to_string(),
    };
    parts.iter().enumerate().map(one).collect::<Vec<_>>().join(" ; ")
}

#[test]
fn rows_under_rules_that_use_themselves_get_the_right_answer() {
    let pick = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect::<Vec<&str>>();
    let (want, rows) = (pick(include_str!("data/own_rules.tsv")), pick(include_str!("data/own_rules.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    let got = all(&rows, |r| slid(r));
    let wrong: Vec<String> = want.iter().zip(&got).filter_map(|(w, got)| {
        let w: Vec<&str> = w.split('\t').collect();
        let (yes, no) = (got[1].contains("（真）"), got[1].contains("（偽）") || got[1].contains("とは違う数列です"));
        // 文の初めの答え（「成り立たない（偽）。反例: …では成り立つ（真）」）
        let first = |a: &str, b: &str| got[1].find(a).is_some_and(|k| got[1].find(b).is_none_or(|j| k < j));
        let fine = got[0] != "止まった" && match w[3] {
            "真" => first("（真）", "（偽）"),
            "偽" => first("（偽）", "（真）") || no && !yes,
            "真?" => !no,
            "偽?" => !yes,
            // 値の行: 厳密値か、計算した値
            n if n.starts_with('=') => {
                let want: Vec<f64> = n[1..].split('/').map(|v| v.parse().unwrap()).collect();
                got[3].parse::<f64>().is_ok_and(|v| (v - want[0] / want.get(1).unwrap_or(&1.0)).abs() <= 1e-9 * (1.0 + v.abs()))
            }
            "図" => got[0] == "答えた" && !yes && !no,
            _ => !yes && !no,
        };
        (!fine).then(|| format!("{} 番 {}\n    答え {}、判定 {} {}", w[0], w[2], w[3], got[0], got[1]))
    }).collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 右辺に自分が残る定義 × いろいろな下の行。終わらなければ、テストの時間の上限で落ちる（あふれれば、処理ごと落ちる）。
/// 自分に戻るだけで決まらない関数について、真とも偽とも言わない
#[test]
fn definitions_that_return_to_themselves_end() {
    const FUNCTIONS: &[&str] = &[
        "f(x)=f(x-1)+f(x-2)",
        "f(x)=f(f(f(x)))+f(x)",
        "f(x)=1+ @int(t,0,x)(f(t)f(t))",
        "f(x)=f'(x)+f(x)",
        "f(x)=g(x)+g(x)+g(x) ; g(x)=f(x)+f(x)+f(x)",
        "f(x)= @cases(f(x-1)+f(x+1), x>0; f(x+1)f(x-1), x<=0)",
        "f(x)=x+f(f(x-1)+f(x+1))",
        "f(x)=e^(f(x))+ sin f(x)",
    ];
    const ROWS: &[&str] = &[
        "y=f(x)", "f(2)", "f(2)=3", "f(x+1)=f(x)", "f'(x)", "@int(x,0,1)(f(x))", "@lim(x,0) f(x)=f(0)", "@lim(x,∞) ((f(x))/(x))=1", "@sum(k,0,∞) f(k)=1", "@forall(x) f(x)>0", "f は連続", "f は単調増加",
        "f^(-1)(1)", "f(x)=O(x)", "f(f(x))=x", "f(x+h)-f(x)=hf'(x)", "@diff(x) f", "@diff(x) @int(t,0,x)(f(t)) =f(x)", "f([0,1])=[0,1]",
    ];
    const SEQUENCES: &[&str] = &["a_(n+1)=b_(n)+c_(n) ; b_(n+1)=a_(n)+c_(n) ; c_(n+1)=a_(n)+b_(n)", "a_(n)=a_(n-1)a_(n-2)+a_(n-1)", "a_(n)=a_(a_(n-1))+a_(n+1)"];
    const TERMS: &[&str] = &["a_20", "a_(n+1)=2a_(n)", "@lim(n,∞) a_(n)=0", "@forall(n∈ℕ) a_(n)>0", "a_(n) は単調増加"];
    let rows: Vec<String> = [(FUNCTIONS, ROWS), (SEQUENCES, TERMS)].iter().flat_map(|(d, r)| d.iter().flat_map(move |d| r.iter().map(move |r| format!("{d} ; {r}")))).collect();
    let got = all(&rows, String::clone);
    let broken: Vec<&String> = rows.iter().zip(&got).filter(|(_, g)| g[0] == "止まった").map(|p| p.0).collect();
    assert!(broken.is_empty(), "止まった行:\n{broken:#?}");
}
