//! 複素数・複素解析の教科書の書き方（core/src/complex_given.rs）: 条件・文字の決め方を上の行に書いた式、∀ を省いた公式。
//!
//! 表 `data/complex_given.txt` は 1 行に 1 つ: 期待（T 真・F 偽・? 真偽を言わない）・タブ・行（` ; ` で区切り、最後が調べる行）。答えは手計算。
//! 図を描く行（$\lvert z\rvert=1$ の下の $\bar z=z$）の偽は「…の下では偽」の注になる。図は変わらない

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn truth(kind: &str) -> char {
    if kind.starts_with("成り立つ（真）") {
        'T'
    } else if ["（偽）", "の下では偽", "恒等式としては偽"].iter().any(|w| kind.contains(w)) {
        'F'
    } else {
        '?'
    }
}

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    let mut bad = Vec::new();
    for l in include_str!("data/complex_given.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(6) {
        let (want, rows) = l.split_once('\t').expect("タブ");
        let rows: Vec<&str> = rows.split(" ; ").collect();
        let k = kind(&rows);
        if !want.starts_with(truth(&k)) {
            bad.push(format!("{l}\n    → {k}"));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

macro_rules! parts {
    ($($name:ident $k:expr),*) => {
        $(
            #[test]
            fn $name() {
                table($k);
            }
        )*
    };
}

parts!(rows_1 0, rows_2 1, rows_3 2, rows_4 3, rows_5 4, rows_6 5);

/// 条件の行の図は変わらない: |z|=1 は円のまま。下の行の図も、真偽を足しても描く
#[test]
fn the_pictures_stay() {
    let drawn = |rows: &[&str]| !matches!(Sheet::new(rows).read(rows.len() - 1).unwrap().plot, Plot::Multi(v) if v.is_empty());
    assert!(drawn(&["abs(z)=1"]));
    assert_eq!(kind(&["abs(z)=1"]), "陰関数");
    assert!(drawn(&["abs(z)=1", "conj(z) =((1)/(z))"]));
    assert!(drawn(&["abs(z)=1", "conj(z) =z"]));
    // 点の集合を描く行は、条件があっても、主張と読まない
    for row in ["abs(z-1)=1", "Re z=((1)/(2))"] {
        assert_eq!(kind(&["abs(z)=1", row]), kind(&[row]), "{row}");
    }
    // 文字の決め方だけの下の、点の集合の式
    assert_eq!(kind(&["z=x+iy", "abs(z-1)= abs(z+i)"]), kind(&["abs(z-1)= abs(z+i)"]));
}

/// 条件を満たす値によって変わる文・条件が両立しない文は、真とも偽とも言わない
#[test]
fn undetermined_rows() {
    for (rows, want) in [
        (&["abs(z)= abs(w)=1", "abs(z+w)=2"][..], "上の行だけからは決まりません"),
        (&["abs(z)=1", "abs(w)=1", "zw=1"], "上の 2 行だけからは決まりません"),
    ] {
        let k = kind(rows);
        assert!(k.starts_with(want), "{rows:?}: {k}");
    }
    // 値を決める文字 r のある行は、主張ではない
    let k = kind(&["abs(z)=r"]);
    assert_eq!(truth(&k), '?', "{k}");
}

/// 引数を略した偏微分を、定数の微分 0 と読まない
#[test]
fn partials_of_functions_with_letters() {
    let (u, v) = ("u(r, theta )=r^(n) cos n theta", "v(r, theta )=r^(n) sin n theta");
    for (row, want) in [
        ("@diff(r) u =0", 'F'),
        ("@diff(theta) v =0", 'F'),
        ("@diff(r) u =((1)/(r)) @diff(theta) v", 'T'),
        ("@diff(r) u = @diff(theta) v", 'F'),
        ("u_(r)=((1)/(r)) {v_theta}", 'T'),
        ("{v_theta} =0", 'F'),
    ] {
        let k = kind(&[u, v, row]);
        assert_eq!(truth(&k), want, "{row}: {k}");
    }
}
