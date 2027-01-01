//! 担当 kc7: 整数・組合せ・漸化式・群と環の教科書の公式を、書いてあるとおり（∀ を省いた形・条件を上の行に書いた形・名前や係数を変えた形）に
//! 入れた行が、正しい真偽で答えること。正しい主張と、少しだけ違う主張の対。
//!
//! 答えは手計算で決めた表 `data/number_algebra.tsv`（番号・分野・行（LaTeX。`;;` で区切り、終わりが調べる文）・答え・理由）。
//! `data/number_algebra.txt` は、その行を画面が計算エンジンの文に直したもの（同じ順。web の `latexNumberAlgebra.test.ts` が、今の変換と同じか・
//! 条件の行が画面で届くかを見る）。読む側は core/src/textbook の whole_claims.rs・any_group.rs・group_theorems.rs・letter_orders.rs・
//! number_names.rs・indexed_claims.rs・graph_counts.rs と、core/src/judge の prime_powers.rs・whole_rules.rs・strong_divisibility.rs・index_grids.rs
use graph_core::equation::Space;
use graph_core::eval::Params;

/// 数か分数 `((1)/(2))`
fn number(t: &str) -> Option<f64> {
    let t = t.replace(['(', ')', ' '], "");
    match t.split_once('/') {
        Some((a, b)) => Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?),
        None => t.parse().ok(),
    }
}

/// 一覧の行 `rows` の、終わりの行の種類の文。画面と同じく、自分の行も定義の一覧に入れる
fn read(rows: &[&str]) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let (row, above) = rows.split_last().expect("行");
    let (mut params, mut lines) = (Params::new(), Vec::new());
    for p in above {
        // 数だけを決めた行 a_1=1 はスライダー（名前は a1）
        let slider = p.split_once('=').filter(|(n, _)| n.trim().chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).and_then(|(n, v)| Some((n.trim().replace('_', ""), number(v)?)));
        match slider {
            Some((n, v)) => drop(params.insert(n, v.into())),
            None => lines.push(*p),
        }
    }
    lines.push(row);
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(&lines.join("\n"), &mut own, &params)?;
    graph_core::views::look(&own[0], &params, &Space::standard(), [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0], true, "line=true").map(|l| l.kind)
}

