//! 微分の書き方の残り（de5）: 形式微分 $f\in\mathbb F_p[X]$・同じ微分の違う字・$(u,v)\to(a,a)$ の差の商・括弧の無い条件の場合分け。
//!
//! 1 行 = (上に置いた行, 見る行, 新しい行の印 `line`, 正しい答え)。文は画面の `rowText` の出力のまま。答えは手計算。
//! 値の言葉だけの答え（環の元など）は `Says`。どの組にも、正しい主張と間違った主張を置く

use graph_core::equation::{compile_with, eval_constant_with, Plot, Space};
use graph_core::eval::Params;

#[allow(dead_code)]
enum Want {
    /// 右下の厳密値の LaTeX（`+∞`・`-∞` は、発散の答え）
    Latex(&'static str),
    Number(f64),
    /// 正しい答えとの等式の行（行列・式の答え）が真
    Same(&'static str),
    True,
    False,
    /// 偽か、値が無いと断る（どちらも正しい）
    NotTrue,
    /// 値・真偽が無いと、わけを付けて言う
    Nothing,
    /// 種類の文に入る言葉
    Says(&'static str),
    /// 何が足りないかを書いて断る
    Unread,
}
use Want::*;

type Row = (&'static [&'static str], &'static str, bool, Want);

#[derive(Debug, Default)]
struct Got {
    kind: String,
    error: String,
    values: Vec<f64>,
    number: Option<f64>,
    status: u8,
    latex: String,
    reason: String,
    /// 極限の札（左極限・右極限・多変数の極限）: 値か、「無い」なら NaN。判定できなければ None
    card: Option<f64>,
}

const VIEW: [f64; 6] = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];

/// 画面と同じ順に: 数の行をスライダーに → 描く入口 → 右下の厳密値
fn ask(defs: &[&str], row: &str, line: bool) -> Got {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::equation::set_flat_view(true);
    let settings = if line { "line=true\n" } else { "" };
    let (mut params, mut names, mut values, mut written) = (Params::new(), Vec::new(), Vec::new(), Vec::new());
    for (k, r) in defs.iter().enumerate() {
        let mut own = [r.to_string()];
        let read = graph_core::generic::install(&defs[..k].join("\n"), &mut own, &params).and_then(|_g| compile_with(&own[0], &params, &Space::standard()));
        if let Ok(Plot::Param { name, value, .. }) = read {
            params.insert(name.clone(), value);
            values.extend([value.re, value.im]);
            if let Some((_, v)) = r.split_once('=').filter(|(_, v)| v.trim().parse::<f64>().is_err()) {
                written.push(format!("{name}={v}"));
            }
            names.push(name);
        }
    }
    // 画面と同じく、読む行そのものも並びの終わりに入れる
    let defs = [defs, &[row]].concat().join("\n");
    graph_core::written_sliders(&written.join("\n"));
    let mut got = Got::default();
    {
        let mut own = [row.to_string()];
        match graph_core::generic::install(&defs, &mut own, &params) {
            Ok(_g) => {
                if let Err(e) = graph_core::views::look(&own[0], &params, &Space::standard(), VIEW, true, settings) {
                    got.error = e;
                }
                got.number = eval_constant_with(&own[0], &params).ok().map(|v| v.0);
            }
            Err(e) => got.error = e,
        }
    }
    if got.error.is_empty() {
        graph_core::definitions(&defs);
        graph_core::view_settings(settings);
        let m = graph_core::plot(
            row, &VIEW, 60, 40, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1,
            false, 0,
        );
        if let Ok(m) = m {
            (got.kind, got.values) = (m.kind(), m.values());
            got.card = card(&m.limit_values(), &m.multi_limit());
        }
    }
    let r = graph_core::exact_eval(row, &defs, &names.join(","), &values, &written.join("\n"), 0.0);
    (got.status, got.latex, got.reason) = (r.status(), r.latex(), r.reason());
    got
}

/// `MeshResult::limit_values`・`multi_limit` の並びから、札の答え
fn card(one: &[f64], many: &[f64]) -> Option<f64> {
    if let Some(n) = many.first() {
        let at = *n as usize + 1;
        return match many[at] {
            0.0 => None,
            1.0 => Some(many[at + 1]),
            4.0 => Some(f64::INFINITY),
            _ => Some(f64::NAN),
        };
    }
    let &[_, side, ls, lv, rs, rv, _, value] = one else { return None };
    let end = |state: f64, v: f64| match state {
        1.0 => Some(v),
        2.0 => Some(v.signum() * f64::INFINITY),
        3.0 => Some(f64::NAN),
        _ => None,
    };
    match side {
        _ if !value.is_nan() => Some(value),
        s if s > 0.0 => end(rs, rv),
        s if s < 0.0 => end(ls, lv),
        _ => end(ls, lv).zip(end(rs, rv)).map(|(l, r)| if l == r { l } else { f64::NAN }),
    }
}

impl Got {
    /// 種類の文の真偽（決められない・図だけなら None）
    fn verdict(&self) -> Option<bool> {
        let k = &self.kind;
        if k.starts_with("成り立つ（真）") || k.contains(": 成り立つ（真）") || k.contains("陰関数（恒等式:") {
            Some(true)
        } else if k.starts_with("成り立たない（偽）") || k.contains("成り立たない（偽）") || k.contains("恒等式としては偽") {
            Some(false)
        } else {
            None
        }
    }

    /// 値の成分（`MeshResult::values` の [形, 個数, 長さ, 数値か, 全部, re, im …]）
    fn parts(&self) -> Vec<f64> {
        match self.values.get(..3) {
            Some([shape, count, _]) if *shape <= 2.0 && *count == 1.0 => self.values[5..].iter().step_by(2).copied().collect(),
            _ => self.number.or(self.card.filter(|c| !c.is_nan())).into_iter().collect(),
        }
    }

    fn is(&self, want: &Want, defs: &[&str], line: bool) -> bool {
        let near = |a: f64, b: f64| a == b || (a - b).abs() <= 1e-6 * (1.0 + b.abs());
        let all = |w: &[f64]| self.parts().len() == w.len() && self.parts().iter().zip(w).all(|(a, b)| near(*a, *b));
        let infinite = |sign: &str| self.status == 3 && self.reason.starts_with(sign) && self.reason.contains("∞ に発散");
        match want {
            Latex("+∞") => infinite("+"),
            Latex("-∞") => infinite("−"),
            Latex(w) => self.error.is_empty() && self.status == 1 && self.latex == *w,
            Number(w) if w.is_infinite() => infinite(if *w > 0.0 { "+" } else { "−" }) || all(&[*w]),
            Number(w) => self.error.is_empty() && all(&[*w]),
            Same(row) => self.error.is_empty() && ask(defs, row, line).verdict() == Some(true),
            True => self.verdict() == Some(true),
            False => self.verdict() == Some(false),
            NotTrue => self.verdict() == Some(false) || self.says_nothing(),
            Nothing => self.says_nothing(),
            Says(w) => self.kind.contains(w),
            Unread => !self.error.is_empty() && self.verdict().is_none(),
        }
    }

    fn says_nothing(&self) -> bool {
        // 「写像の微分 Df（フレシェ微分）はありません」も、わけを付けた「無い」
        const WHY: [&str; 7] = ["存在しません", "（フレシェ微分）はありません", "実数になりません", "実数値がありません", "振動", "逆行列はありません", "両側の方向微分はありません"];
        let told = WHY.iter().any(|w| self.error.contains(w) || self.kind.contains(w));
        self.verdict() != Some(true) && !self.parts().iter().any(|v| v.is_finite()) && (self.status == 3 || told || self.card.is_some_and(|c| !c.is_finite()))
    }
}

/// 外れた行を全部並べて落ちる
#[track_caller]
fn check(rows: &[Row]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(defs, row, line, want)| {
            let got = ask(defs, row, *line);
            (!got.is(want, defs, *line)).then(|| format!("{} ; {row}\n    {got:?}", defs.join(" ; ")))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 行のうち {} 行が違う:\n{}", rows.len(), wrong.len(), wrong.join("\n"));
}

/// $X^3+2X$ の導関数は $3X^2+2=2$（$\mathbb F_3$）。どの字で書いても同じ
#[test]
fn formal_derivative() {
    check(&[
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)", false, Says("値 2")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f'", false, Says("値 2")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"Df", false, Says("値 2")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"D(f)", false, Says("値 2")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"@diff(X) f(X)", false, Says("値 2")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"@diff(X) f", false, Says("値 2")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(2)", false, Says("値 2")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)=2", false, True),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)=3X^(2)+2", false, True),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)=0", false, False),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)=X", false, False),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f''=0", false, True),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f(2)", false, Says("値 0")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"2f(X)", false, Says("値 2X³ + X")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X"], r"f∈ {vec_F}_3 @gauss(X)", false, True),
    ]);
}

