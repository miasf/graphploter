//! 担当 kc7: 整数・組合せ・漸化式・群と環の教科書の公式を、書いてあるとおり（∀ を省いた形・条件を上の行に書いた形・名前や係数を変えた形）に
//! 入れた行が、正しい真偽で答えること。正しい主張と、少しだけ違う主張の対。
//!
//! 答えは手計算で決めた表 `data/number_algebra.tsv`（番号・分野・行（LaTeX。`;;` で区切り、終わりが調べる文）・答え・理由）。
//! `data/number_algebra.txt` は、その行を画面が計算エンジンの文に直したもの（同じ順。web の `latexNumberAlgebra.test.ts` が、今の変換と同じか・
//! 条件の行が画面で届くかを見る）。読む側は core/src/textbook の whole_claims.rs・any_group.rs・group_theorems.rs・letter_orders.rs・
//! number_names.rs・indexed_claims.rs・graph_counts.rs と、core/src/judge の prime_powers.rs・whole_rules.rs・strong_divisibility.rs・index_grids.rs
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 一覧の行 `rows` の、終わりの行の答え。画面と同じく、自分の行も定義の一覧に入れる
fn read(rows: &[&str]) -> Result<String, String> {
    let (row, above) = rows.split_last().expect("行");
    let mut ctx = Sets::new().set("line=true");
    for p in above {
        // 数だけを決めた行 a_1=1 はスライダー（名前は a1）
        ctx = match p.split_once('=').filter(|(n, _)| n.trim().chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).and_then(|(n, v)| Some((n.trim().replace('_', ""), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => ctx.slider(&n, v),
            None => ctx.def(p),
        };
    }
    ctx.def(row).read(row)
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
                let fine = match w[3].strip_suffix('?') {
                    // 真偽を言わない行（値を決める行・図の行など）。反対の答えを言わない
                    Some(t) => got.is_ok() && !text.contains(if t == "真" { "（偽）" } else { "（真）" }),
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
