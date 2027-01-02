//! 真偽の表に残った行（`data/strict_left.tsv`）を答える道（`core/src/late.rs` と、もう 1 つの読み `core/src/second_reading/usual.rs`）。
//!
//! - `data/strict_pairs.tsv`: 名前・式・数を変えた自分の例。正しい主張と間違った主張の対（答えは手計算）
//! - `data/strict_left.tsv`: 残っていた行そのもの。4 列目に理由を書いた行は、真偽を答えないと決めた行
//!
//! `.txt` は、表の行を画面の変換に通したもの（web の `strictRows.test.ts` が、今の変換と同じかを見る）
#![allow(dead_code)]

#[path = "../examples/row_table.rs"]
mod row_table;

/// 表の行 1 つの答え（最後が調べる行）。読み方は、表を全部流す道具と同じ: 一覧に自分の行も入れ、a=3 のように数を決めた行はスライダー
fn read(rows: &[&str]) -> String {
    let (last, above) = rows.split_last().unwrap();
    let mut all: Vec<String> = above
        .iter()
        .map(|r| match r.split_once('=').and_then(|(n, v)| Some((n.trim(), number(v)?))) {
            Some((n, v)) if n.chars().all(|c| c.is_alphanumeric() || "_{}".contains(c)) => format!("${}={v}", n.replace(['_', '{', '}'], "")),
            _ => r.to_string(),
        })
        .collect();
    all.push(last.to_string());
    let [end, kind, ..] = row_table::answer("line all view=10 値", &all.join(" ; "));
    if end == "答えた" { kind } else { format!("{end}: {kind}") }
}

/// 答えの文が言い切っている真偽（図の行は注の文から）
fn verdict(got: &str) -> &'static str {
    let first = |words: &[&str]| words.iter().filter_map(|w| got.find(w)).min().unwrap_or(usize::MAX);
    let (yes, no) = (first(&["（真）", "真。恒等式", "この方程式の解です"]), first(&["（偽）", "としては偽", "の解ではありません"]));
    match yes.cmp(&no) {
        std::cmp::Ordering::Less => "真",
        std::cmp::Ordering::Greater => "偽",
        std::cmp::Ordering::Equal => "言わない",
    }
}

/// 表の全部の行を並べて読み、`want`（答えの欄）と違う行を集める。`want` が None の行は読まない
fn check(table: &str, converted: &str, want: fn(&[&str]) -> Option<String>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let table: Vec<Vec<&str>> = table.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    let rows: Vec<&str> = converted.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(table.len(), rows.len(), "表と、直した行の数が違う");
    let (next, wrong) = (AtomicUsize::new(0), std::sync::Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 8)) {
            // 名前の表はスレッドごと。大きさは common/sets.rs の check_table と同じ
            // （行ごとに新しいスレッドにはしない。前の行の記録が残っても答えが変わらないことも見る）
            let work = || {
                while let Some((w, row)) = { let k = next.fetch_add(1, Ordering::SeqCst); table.get(k).zip(rows.get(k)) } {
                    let Some(want) = want(w) else { continue };
                    let got = read(&row.split(" ; ").collect::<Vec<_>>());
                    if verdict(&got) != want {
                        wrong.lock().unwrap().push(format!("{want} {row}\n    {got}"));
                    }
                }
            };
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, work).unwrap();
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{} 行が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_pair_gets_the_right_answer() {
    check(include_str!("data/strict_pairs.tsv"), include_str!("data/strict_pairs.txt"), |w| Some(w[3].into()));
}

/// 残っていた行: 理由（4 列目）の無い行は、表のとおりの真偽を答える
#[test]
fn the_rows_that_were_left_are_answered() {
    check(include_str!("data/strict_left.tsv"), include_str!("data/strict_left.txt"), |w| w.get(3).is_none_or(|r| r.is_empty()).then(|| w[0].into()));
}

