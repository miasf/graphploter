//! 一様収束の定義の式 $\lim_{n\to\infty}\sup_{x\in I}|f_n(x)-f(x)|$ と、ε–N で書いた文。答えは手計算（端と停留点の値の極限）。
//! 短い書き方・定義の式そのまま・名前や範囲を変えた例を、真の行と偽の行の対にする
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
}

/// 番号が大きいほど細くなって動く山。区間を等分した点の値では 0 に見える
#[test]
fn moving_bumps() {
    for (f, top) in [
        ("(nx)/(1+n^(2)x^(2))", "1/2"),
        ("nx(1-x)^(n)", "1/e"),
        ("nxe^(-nx)", "1/e"),
        ("x^(n)-x^(2n)", "1/4"),
    ] {
        let rule = format!("f_(n)(x)={f}");
        let claim = |v: &str| format!("@lim(n,∞) @max(x,0,1) abs(f_(n)(x))={v}");
        judged(true, &[&rule, &claim(top)]);
        judged(false, &[&rule, &claim("0")]);
        // 書き下した式でも
        judged(true, &[&format!("@lim(n,∞) @max(x,0,1) abs({f})={top}")]);
        // 名前を付けたノルム
        let norm = format!("M_(n)=@max(x,0,1) abs({f})");
        judged(true, &[&norm, &format!("@lim(n,∞) M_(n)={top}")]);
        judged(false, &[&norm, "@lim(n,∞) M_(n)=0"]);
    }
}

#[test]
fn norms_going_to_zero() {
    for (range, f) in [
        ("x∈[0,1]", "x/n"),
        ("x∈[0,1]", "x^(n)(1-x)"),
        ("x∈[0,1/2]", "x^(n)"),
        ("x∈[1,2]", "(nx)/(1+n^(2)x^(2))"),
        ("x∈ℝ", "x/(1+n^(2)x^(2))"),
        ("x∈ℝ", "x/(1+nx^(2))"),
        ("x∈ℝ", "sin(nx)/sqrt(n)"),
    ] {
        judged(true, &[&format!("@lim(n,∞) @sup({range}) abs({f})=0")]);
        judged(false, &[&format!("@lim(n,∞) @sup({range}) abs({f})=1")]);
    }
    // 端が開いていても、上限は端の極限
    judged(true, &["@lim(n,∞) @sup(x∈[0,1)) abs(x^(n))=1"]);
    judged(false, &["@lim(n,∞) @sup(x∈[0,1)) abs(x^(n))=0"]);
    // ほかの文字・差の形
    judged(true, &["g_(k)(t)=t^(2)/k", "@lim(k,∞) @max(t,0,3) abs(g_(k)(t))=0"]);
    judged(true, &["f_(n)(x)=(nx+1)/n", "f(x)=x", "@lim(n,∞) @sup(x∈ℝ) abs(f_(n)(x)-f(x))=0"]);
    judged(false, &["f_(n)(x)=(nx+1)/n", "f(x)=x", "@lim(n,∞) @sup(x∈ℝ) abs(f_(n)(x)-f(x))=1"]);
    // 限りなく大きくなる上限
    judged(true, &["@lim(n,∞) @max(x,0,1) abs(n^(2)x(1-x)^(n))=∞"]);
    judged(false, &["@lim(n,∞) @max(x,0,1) abs(n^(2)x(1-x)^(n))=0"]);
}

/// 停留点を式で解けない形は、等分した点の値だけで真とも偽とも言わない
#[test]
fn samples_do_not_decide() {
    for v in ["0", "1"] {
        let k = kind(&["f_(n)(x)=e^(x+sin(x)/n)", &format!("@lim(n,∞) @max(x,-1,1) abs(cos(f_(n)(x))-x)={v}")]);
        assert!(!k.contains("成り立つ（真）"), "{k}");
    }
    // 上からの評価で決まる形（√u − √v）
    for (v, truth) in [("0", true), ("1", false)] {
        judged(truth, &["f_(n)(x)=sqrt(x^(2)+1/n^(2))", &format!("@lim(n,∞) @max(x,-1,1) abs(f_(n)(x)-abs(x))={v}")]);
    }
}

/// ε–N の文のまま。各点収束（∀x が外）と一様収束（∀x が中）は別の文
#[test]
fn statements_with_epsilon() {
    let uniform = |range: &str| format!("@forall({{varepsilon}}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) @forall({range}) abs(f_(n)(x))<{{varepsilon}}");
    let pointwise = |range: &str| format!("@forall({range}) @forall({{varepsilon}}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) abs(f_(n)(x))<{{varepsilon}}");
    judged(true, &["f_(n)(x)=x/n", &uniform("x,0,1")]);
    judged(false, &["f_(n)(x)=x/n", &uniform("x∈ℝ")]);
    judged(true, &["f_(n)(x)=x^(n)", &pointwise("x∈[0,1)")]);
    judged(false, &["f_(n)(x)=x^(n)", &uniform("x∈[0,1)")]);
    judged(true, &["f_(n)(x)=(nx)/(1+n^(2)x^(2))", &pointwise("x,0,1")]);
    judged(false, &["f_(n)(x)=(nx)/(1+n^(2)x^(2))", &uniform("x,0,1")]);
    judged(true, &["f_(n)(x)=x/(1+n^(2)x^(2))", &uniform("x∈ℝ")]);
}

/// 振動する数列は、偶数と奇数の番号に分けて
#[test]
fn oscillating_sequences() {
    let tail = "@forall({varepsilon}∈(0,∞)) @exists(N∈ℕ)";
    let cauchy = format!("{tail} @forall(m∈ℤ∩[N,∞)) @forall(n∈ℤ∩[N,∞)) abs(a_(m)-a_(n))<{{varepsilon}}");
    judged(false, &["a_(n)=(-1)^(n)", &cauchy]);
    judged(true, &["a_(n)=1/n", &cauchy]);
    let limit = |l: &str| format!("{tail} @forall(n∈ℤ∩[N,∞)) abs(a_(n)-{l})<{{varepsilon}}");
    judged(false, &["a_(n)=(-1)^(n)", &limit("1")]);
    judged(false, &["a_(n)=(-1)^(n)", &format!("@exists(L∈ℝ) {}", limit("L"))]);
    judged(true, &["a_(n)=(-1)^(n)/n", &limit("0")]);
    judged(false, &["a_(n)=1+(-1)^(n)/n", &limit("0")]);
    judged(true, &["a_(n)=1+(-1)^(n)/n", &limit("1")]);
}
