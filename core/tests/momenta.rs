//! 運動量の成分 $p_x$ と正準方程式（`core/src/views/states/momenta.rs`・`core/src/textbook/solutions.rs`）のテスト。
//! 行の文は `latexToText` の出力。正解は手計算の閉じた形
#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(lines: &[&str], params: &[(&str, f64)]) -> String {
    let sheet = params.iter().fold(Sheet::new(lines), |s, (n, v)| s.param(n, *v));
    match sheet.read(lines.len() - 1) {
        Ok(l) => l.kind.to_string(),
        Err(e) => format!("誤り: {e}"),
    }
}

/// 行が主張なら真偽、`None` は決められない・誤り
fn truth(lines: &[&str], params: &[(&str, f64)]) -> Option<bool> {
    let k = kind(lines, params);
    if k.starts_with("成り立つ（真）") {
        Some(true)
    } else if k.starts_with("成り立たない（偽）") {
        Some(false)
    } else {
        eprintln!("{lines:?}: {k}");
        None
    }
}

#[test]
fn a_component_named_by_a_coordinate_is_one_name() {
    for row in ["x'=p_(x),p_(x)'=-x", "q'=v_(q), @diff(t) v_(q) =-q", "theta '=p_(theta),p_(theta)'=- sin theta"] {
        let k = kind(&[row], &[]);
        assert!(k.contains("微分方程式の系: 状態"), "{row}: {k}");
    }
    // 画面に出る名前
    assert!(kind(&["theta '=p_(theta),p_(theta)'=- sin theta"], &[]).contains("状態 θ, p_θ"));
    // 解を別の行で使う: x = cos t, p_x = −sin t
    let rows = "x'=p_(x),p_(x)'=-x,x(0)=1,p_(x)(0)=0";
    assert_eq!(truth(&[rows, "x(pi)=-1"], &[]), Some(true));
    assert_eq!(truth(&[rows, "p_(x)((pi)/(2))=-1"], &[]), Some(true));
    assert_eq!(truth(&[rows, "p_(x)((pi)/(2))=1"], &[]), Some(false));
}

#[test]
fn numbered_rows_keep_their_reading() {
    // 番号の範囲のある x は番号のまま
    let k = kind(&["p_(x)'=-p_(x),x=[1,…,3]"], &[]);
    assert!(!k.contains("p_x"), "{k}");
    // 時間の微分の無い u_x は、偏微分のまま
    assert_eq!(truth(&["u(x,t)= sin (x-t)", "u_(t)=-u_(x)"], &[]), Some(true));
    assert_eq!(truth(&["u(x,t)= sin (x-t)", "u_(t)=u_(x)"], &[]), Some(false));
}

#[test]
fn canonical_equations_are_a_system() {
    let h = "H(q,p)=(p^(2))/(2)+(q^(2))/(2)";
    let k = kind(&[h, "q'= @diff(p) H , p'=- @diff(q) H"], &[]);
    assert!(k.contains("微分方程式の系: 状態 q, p"), "{k}");
    // 条件をそろえると解を使える: q = cos t, p = −sin t
    let rows = "q'= @diff(p) H , p'=- @diff(q) H , q(0)=1, p(0)=0";
    assert_eq!(truth(&[h, rows, "q(pi)=-1"], &[]), Some(true));
    assert_eq!(truth(&[h, rows, "q(pi)=1"], &[]), Some(false));
    assert_eq!(truth(&[h, rows, "p((pi)/(2))=-1"], &[]), Some(true));
    assert_eq!(truth(&[h, rows, "q(t)^(2)+p(t)^(2)=1"], &[]), Some(true));
    assert_eq!(truth(&[h, rows, "q(t)^(2)+p(t)^(2)=2"], &[]), Some(false));
    // 引数を書いた形
    assert_eq!(truth(&[h, "q'= @diff(p) H(q,p), p'=- @diff(q) H(q,p), q(0)=0, p(0)=2", "q((pi)/(2))=2"], &[]), Some(true));
    // スライダーと、それで決めた数: ω = √(k/m) = 2
    let h = "H(q,p)=(p^(2))/(2m)+(k q^(2))/(2)";
    let (m, k4, k9) = (("m", 1.0), ("k", 4.0), ("k", 9.0));
    assert_eq!(truth(&[h, rows, "q((pi)/(2))=-1"], &[m, k4]), Some(true));
    assert_eq!(truth(&[h, rows, "q((pi)/(2))=-1"], &[m, k9]), Some(false));
    let rows = "q'=p,p'=- {omega} ^(2)q,q(0)=1,p(0)=0";
    assert_eq!(truth(&["{omega}=sqrt((k)/(m))", rows, "q((pi)/(2))=-1"], &[m, k4]), Some(true));
    assert_eq!(truth(&["{omega}=sqrt((k)/(m))", rows, "q((pi)/(3))=-1"], &[m, k4]), Some(false));
    // スライダーを動かしたら計算し直す
    let sheet = Sheet::new(&["{omega}=sqrt((k)/(m))", rows, "q((pi)/(2))=-1"]).param("m", 1.0).param("k", 4.0);
    let used = sheet.read(2).unwrap().used_params;
    assert!(used.contains(&"k".to_string()) && used.contains(&"m".to_string()), "{used:?}");
}
