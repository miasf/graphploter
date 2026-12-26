//! 円の上の弧長の積分 $\oint_{|z|=r}f\,|dz|$（`core/src/discrete/arcs.rs`・`exact/path_integral.rs`）と、値が複素数で限りなく大きくなる極限
//! （`core/src/limits_state/complex_ends.rs`）。真と偽・発散と収束を対で。値は手計算（$\frac{2\pi r}{|r^2-|a|^2|}$・留数）

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;
use std::f64::consts::PI;

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

fn kind(defs: &[&str], row: &str) -> String {
    sheet(defs).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn value(row: &str) -> [f64; 2] {
    let v = Sets::new().mesh(row).values();
    [v[5], v[6]]
}

fn arc(path: &str, f: &str) -> String {
    format!("@intset((z),{path}; {{absd_z}})({f})")
}

#[track_caller]
fn pairs(rows: &[(String, String)]) {
    for (yes, no) in rows {
        assert!(kind(&[], yes).starts_with("成り立つ（真）"), "{yes}: {}", kind(&[], yes));
        assert!(kind(&[], no).contains("（偽）"), "{no}: {}", kind(&[], no));
    }
}

#[test]
fn values_and_exact_equations() {
    for (path, f, want) in [
        ("abs(z)=2", "((1)/(abs(z-1)^(2)))", 4.0 * PI / 3.0),
        // 点が輪の外
        ("abs(z)=2", "((1)/(abs(z-3)^(2)))", 4.0 * PI / 5.0),
        ("abs(z)=1", "((1)/(abs(z-i/2)^(4)))", 160.0 * PI / 27.0),
        ("abs(z-1)=2", "((1)/(abs(z+i)^(2)))", 2.0 * PI),
        ("abs(z)=3", "1", 6.0 * PI),
        ("abs(z)=2", "((5)/(abs(2z-1)^(2)))", 20.0 * PI / 15.0),
    ] {
        let v = value(&arc(path, f));
        assert!((v[0] - want).abs() < 1e-9 * want && v[1] == 0.0, "{path} {f}: {v:?} ≠ {want}");
    }
    let row = |path: &str, f: &str, right: &str| format!("{}={right}", arc(path, f));
    pairs(&[
        (row("abs(z)=2", "((1)/(abs(z-1)^(2)))", "((4 pi)/(3))"), row("abs(z)=2", "((1)/(abs(z-1)^(2)))", "((2 pi)/(3))")),
        (row("abs(z)=2", "((1)/(abs(z-3)^(2)))", "((4 pi)/(5))"), row("abs(z)=2", "((1)/(abs(z-3)^(2)))", "-((4 pi)/(5))")),
        (row("abs(z)=1", "((1)/(abs(z-i/2)^(4)))", "((160 pi)/(27))"), row("abs(z)=1", "((1)/(abs(z-i/2)^(4)))", "((16 pi)/(9))")),
        (row("abs(z-1)=2", "((1)/(abs(z+i)^(2)))", "2 pi"), row("abs(z-1)=2", "((1)/(abs(z+i)^(2)))", "4 pi")),
    ]);
}

/// 定義どおりに $z=re^{it}$ と置いた行と同じ値。向きを逆にしても長さの積分は同じ
#[test]
fn same_as_the_definition() {
    for (r, a) in [("2", "1"), ("1", "3"), ("2", "i")] {
        let whole = value(&arc(&format!("abs(z)={r}"), &format!("((1)/(abs(z-{a})^(2)))")))[0];
        let written = value(&format!("@int(t,0,2 pi)(({r})/(abs({r}e^(it)-{a})^(2)))"))[0];
        let back = value(&format!("@intset((z),abs(z)={r}; {{absd_z}},{{rev}})(((1)/(abs(z-{a})^(2))))"))[0];
        assert!((whole - written).abs() < 1e-9 && (whole - back).abs() < 1e-9, "r={r} a={a}: {whole} {written} {back}");
    }
}

/// 輪の上の点: $\frac1{|z-a|^2}$・$\frac1{|z-a|}$ は発散、$\frac1{\sqrt{|z-a|}}$ は収束（$\sqrt2\,B(\frac14,\frac12)$）
#[test]
fn points_on_the_circle() {
    for f in ["((1)/(abs(z-2)^(2)))", "((1)/(abs(z-2)))", "((1)/(abs(z+2i)^(2)))"] {
        let k = kind(&[], &arc("abs(z)=2", f));
        assert!(k.starts_with("誤り") && k.contains("発散"), "{f}: {k}");
        let k = kind(&[], &format!("{}=1", arc("abs(z)=2", f)));
        assert!(!k.contains("（真）"), "{f}: {k}");
    }
    let v = value(&arc("abs(z)=1", "((1)/(sqrt(abs(z-1))))"))[0];
    assert!((v - 7.416298709205487).abs() < 1e-6, "{v}");
}

/// 半径・点・中心が決めていない文字。名前を変えても同じ
#[test]
fn letters() {
    for (r, a) in [("r", "a"), ("R", "b"), ("s", "w")] {
        let left = arc(&format!("abs(z)={r}"), &format!("((1)/(abs(z-{a})^(2)))"));
        pairs(&[
            (format!("{left}=((2 pi {r})/(abs({r}^(2)-abs({a})^(2))))"), format!("{left}=((2 pi)/(abs({r}^(2)-abs({a})^(2))))")),
        ]);
        // 絶対値を外すと、点が輪の外のときに符号が違う
        let k = kind(&[], &format!("{left}=((2 pi {r})/({r}^(2)-abs({a})^(2)))"));
        assert!(k.contains("（偽）"), "{k}");
        let k = kind(&[], &format!("{left}=((2 pi {r})/(abs(abs({a})^(2)-{r}^(2))))"));
        assert!(!k.contains("（偽）") && !k.starts_with("誤り"), "{k}");
    }
    let unit = |f: &str| arc("abs(z)=1", f);
    pairs(&[
        (format!("{}=((2 pi(1+abs(a)^(2)))/(abs(1-abs(a)^(2))^(3)))", unit("((1)/(abs(z-a)^(4)))")), format!("{}=((2 pi)/(abs(1-abs(a)^(2))^(3)))", unit("((1)/(abs(z-a)^(4)))"))),
        (format!("{}=2 pi R/abs(R^(2)-abs(a-c)^(2))", arc("abs(z-c)=R", "((1)/(abs(z-a)^(2)))")), format!("{}=2 pi R/abs(R^(2)-abs(a+c)^(2))", arc("abs(z-c)=R", "((1)/(abs(z-a)^(2)))"))),
        (format!("{}=2 pi r", arc("abs(z)=r", "1")), format!("{}=pi r^(2)", arc("abs(z)=r", "1"))),
        (format!("{}=2 pi r^(3)", arc("abs(z)=r", "abs(z)^(2)")), format!("{}=2 pi r^(2)", arc("abs(z)=r", "abs(z)^(2)"))),
    ]);
    // z でない文字
    assert!(kind(&[], "@intset((w),abs(w)=2; {absd_w})(((1)/(abs(w-1)^(2))))=((4 pi)/(3))").starts_with("成り立つ（真）"));
}

/// $\lim(t+i)$ は、実の向きの $+\infty$ でなく、値が複素数の $\infty$
#[test]
fn limits_that_leave_the_real_line() {
    for row in ["@lim(t,∞) (t+i)", "@lim(t,∞) (-t+i)", "@lim(n,∞) (n+i)", "@lim(t,∞) (1+it)", "@lim(t,∞) (t+it)", "@lim(t,∞) (t^(2)-3i)"] {
        let k = kind(&[], row);
        assert!(k.starts_with("値: ∞（値が複素数で"), "{row}: {k}");
    }
    assert!(kind(&[], "@lim(t,∞) (1+it)").contains("虚部が +∞"));
    // 実数の値の極限は、今までどおり向きつき
    assert_eq!(Sets::new().mesh("@lim(t,∞) (t+1)").values()[5], f64::INFINITY);
    assert_eq!(Sets::new().mesh("@lim(t,∞) (i*i*t)").values()[5], f64::NEG_INFINITY);
    for (yes, no) in [
        ("@lim(t,∞) (t+i)=∞", "@lim(t,∞) (t+i)=-∞"),
        ("@lim(t,∞) (-t+i)=∞", "@lim(t,∞) (-t+i)=5"),
        ("@lim(t,∞) ((t+i)/(t))=1", "@lim(t,∞) ((t+i)/(t))=i"),
        ("@lim(t,∞) (t+1)=∞", "@lim(t,∞) (t+1)=-∞"),
    ] {
        assert!(kind(&[], yes).starts_with("成り立つ（真）"), "{yes}: {}", kind(&[], yes));
        assert!(kind(&[], no).starts_with("成り立たない（偽）"), "{no}: {}", kind(&[], no));
    }
    // 右下の厳密値の欄も、同じ答え
    let told = |row: &str| match graph_core::exact::evaluate(row, &Default::default()).outcome {
        graph_core::exact::Outcome::NotExist(s) => s,
        o => format!("{o:?}"),
    };
    for row in ["@lim(t,∞) (t+i)", "@lim(t,∞) (-t+i)", "@lim(n,∞) (n-2i)"] {
        assert!(told(row).contains("複素数の ∞") && !told(row).contains("+∞ に"), "{row}: {}", told(row));
    }
    assert!(told("@lim(t,∞) (t+1)").contains("+∞ に発散"), "{}", told("@lim(t,∞) (t+1)"));
    assert!(told("@lim(t,∞) (1-t)").contains("−∞ に発散"), "{}", told("@lim(t,∞) (1-t)"));
    // 有限の値に近づくもの・振動するものは、∞ と言わない
    for row in ["@lim(t,∞) ((1+it)/(t))", "@lim(t,∞) e^(it)", "@lim(n,∞) (((1+i)/(2)))^(n)"] {
        assert!(!kind(&[], row).contains('∞'), "{row}: {}", kind(&[], row));
    }
}
