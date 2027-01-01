//! 確率・統計の、教科書の書き方のままの主張（core/src/textbook/chance の claims・named・transforms・tendency・unions・listed）。
//!
//! 行の表は data/chance_claims.txt: `真|行 ; 行`・`偽|…`。終わりの行を読む（前の行は条件・分布・名前の行）。
//! 真偽は手計算で決めた。前は、ほとんどが誤りの文か「決められません」だった

use graph_core::equation::Space;
use graph_core::eval::Params;

/// 終わりの行の種類の文。画面はふつう、読む行を一覧から除いて渡す
fn kind(rows: &[&str]) -> String {
    read(rows, &rows[..rows.len() - 1])
}

/// 一覧 `before` の下で読む、終わりの行の種類の文
fn read(rows: &[&str], before: &[&str]) -> String {
    let params = Params::new();
    let own = rows.last().expect("行");
    let mut own = [own.to_string()];
    let _defs = match graph_core::generic::install(&before.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return format!("誤り: {e}"),
    };
    match graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true") {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 表の `part` 番目（4 つに分けて並べる）
fn table(part: usize) {
    let text = include_str!("data/chance_claims.txt");
    let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    assert!(lines.len() > 300, "表が短い: {}", lines.len());
    let bad: Vec<String> = lines
        .iter()
        .skip(part)
        .step_by(4)
        .filter_map(|l| {
            let (want, rows) = l.split_once('|').expect("真|行");
            let want = if want == "真" { "成り立つ（真）" } else { "成り立たない（偽）" };
            let rows: Vec<&str> = rows.split(" ; ").collect();
            // 画面は、条件の形の行（P(A∩B)=P(A)P(B) など）には、自分の行も入れた一覧を渡す
            let found = [kind(&rows), read(&rows, &rows)];
            found.iter().find(|k| !k.starts_with(want)).map(|k| format!("{rows:?}\n    {want} のはず: {k}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn claims_0() {
    table(0);
}

#[test]
fn claims_1() {
    table(1);
}

#[test]
fn claims_2() {
    table(2);
}

#[test]
fn claims_3() {
    table(3);
}

/// 理由の書き方: 使った不等式・反例・読み方
#[test]
fn reasons_are_told() {
    for (rows, words) in [
        (&["X>=0", "@prob(@cases(1,X>=a;0)) <=((E[X])/(a))"][..], &["X ≥ 0", "マルコフの不等式", "a は正の数と読みました"][..]),
        (&["@prob(@cases(1,abs(X-E[X])>=a;0)) <=((V[X])/(a^(2)))"], &["チェビシェフの不等式"]),
        (&["e^(E[X])<=E[e^(X)]"], &["イェンセンの不等式"]),
        (&["abs( rho (X,Y))<=1"], &["コーシー・シュワルツ"]),
        (&["@prob(@cases(1,X>=a;0)) <=((E[X])/(a))"], &["反例: ", "X が正の値だけを取るなら成り立ちます"]),
        (&["X∼ Exp ( {lambda} )", "@forall(t) @prob(@cases(1,X>t;0)) =e^(- {lambda} t)"], &["反例: ", "t = -1", "左辺 1"]),
        (&["X∼ Po ( {lambda} )", "Y∼ Po ( mu )", "X+Y∼ Po ( {lambda} + mu )"], &["独立なポアソン分布の和はポアソン分布"]),
        (&["X_(k)∼ Exp ( {lambda} )", "@converges(P,(((1)/(n)) @sum(k,1,n) X_(k)),( {lambda}))"], &["反例: ", "確率収束"]),
    ] {
        let k = kind(rows);
        assert!(words.iter().all(|w| k.contains(w)), "{rows:?}: {k}");
    }
}

/// 公式の主張ではない行: 関数の定義・値や名前を与えた行・図の式には、真偽を言わない
#[test]
fn other_rows_are_not_claims() {
    for rows in [
        &["V(r)=((4)/(3)) pi r^(3)"][..],
        &["V[X]=sigma ^(2)"],
        &["E[X]=mu"],
        &["rho (X,Y)=0"],
        &["P(A)=((1)/(2))"],
        &["P(A∣B)=0.3"],
        &["X∼ Exp ( {lambda} )", "E[X]=m"],
        &["y=E[X]"],
        &["G∼ {Geom} (((3)/(20)))", "a_(n)=E[G∣G>n]-n"],
        &["X∼U(0,1)", "f(a)=E[X∣X>a]"],
    ] {
        let k = kind(rows);
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{rows:?}: {k}");
    }
}

/// 読めない条件の行が同じ確率変数を使っていれば、偽と言わない
#[test]
fn unread_conditions_keep_falsehoods_back() {
    for rows in [&["X∈⦃0,1⦄", "E[X^(2)]=E[X]"][..], &["X=-X", "E[X]>=0"]] {
        let k = kind(rows);
        assert!(!k.contains("（偽）"), "{rows:?}: {k}");
    }
}