fn number(t: &str) -> Option<f64> {
    let bare = |t: &str| t.trim().trim_start_matches('(').trim_end_matches(')').parse::<f64>().ok();
    match t.split_once('/') {
        Some((a, b)) => Some(bare(a)? / bare(b)?),
        None => bare(t),
    }
}

/// どちらの意味で読んだかと、もう 1 つの読みなら何になるかを添える
#[test]
fn the_other_reading_is_told() {
    let k = read(&["pi (100)=25"]);
    assert!(k.contains("素数の個数") && k.contains("円周率"), "{k}");
    let k = read(&["pi (100)=24"]);
    assert!(k.contains("（偽）") && k.contains("素数の個数と読んでも、成り立ちません"), "{k}");
    let k = read(&["@mixed(1,1,2)=((1)/(2))"]);
    assert!(k.contains("（偽）") && k.contains("積 1 × 1/2 と読むと、成り立ちます"), "{k}");
    // 画面では e=3 の行はスライダーにならない。その右辺の値で読む
    let plain = |t: &str| row_table::answer("line all view=10", t)[1].clone();
    let k = plain("e=3 ; e^(2)=9");
    assert!(k.starts_with("成り立つ（真）") && k.contains("ほかの行で決めた数"), "{k}");
    let k = plain("e=3 ; e^(2)=8");
    assert!(k.starts_with("成り立たない（偽）") && k.contains("ほかの行で決めた数"), "{k}");
    assert!(plain("e=3").contains("この行の値で読み直します"));
    // 置換の単位元 e=(1 2) は、数ではない
    assert!(!plain("e=(1 2) ; s=(1 2 3) ; s^(3)=e").contains("ほかの行で決めた数"));
    // 元 1 つの {1} を小数部分と読んだ断りを残さない
    let _ = graph_core::ellipsis::take_readings();
    let k = plain("A=(⦃1,2,3⦄) ; B=(⦃2,3,4⦄) ; A-B= @fracpart(1)");
    assert!(k.starts_with("成り立つ（真）") && graph_core::ellipsis::take_readings().iter().all(|r| !r.latex.contains("小数部分")), "{k}");
    // 置換の名前 π・円周率の積には、素数の個数の注を付けない
    let k = read(&["@forall(g∈(0,∞)) @int(x,-∞,∞)(((1)/(pi (g^(2)+x^(2))))) =1"]);
    assert!(k.contains("（偽）") && !k.contains("素数"), "{k}");
    // ふつうの読みで真の行には、何も足さない
    for rows in [vec!["pi (3)=3 pi"], vec!["@mixed(1,1,2)=((3)/(2))"], vec!["A=(⦃1,2⦄)", "B=(⦃1⦄)", "A-B=⦃0,1⦄"]] {
        let k = read(&rows);
        assert!(k.contains("（真）") && !k.contains("読みました（"), "{k}");
    }
}

/// 描いた後の種類の文（画面に出るもの）。式のまま計算できる恒等式は、描く道が答えるので、注を重ねない
#[test]
fn identities_are_told_once_when_drawn() {
    let drawn = |src: &str| {
        graph_core::mesh::set_fixed_timing(true);
        graph_core::definitions("");
        let tau = std::f64::consts::TAU;
        graph_core::plot(src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 40, 20, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0).ok().unwrap().kind()
    };
    for row in ["sin ^(2)x+ cos ^(2)x=1", "cos ^(2)x+ sin ^(2)x=1", "sin ^(2)y+ cos ^(2)y=1", "sin ^(2)(2x)+ cos ^(2)(2x)=1", "( sin x+ cos x)^(2)=1+2 sin x cos x", "@sum(i,0,2) @prodset(j; j≠i) ((x-j)/(i-j))=1", "x^(3)+1=(x+1)(x^(2)-x+1)"] {
        let k = drawn(row);
        assert_eq!(k.matches("恒等式").count(), 1, "{row}: {k}");
    }
    // 本当に値の小さい式は、恒等式ではない
    let k = drawn("10^(-20)(x^(2)+y^(2)-1)=0");
    assert!(!k.contains("恒等式"), "{k}");
    assert!(drawn("sin ^(2)x+ cos ^(2)x=2").contains("（偽）"));
    assert!(drawn("x^(3)+1=(x+1)(x^(2)+x+1)").contains("恒等式としては偽: x = 1 で 左 − 右 = −4"));
}