/// $fg=X^5+2X$、$(fg)'=2X^4+2$
#[test]
fn product_rule() {
    check(&[
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"D(fg)=D(f)g+fD(g)", false, True),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"D(fg)=D(f)D(g)", false, False),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"(fg)'=f'g+fg'", false, True),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"(fg)'=f'g-fg'", false, False),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"(fg)'", false, Says("値 2X⁴ + 2")),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"f(X)g(X)", false, Says("値 X⁵ + 2X")),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"(f^(3))'=0", false, True),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"(f^(2))'=0", false, False),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"D(g^(3))=0", false, True),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"D(g^(2))=0", false, False),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"(f+g)'=f'+g'", false, True),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)", r"f(X)=X^(3)+2X", r"g(X)=X^(2)+1"], r"(f+g)'=f'", false, False),
    ]);
}

/// 式を決めていない多項式: $f,f',f''$ を文字にして比べ、違えば小さい多項式で反例
#[test]
fn undecided_polynomials() {
    check(&[
        (&[r"f,g∈ {vec_F}_3 @gauss(X)"], r"D(fg)=D(f)g+fD(g)", false, True),
        (&[r"f,g∈ {vec_F}_3 @gauss(X)"], r"(fg)'=f'g'", false, False),
        (&[r"f∈ {vec_F}_3 @gauss(X)"], r"(f^(3))'=0", false, True),
        (&[r"f∈ {vec_F}_5 @gauss(X)"], r"(f^(3))'=0", false, False),
        (&[r"f∈ {vec_F}_5 @gauss(X)"], r"(f^(3))'=3f^(2)f'", false, True),
        (&[r"f∈ {vec_F}_3 @gauss(X)"], r"f'''=0", false, True),
        (&[r"f∈ {vec_F}_3 @gauss(X)"], r"f''=0", false, False),
        (&[r"u,v∈ {vec_F}_2 @gauss(s)"], r"(u+v)^(2)=u^(2)+v^(2)", false, True),
        (&[r"u,v∈ {vec_F}_2 @gauss(s)"], r"(u+v)^(2)=u^(2)", false, False),
        (&[r"f∈ {vec_F}_3 @gauss(X)"], r"D_(X)f=f'", false, True),
    ]);
}