fn table(part: usize) {
    const PARTS: usize = 6;
    let pick = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<_>>();
    let (want, rows) = (pick(include_str!("data/number_algebra.tsv")), pick(include_str!("data/number_algebra.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    let wrong: Vec<String> = std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            want.iter().zip(rows).filter_map(|(w, row)| {
                let w: Vec<&str> = w.split('\t').collect();
                let got = read(&row.split(" ; ").collect::<Vec<_>>());
                let text = format!("{got:?}");
                // 決めた数列の名前に、違う式を書いた行は「前の行の a_n とは違う数列です」
                let text = text.replace("とは違う数列です", "とは違う数列です（偽）");
                let fine = match w[3].strip_suffix('?') {
                    // 真偽を言わない行（値を決める行・図の行・文字の値で変わる式など）。反対の答えを言わない
                    Some(t) => !text.contains(if t == "真" { "（偽）" } else { "（真）" }),
                    None => text.contains(&format!("（{}）", w[3])) && !text.contains(if w[3] == "真" { "（偽）" } else { "（真）" }),
                };
                (!fine).then(|| format!("{} 番 {}\n    答え {}、判定 {text}", w[0], w[2], w[3]))
            }).collect()
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn textbook_rows_1() {
    table(0);
}

#[test]
fn textbook_rows_2() {
    table(1);
}

#[test]
fn textbook_rows_3() {
    table(2);
}

#[test]
fn textbook_rows_4() {
    table(3);
}

#[test]
fn textbook_rows_5() {
    table(4);
}

#[test]
fn textbook_rows_6() {
    table(5);
}

/// 条件として読めない行があるときは、偽と言わない
#[test]
fn unread_conditions_are_not_ignored() {
    for rows in [
        &["isprime (p)=1", "p は双子素数の小さいほう", "mod((p)-(1),4)=0"][..],
        &["a,b∈G", "a と b は位数 2", "ab=ba"],
        &["H<=G", "G は単純群", "H⊴G"],
    ] {
        let got = format!("{:?}", read(rows));
        assert!(!got.contains("（偽）") && !got.contains("（真）"), "{rows:?}: {got}");
    }
}

/// 自分で決めた名前は、自分の行の意味のまま（フィボナッチ数列・スターリング数・どの群でも、とは読まない）
#[test]
fn own_names_keep_their_meaning() {
    for (rows, want) in [
        (&["F_(n)=n^(2)", "@forall(n∈ℕ) F_(n+1)=F_(n)+2n+1"][..], "（真）"),
        (&["F_(n)=n^(2)", "@forall(n∈ℕ) F_(n+2)=F_(n+1)+F_(n)"], "（偽）"),
        (&["S(a,b)=a+b", "S(4,2)=6"], "（真）"),
        (&["p(x)=x^(2)", "p(5)=25"], "（真）"),
        (&["G=S_3", "@forall(a∈G) @forall(b∈G) ab=ba"], "（偽）"),
    ] {
        let got = format!("{:?}", read(rows));
        assert!(got.contains(want), "{rows:?}: {got}");
    }
}

/// これから名前を決めるかもしれない漸化式は、知られた数の漸化式と違っても、偽と言わない
#[test]
fn other_recurrences_are_not_false() {
    for rows in [&["B_(n+1)= @sum(k,0,n) B_(k)"][..], &["D_(n)=n(D_(n-1)+D_(n-2))"], &["S(n,k)=S(n-1,k)+S(n-1,k-1)"]] {
        let got = format!("{:?}", read(rows));
        assert!(!got.contains("（偽）") && !got.contains("（真）"), "{rows:?}: {got}");
    }
}

/// つないだ文の部分を、その文自身を条件にして「真」としない
#[test]
fn a_joined_row_does_not_assume_itself() {
    for row in [
        "mod((n^(2))-(0),3)=0∧mod((n^(2))-(1),3)=0",
        "mod((n^(2))-(0),3)=0∨mod((n^(2))-(2),3)=0",
        "mod((n)-(0),2)=0∧mod((n)-(1),2)=0",
    ] {
        let got = format!("{:?}", read(&[row]));
        assert!(!got.contains("（真）"), "{row}: {got}");
    }
    let got = format!("{:?}", read(&["mod((n^(2))-(0),3)=0∨mod((n^(2))-(1),3)=0"]));
    assert!(got.contains("（真）"), "{got}");
}

/// 名前を決める行（条件で決める関数・曲面・集合の列・環）は、決めていない数や環の主張と読まない
#[test]
fn defining_rows_stay_definitions() {
    for (rows, want) in [
        (&["d=g(a,b):⇔d∣a∧d∣b∧ @forall(e∈ℕ) e∣a∧e∣b⇒e<=d"][..], "gの定義"),
        (&["S(u,v)=((2+ cos v) cos u,(2+ cos v) sin u, sin v)"], "Sの定義"),
        (&["R=ℤ/12ℤ", "R は整域"], "（偽）"),
        (&["F_(n+2)=F_(n+1)∪(F_(n)+4)"], "定義（集合の漸化式）"),
    ] {
        let got = format!("{:?}", read(rows)).replace(' ', "");
        assert!(got.contains(want) && !got.contains("フィボナッチ"), "{rows:?}: {got}");
    }
    // f(ab)=f(a)f(b) の f は写像
    let got = format!("{:?}", read(&["@forall(a∈G) @forall(b∈G) f(ab)=f(a)f(b)"]));
    assert!(!got.contains("（偽）"), "{got}");
}

/// 数列を決める行だけのとき、値の無い文字は主張の反例にしない
#[test]
fn a_lone_recurrence_is_not_judged() {
    for row in ["a_(n)=a_(n-1)+d", "a_(n+1)=ra_(n)", "a_(n)=a+(n-1)d", "a_(n+1)=pa_(n)+q"] {
        let got = format!("{:?}", read(&[row]));
        assert!(!got.contains("（偽）") && !got.contains("（真）"), "{row}: {got}");
    }
}