/// 文字を求める方程式・曲線の式には、真とも偽とも言わない
#[test]
fn equations_to_solve_are_left_alone() {
    for row in ["x^(2)=x+1", "x^(2)+y^(2)=1", "(x^(2)+y^(2))^(2)=x^(2)-y^(2)", "sin x= cos x", "(x-1)(x-2)=0", "e^(x)=x+2", "x^(2)-y^(2)=1", "@int(t,0,x)(sin t) =1", "sin nx= cos nx", "sin (n+1)x= sin nx", "a sin x+b=b cos x+a"] {
        let k = read(&[row]);
        assert!(!k.contains("（真") && !k.contains("（偽") && !k.contains("としては偽"), "{row}: {k}");
    }
}

/// 式を決めていない関数への条件・関数を求める方程式を、偽と言わない
#[test]
fn conditions_on_a_function_are_not_refuted() {
    for rows in [vec!["f(x+1)=f(x)+1"], vec!["f(2x)=2f(x)"], vec!["f(0)=1"], vec!["f'(0)=3", "f(x+y)=f(x)+f(y)"], vec!["f(x)f(-x)=1", "f(0)=1"], vec!["f(x)^(2)=f(x)"]] {
        let k = read(&rows);
        assert!(!k.contains("（偽）"), "{rows:?}: {k}");
    }
    // 複素数の z の式と、条件の行の下の答えに、逆の注を足さない
    let k = read(&["z+ conj(z) =0", "z^(2)= abs(z)^(2)"]);
    assert!(!k.contains("（真"), "{k}");
}

/// 表示範囲の中だけで打ち切った級数を、範囲の外の点（x = 100）の反例に使わない
#[test]
fn a_cut_off_series_is_no_counterexample() {
    let j = "J(x)= @sum(k,0,∞) (((-1)^(k))/((k!)^(2)))(((x)/(2)))^(2k)";
    let k = read(&[j, "@forall(x) xJ''(x)+J'(x)+xJ(x)=0"]);
    assert!(k.contains("（真）"), "{k}");
    // 係数を比べられない形でも、正しい文を偽と言わない
    let k = read(&[j, "@forall(x) J(x)<=1"]);
    assert!(!k.contains("（偽）"), "{k}");
}

/// n = 0 から始まる和の sup |sin nx| は、初めの項が 0。1 から始まる和と同じ値にしない
#[test]
fn the_first_term_of_a_sum_of_suprema() {
    let k = read(&["@sum(n,0,∞) @sup(x∈ℝ) abs(((sin nx)/(2^(n))))=2"]);
    assert!(!k.contains("（真）"), "{k}");
    let k = read(&["@sum(n,1,∞) @sup(x∈ℝ) abs(((sin nx)/(2^(n))))=1"]);
    assert!(k.contains("（真）"), "{k}");
}

/// 上の行で決めた関数が、微分方程式の解かを、図の注に書く（名前・変数によらない）
#[test]
fn a_solution_given_above_is_checked() {
    let x = "x(t)=e^(-t) cos 2t";
    assert!(read(&[x, "x''+2x'+5x=0"]).contains("上の行の x(t) は、この方程式の解です"));
    assert!(read(&[x, "x''+2x'+4x=0"]).contains("この方程式の解ではありません"));
    let k = read(&["f(0)=1", "f'(x)=f(x)", "f''(x)=-f(x)"]);
    assert!(k.contains("この方程式の解ではありません"), "{k}");
}