/// 決めていない $f$ の $f(u)$ を、積 $f\cdot u$ と読まない
#[test]
fn undefined_functions_are_not_letters() {
    check(&[
        (&[], r"@mlimon((u,v),(1,1);u≠v) ((f(u)-f(v))/(u-v))=1", false, Unread),
    ]);
}

/// ほかの体・$\mathbb Z/6\mathbb Z$・$\mathbb Q$・体に付けた名前・スライダーの $p$
#[test]
fn other_rings() {
    check(&[
        (&[r"h∈ {vec_F}_2 @gauss(t)", r"h(t)=t^(4)+t^(2)+1"], r"h'(t)=0", false, True),
        (&[r"h∈ {vec_F}_2 @gauss(t)", r"h(t)=t^(4)+t^(2)+1"], r"h(t)=1", false, False),
        (&[r"K= {vec_F}_5", r"f∈K[X]", r"f(X)=X^(5)-X"], r"f'(X)=4", false, True),
        (&[r"K= {vec_F}_5", r"f∈K[X]", r"f(X)=X^(5)-X"], r"f'(X)=0", false, False),
        (&[r"p=3", r"f∈ {vec_F}_(p) @gauss(X)", r"f(X)=X^(p)+2X"], r"(f^(p))'=0", false, True),
        (&[r"p=3", r"f∈ {vec_F}_(p) @gauss(X)", r"f(X)=X^(p)+2X"], r"f'(X)=2", false, True),
        (&[r"p=5", r"f∈ {vec_F}_(p) @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)=2", false, False),
        (&[r"f∈(ℤ/6ℤ) @gauss(X)", r"f(X)=X^(6)+3X^(2)"], r"f'=0", false, True),
        (&[r"f∈(ℤ/6ℤ) @gauss(X)", r"f(X)=X^(6)+X^(2)"], r"f'=0", false, False),
        (&[r"f∈ℚ @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)=3X^(2)+2", false, True),
        (&[r"f∈ℚ @gauss(X)", r"f(X)=X^(3)+2X"], r"f'(X)=2", false, False),
        (&[r"f∈ {vec_F}_7 @gauss(x)", r"f(x)=x^(7)-x"], r"@diff(x) f(x)=-1", false, True),
        (&[r"f∈ {vec_F}_7 @gauss(x)", r"f(x)=x^(7)-x"], r"@diff(x) f(x)=1", false, False),
        (&[r"f∈ {vec_F}_7 @gauss(x)", r"f(x)=x^(7)-x"], r"@at(@diff(x) f(x),x,3)", false, Says("値 6")),
        (&[r"f∈ {vec_F}_3 @gauss(X)", r"f(x)=x^(3)+2x"], r"f'(x)=2", false, True),
        (&[r"f∈ℝ @gauss(x)", r"f(x)=x^(3)"], r"f'(2)", false, Latex(r"12")),
    ]);
}

/// $y=t^3-t$ の $\dot y=3t^2-1$・$\ddot y=6t$ を、いろいろな字で（前は 0・誤り）
#[test]
fn same_derivative_other_marks() {
    check(&[
        (&[r"y(t)=t^(3)-t"], r"y'", false, Latex(r"3t^{2}-1")),
        (&[r"y(t)=t^(3)-t"], r"@diff(t) y", false, Latex(r"3t^{2}-1")),
        (&[r"y(t)=t^(3)-t"], r"D_(t)y", false, Latex(r"3t^{2}-1")),
        (&[r"y(t)=t^(3)-t"], r"y_(t)", false, Latex(r"3t^{2}-1")),
        (&[r"y(t)=t^(3)-t"], r"y''", false, Latex(r"6t")),
        (&[r"y(t)=t^(3)-t"], r"@diff(t,2) y", false, Latex(r"6t")),
        (&[r"y(t)=t^(3)-t"], r"D_(t)^(2)y", false, Latex(r"6t")),
        (&[r"y(t)=t^(3)-t"], r"y_(tt)", false, Latex(r"6t")),
        (&[r"y(t)=t^(3)-t"], r"@diff(tt) y", false, Latex(r"6t")),
        (&[r"y(t)=t^(3)-t"], r"y'(2)", false, Latex(r"11")),
        (&[r"y(t)=t^(3)-t"], r"y_(t)(2)", false, Latex(r"11")),
        (&[r"y(t)=t^(3)-t"], r"D_(t)y(2)", false, Latex(r"11")),
        (&[r"y(t)=t^(3)-t"], r"@at(@diff(t) y,t,2)", false, Latex(r"11")),
        (&[r"y(t)=t^(3)-t"], r"@at(y',t,2)", false, Latex(r"11")),
        (&[r"y(t)=t^(3)-t"], r"y'=3t^(2)-1", false, True),
        (&[r"y(t)=t^(3)-t"], r"@diff(t) y=3t^(2)-1", false, True),
        (&[r"y(t)=t^(3)-t"], r"D_(t)y=3t^(2)-1", false, True),
        (&[r"y(t)=t^(3)-t"], r"y_(t)=3t^(2)-1", false, True),
        (&[r"y(t)=t^(3)-t"], r"y'=3t^(2)+1", false, False),
        (&[r"y(t)=t^(3)-t"], r"@diff(t) y=3t^(2)+1", false, False),
        (&[r"y(t)=t^(3)-t"], r"D_(t)y=3t^(2)+1", false, False),
        (&[r"y(t)=t^(3)-t"], r"y_(t)=3t^(2)+1", false, False),
        (&[r"y(t)=t^(3)-t"], r"y'= @diff(t) y", false, True),
        (&[r"y(t)=t^(3)-t"], r"D_(t)y=y_(t)", false, True),
        (&[r"y(t)=t^(3)-t"], r"y''= @diff(t) y", false, False),
        (&[r"y(t)=t^(3)-t"], r"y'+y=t^(3)+3t^(2)-t-1", false, True),
        (&[r"y(t)=t^(3)-t"], r"y'+y=t^(3)", false, False),
    ]);
}

/// 名前・引数の文字を替える。2 字の名前は $\frac{\partial\ell}{\partial m}$ の形で届く
#[test]
fn marks_with_other_names() {
    check(&[
        (&[r"q(s)=s^(2)"], r"q'", false, Latex(r"2s")),
        (&[r"q(s)=s^(2)"], r"q_(s)", false, Latex(r"2s")),
        (&[r"q(s)=s^(2)"], r"@diff(s) q", false, Latex(r"2s")),
        (&[r"q(s)=s^(2)"], r"D_(s)q", false, Latex(r"2s")),
        (&[r"q(s)=s^(2)"], r"q'=2s", false, True),
        (&[r"q(s)=s^(2)"], r"q'=s", false, False),
        (&[r"f(x)=x^(3)"], r"f'", false, Latex(r"3x^{2}")),
        (&[r"f(x)=x^(3)"], r"D_(x)f", false, Latex(r"3x^{2}")),
        (&[r"f(x)=x^(3)"], r"f_(x)(2)", false, Latex(r"12")),
        (&[r"y(x)=x^(2)"], r"y'", false, Latex(r"2x")),
        (&[r"y=x^(2)"], r"y_(x)", false, Latex(r"2x")),
        (&[r"{ell} (m)= ln (m^(3)e^(-m))"], r"((∂ {ell})/(∂m))=((3)/(m))-1", false, True),
        (&[r"{ell} (m)= ln (m^(3)e^(-m))"], r"((∂ {ell})/(∂m))=((3)/(m))+1", false, False),
        (&[r"{ell} (m)= ln (m^(3)e^(-m))"], r"((d {ell})/(dm))", false, Latex(r"\frac{3}{m}-1")),
        (&[r"p(k,m)=((m^(k)e^(-m))/(k!))"], r"@diff(m) ln p(3,m)", false, Latex(r"\frac{3}{m}-1")),
        (&[r"theta(t)=t^(2)"], r"((d theta )/(dt))=2t", false, True),
        (&[r"theta(t)=t^(2)"], r"((d theta )/(dt))=t", false, False),
        (&[r"r(t)=( cos t, sin t)"], r"r''=-r", false, True),
        (&[r"r(t)=( cos t, sin t)"], r"r'=r", false, False),
        (&[r"f(x)=x^(3)", r"g(x)=f'"], r"g(2)", false, Latex(r"12")),
        (&[r"u(x,t)=x^(2)t"], r"D_(t)u", false, Latex(r"x^{2}")),
        (&[r"u(x,t)=x^(2)t"], r"u_(t)", false, Latex(r"x^{2}")),
    ]);
}

/// 微分方程式・距離微分・全微分の読みは変えない
#[test]
fn equations_stay_equations() {
    check(&[
        (&[r"y(t)=e^(-2t)"], r"y'=-2y", false, Says("常微分方程式")),
        (&[r"y(x)=x^(2)"], r"y'=2x", false, Says("常微分方程式")),
        (&[r"{gamma} (t)=( cos t, sin t)"], r"abs( {gamma}')(t)=1", false, True),
        (&[r"{gamma} (t)=( cos t, sin t)"], r"abs( {gamma}')(t)=2", false, False),
    ]);
}

/// $\frac{f(u)-f(v)}{u-v}$ の $(u,v)\to(a,a)$ は、近くの導関数の極限
#[test]
fn two_moving_points() {
    check(&[
        (&[r"f(x)=x^(3)"], r"@mlimon((u,v),(a,a);u≠v) ((f(u)-f(v))/(u-v))", false, Latex(r"3a^{2}")),
        (&[r"f(x)=x^(3)"], r"@mlimon((u,v),(a,a);u≠v) ((f(u)-f(v))/(u-v))=3a^(2)", false, True),
        (&[r"f(x)=x^(3)"], r"@mlimon((u,v),(a,a);u≠v) ((f(u)-f(v))/(u-v))=2a^(2)", false, False),
        (&[r"f(x)=x^(3)"], r"@mlimon((u,v),(a,a);u≠v) ((f(u)-f(v))/(u-v))=f'(a)", false, True),
        (&[r"f(x)=x^(3)", r"a=2"], r"@mlimon((u,v),(a,a);u≠v) ((f(u)-f(v))/(u-v))", false, Latex(r"12")),
        (&[r"f(x)=x^(3)"], r"@mlimon((u,v),(2,2);u≠v) ((f(u)-f(v))/(u-v))", false, Latex(r"12")),
        (&[r"f(x)=x^(3)"], r"@mlimon((u,v),(2,2);u≠v) ((f(u)-f(v))/(u-v))=12", false, True),
        (&[r"f(x)=x^(3)"], r"@mlimon((u,v),(2,2);u≠v) ((f(u)-f(v))/(u-v))=6", false, False),
        (&[], r"@mlimon((u,v),(a,a);u≠v) ((sin u- sin v)/(u-v))", false, Latex(r"\cos a")),
        (&[], r"@mlimon((u,v),(a,a);u≠v) ((((1)/(u))-((1)/(v)))/(u-v))", false, Latex(r"-\frac{1}{a^{2}}")),
        (&[], r"@mlimon((p,q),(1,1);p≠q) ((sqrt(p)- sqrt(q))/(p-q))", false, Latex(r"\frac{1}{2}")),
        (&[], r"@mlimon((u,v),(a,a);u≠v) ((sin u- sin v-(u-v) cos v)/((u-v)^(2)))", false, Latex(r"-\frac{\sin a}{2}")),
        (&[], r"@mlimon((u,v),(1,1);u≠v) ((u^(3)-v^(3))/(2v-2u))", false, Latex(r"-\frac{3}{2}")),
        (&[r"f(x)= @cases(x^(2) sin ((1)/(x)), x≠0; 0, x=0)"], r"f'(0)", false, Latex(r"0")),
        (&[r"f(x)= @cases(x^(2) sin ((1)/(x)), x≠0; 0, x=0)"], r"@mlimon((u,v),(0,0);u≠v) ((f(u)-f(v))/(u-v))", false, Nothing),
        (&[r"f(x)= @cases(x^(2) sin ((1)/(x)), x≠0; 0, x=0)"], r"@mlimon((u,v),(0,0);u≠v) ((f(u)-f(v))/(u-v))=0", false, False),
        (&[r"f(x)= @cases(x^(2), x>=0; -x^(2), x<0)"], r"@mlimon((u,v),(0,0);u≠v) ((f(u)-f(v))/(u-v))=0", false, True),
        (&[r"f(x)= @cases(x^(2), x>=0; -x^(2), x<0)"], r"@mlimon((u,v),(0,0);u≠v) ((f(u)-f(v))/(u-v))=1", false, False),
        (&[r"f(x)= abs(x)"], r"@mlimon((u,v),(0,0);u≠v) ((f(u)-f(v))/(u-v))", false, Nothing),
        (&[r"f(x)=x abs(x)"], r"@mlimon((u,v),(0,0);u≠v) ((f(u)-f(v))/(u-v))=0", false, True),
        (&[r"f(x)= @cases(x+1, x>=0; x, x<0)"], r"@mlimon((u,v),(0,0);u≠v) ((f(u)-f(v))/(u-v))=1", false, NotTrue),
    ]);
}

/// 2 重の差分は $f''$、対称な差の商は $f'$。$|x|$ の 0 では対称な方だけ 0
#[test]
fn second_and_symmetric_differences() {
    check(&[
        (&[r"f(x)=x^(3)"], r"@lim(h,0) ((f(x+h)-2f(x)+f(x-h))/(h^(2)))", false, Latex(r"6x")),
        (&[r"f(x)= sin x"], r"@lim(h,0) ((f(x+h)-f(x-h))/(2h))", false, Latex(r"\cos x")),
        (&[r"f(x)=x^(3)"], r"@lim(h,0) ((f(x+h)-2f(x)+f(x-h))/(h^(2)))=f''(x)", false, True),
        (&[r"f(x)=e^(2x)"], r"@lim(h,0) ((f(a+h)-2f(a)+f(a-h))/(h^(2)))=4e^(2a)", false, True),
        (&[r"f(x)=e^(2x)"], r"@lim(h,0) ((f(a+h)-2f(a)+f(a-h))/(h^(2)))=2e^(2a)", false, False),
        (&[r"f(x)= abs(x)"], r"@lim(h,0) ((f(h)-f(-h))/(2h))=0", false, True),
        (&[r"f(x)= abs(x)"], r"@lim(h,0) ((f(h)-f(-h))/(2h))=1", false, False),
        (&[r"f(x)= abs(x)"], r"@lim(h,0) ((f(0+h)-2f(0)+f(0-h))/(h^(2)))", false, Latex("+∞")),
        (&[r"f(x)= abs(x)"], r"f'(0)", false, Nothing),
    ]);
}

/// 場合分けの条件は、括弧の無い書き方でも同じ答え（前は $x=0$ と書くと、近くの枝の値 0.999…）
#[test]
fn conditions_without_brackets() {
    check(&[
        (&[r"f(x)= @cases(x^(3) sin ((1)/(x)), x≠0; 0, x=0)"], r"f'(0)", false, Latex(r"0")),
        (&[r"f(x)= @cases(x sin ((1)/(x)), x≠0; 0, x=0)"], r"f'(0)", false, Nothing),
        (&[r"f(x)= @cases(x^(2), x<1; 2x-1, x>=1)"], r"f'(1)=2", false, True),
        (&[r"f(x)= @cases(x^(2), 0<=x<1; 2x-1, x>=1)"], r"f'(1)=1", false, False),
        (&[r"f(x)= @cases(x, x<1; 2-x, x>=1)"], r"f'(1)", false, Nothing),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x,y)≠(0,0); 0, (x,y)=(0,0))"], r"f_(xy)(0,0)", false, Latex(r"-1")),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,3)", false, Latex(r"-3")),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@diff(1) @diff(2) f(0,0)", false, Latex(r"1")),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@diff(2) @diff(1) f(0,0)", false, Latex(r"-1")),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@diff(1) @diff(2) f(0,0)= @diff(2) @diff(1) f(0,0)", false, False),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((2,1)) f,x,0,y,0)", false, Latex(r"4")),
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"@diff(4) F(1,2,3,4)", false, Latex(r"24")),
    ]);
}

/// 微分する文字は整数の番号でない: $\frac d{dk}\sin\pi k=\pi(-1)^k$ は、整数の $k$ でだけ合う
#[test]
fn differentiated_letters_are_real() {
    check(&[
        (&[], r"@diff(n) n^(2)=2n", false, True),
        (&[], r"@diff(n) n^(2)=n", false, False),
        (&[], r"@diff(a) sin (ab)=b cos (ab)", false, True),
        (&[], r"@diff(a) sin (ab)=a cos (ab)", false, False),
        (&[], r"@diff(a) sin (ab)", false, Latex(r"b\cos\left(ab\right)")),
        (&[], r"@diff(k) sin ( pi k)= pi cos ( pi k)", false, True),
    ]);
}

#[test]
fn integers_only_is_not_an_identity() {
    let got = ask(&[], "@diff(k) sin ( pi k)= pi (-1)^(k)", false);
    assert_ne!(got.verdict(), Some(true), "{got:?}");
}

/// 導関数が 0 でも、定数とは言わない
#[test]
fn zero_derivative_is_not_constant() {
    let defs = "f∈ {vec_F}_3 @gauss(X)\nf(X)=X^(3)";
    let mut own = ["f'(X)".to_string()];
    let _g = graph_core::generic::install(defs, &mut own, &Params::new()).unwrap();
    let look = graph_core::views::look(&own[0], &Params::new(), &Space::standard(), VIEW, true, "").unwrap();
    let Plot::Scene(s) = &look.plot else { panic!("{}", look.kind) };
    assert!(look.kind.starts_with("値 0"), "{}", look.kind);
    assert!(s.notes.iter().any(|n| n.contains("f が定数とは限りません")), "{:?}", s.notes);
}
