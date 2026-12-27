//! いろいろな「微分」の点検 dk1 の回帰テスト（記録は docs/record-derivatives-dk1.md。題材の番号は同じ）。
//!
//! 1 行 = (上に置いた行, 見る行, 新しい行の印 `line`, 正しい答え)。文は画面の `rowText`（latexToText・latexToSetText）の出力のまま。答えは手計算。
//! - `…_right`: 今、正しく答える行
//! - `…_wrong_番号`: 間違った値・真偽を出す行（番号は記録の原因の番号）。`…_unread`: 読めない・断る行。どちらも `#[ignore]`。直ったら外す
//! - `da1_…`: 記録に無い例（片側・偏・全・方向の、ほかの書き方と定義の文）
//! - 画面の変換（latex.ts）が断る行は、ここには文が無いので入っていない（記録だけ）

use graph_core::equation::{compile_with, eval_constant_with, Plot, Space};
use graph_core::eval::Params;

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
    let defs = defs.join("\n");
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
        }
    }

    fn says_nothing(&self) -> bool {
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

// ---------------------------------------------------------------- A1 片側微分

// A1-1 |x| の 0
#[test]
fn a1_1_right() {
    check(&[
        (&[r"f(x)= abs(x)"], r"f_(+)'(0)", false, Latex(r"1")),
        (&[r"f(x)= abs(x)"], r"f_(-)'(0)", false, Latex(r"-1")),
        (&[r"f(x)= abs(x)"], r"D_(+)f(0)", false, Latex(r"1")),
        (&[r"f(x)= abs(x)"], r"D_(-)f(0)", false, Latex(r"-1")),
        (&[r"f(x)= abs(x)"], r"f'(0)", false, Nothing),
        (&[r"f(x)= abs(x)"], r"@at(@diff(x) abs(x),x,0)", false, Nothing),
        (&[r"f(x)= abs(x)"], r"@lim(h,0,1) ((f(0+h)-f(0))/(h))", false, Latex(r"1")),
        (&[r"f(x)= abs(x)"], r"@lim(h,0,-1) ((f(0+h)-f(0))/(h))", false, Latex(r"-1")),
        (&[r"f(x)= abs(x)"], r"@lim(h,0,1) ((f(h)-f(0))/(h))", false, Latex(r"1")),
        (&[r"f(x)= abs(x)"], r"@lim(h,0,-1) ((f(h)-f(0))/(h))", false, Latex(r"-1")),
        (&[r"f(x)= abs(x)"], r"@lim(x,0,-1) ((f(x)-f(0))/(x-0))", false, Latex(r"-1")),
        (&[r"f(x)= abs(x)"], r"@lim(h,0) ((f(0+h)-f(0))/(h))", false, Nothing),
        (&[r"f(x)= abs(x)"], r"f_(+)'(0)= @lim(h,0,1) ((f(0+h)-f(0))/(h))", false, True),
        (&[r"f(x)= abs(x)"], r"f_(-)'(0)= @lim(h,0,1) ((f(0+h)-f(0))/(h))", false, False),
        (&[r"f(x)= abs(x)"], r"f_(+)'(0)=f_(-)'(0)", false, False),
        (&[r"f(x)= abs(x)"], r"f_(+)'(0)≠f_(-)'(0)", false, True),
        (&[r"f(x)= abs(x)"], r"f_(-)'(0)=-1", false, True),
        (&[r"f(x)= abs(x)"], r"f_(-)'(0)=1", false, False),
        (&[r"f(x)= abs(x)"], r"f'(0)=0", false, Nothing),
        (&[r"f(x)= abs(x)"], r"f'(0)=1", false, Nothing),
        (&[r"f(x)= abs(x)"], r"@lim(h,0) ((f(0+h)-f(0))/(h))=1", false, False),
    ]);
}

#[test]
fn a1_1_unread() {
    check(&[
        (&[r"f(x)= abs(x)"], r"@at(((d^(+)f)/(dx)),x,0)", false, Number(1.0)),
        (&[r"f(x)= abs(x)"], r"∂^(+)f(0)", false, Number(1.0)),
        (&[r"f(x)= abs(x)"], r"f'(0^(+))", false, Number(1.0)),
        (&[r"f(x)= abs(x)"], r"((d^(+))/(dx))f(0)", false, Number(1.0)),
        (&[r"f(x)= abs(x)"], r"(@diff(x) f)_(+)(0)", false, Number(1.0)),
    ]);
}

// A1-2 自分で決めた片側の微分の演算
#[test]
fn a1_2_right() {
    check(&[
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"f_(+)'(2)", false, Latex(r"1")),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"f_(-)'(-3)", false, Latex(r"-1")),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"R(f)(0)", false, Latex(r"1")),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"L(f)(0)", false, Latex(r"-1")),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"R(f)(2)", false, Latex(r"1")),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"L(f)(-3)", false, Latex(r"-1")),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"R(f)(0)=f_(+)'(0)", false, True),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"L(f)(0)=f_(+)'(0)", false, False),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"R(f)(0)-L(f)(0)=2", false, True),
        (&[r"R(g)(a)= @lim(h,0,1) ((g(a+h)-g(a))/(h))", r"L(g)(a)= @lim(h,0,-1) ((g(a+h)-g(a))/(h))", r"f(x)= abs(x)"], r"R(f)(0)=L(f)(0)", false, False),
    ]);
}

// A1-3 |t²−4| の 2
#[test]
fn a1_3_right() {
    check(&[
        (&[r"g(t)= abs(t^(2)-4)"], r"g_(+)'(2)", false, Latex(r"4")),
        (&[r"g(t)= abs(t^(2)-4)"], r"g_(-)'(2)", false, Latex(r"-4")),
        (&[r"g(t)= abs(t^(2)-4)"], r"g'(2)", false, Nothing),
        (&[r"g(t)= abs(t^(2)-4)"], r"g'(3)", false, Latex(r"6")),
        (&[r"g(t)= abs(t^(2)-4)"], r"@lim(h,0,1) ((g(2+h)-g(2))/(h))", false, Latex(r"4")),
        (&[r"g(t)= abs(t^(2)-4)"], r"@lim(h,0,-1) ((g(2+h)-g(2))/(h))", false, Latex(r"-4")),
        (&[r"g(t)= abs(t^(2)-4)"], r"@lim(t,2,1) ((g(t)-g(2))/(t-2))", false, Latex(r"4")),
        (&[r"g(t)= abs(t^(2)-4)"], r"@lim(t,2,-1) ((g(t)-g(2))/(t-2))", false, Latex(r"-4")),
        (&[r"g(t)= abs(t^(2)-4)"], r"g_(+)'(2)=-g_(-)'(2)", false, True),
        (&[r"g(t)= abs(t^(2)-4)"], r"g_(+)'(2)=g_(-)'(2)", false, False),
        (&[r"g(t)= abs(t^(2)-4)"], r"g_(+)'(2)= @lim(h,0,1) ((g(2+h)-g(2))/(h))", false, True),
        (&[r"g(t)= abs(t^(2)-4)"], r"g_(+)'(2)= @lim(h,0,-1) ((g(2+h)-g(2))/(h))", false, False),
    ]);
}

// A1-4 場合分け（左右の式が違い、微分は合う）
#[test]
fn a1_4_right() {
    check(&[
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f_(+)'(0)", false, Latex(r"1")),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f_(-)'(0)", false, Latex(r"1")),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f'(0)", false, Number(1.0)),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f''(0)", false, Nothing),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))", r"g(x)=f'(x)"], r"g_(+)'(0)", false, Number(2.0)),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"@lim(h,0,1) ((f(0+h)-f(0))/(h))", false, Latex(r"1")),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"@lim(h,0,-1) ((f(0+h)-f(0))/(h))", false, Latex(r"1")),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"@lim(h,0) ((f(0+h)-f(0))/(h))", false, Latex(r"1")),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"@lim(h,0,1) ((f'(h)-f'(0))/(h))", false, Latex(r"2")),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"@lim(h,0,-1) ((f'(h)-f'(0))/(h))", false, Latex(r"0")),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f_(+)'(0)=f_(-)'(0)", false, True),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f'(0)=0", false, False),
    ]);
}

#[test]
fn a1_4_unread() {
    check(&[
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f_(+)''(0)", false, Number(2.0)),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f_(-)''(0)", false, Number(0.0)),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"D_(+)f'(0)", false, Number(2.0)),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"D_(+)^(2)f(0)", false, Number(2.0)),
        (&[r"f(x)= @cases(sin x, (x<0); x^(2)+x, (x>=0))"], r"f_(+)''(0)=f_(-)''(0)", false, NotTrue),
    ]);
}

// A1-5 e^{|x|} の 0
#[test]
fn a1_5_right() {
    check(&[
        (&[r"u(x)=e^(abs(x))"], r"u_(+)'(0)", false, Latex(r"1")),
        (&[r"u(x)=e^(abs(x))"], r"u_(-)'(0)", false, Latex(r"-1")),
        (&[r"u(x)=e^(abs(x))"], r"u'(0)", false, Nothing),
        (&[r"u(x)=e^(abs(x))"], r"@lim(h,0,1) ((u(0+h)-u(0))/(h))", false, Latex(r"1")),
        (&[r"u(x)=e^(abs(x))"], r"@lim(h,0,-1) ((u(0+h)-u(0))/(h))", false, Latex(r"-1")),
        (&[r"u(x)=e^(abs(x))"], r"u_(+)'(0)+u_(-)'(0)=0", false, True),
        (&[r"u(x)=e^(abs(x))"], r"u_(+)'(0)=e", false, False),
    ]);
}

// A1-6 床関数の 1（右は 0、左は +∞）
#[test]
fn a1_6_right() {
    check(&[
        (&[r"f(x)= floor(x)"], r"f_(+)'(1)", false, Latex(r"0")),
        (&[r"f(x)= floor(x)"], r"f_(-)'(1)", false, Number(f64::INFINITY)),
        (&[r"f(x)= floor(x)"], r"f'(((3)/(2)))", false, Number(0.0)),
        (&[r"f(x)= floor(x)"], r"@lim(h,0,1) ((f(1+h)-f(1))/(h))", false, Latex(r"0")),
        (&[r"f(x)= floor(x)"], r"@lim(h,0,-1) ((f(1+h)-f(1))/(h))", false, Number(f64::INFINITY)),
        (&[r"f(x)= floor(x)"], r"f_(+)'(1)=0", false, True),
        (&[r"f(x)= floor(x)"], r"f_(-)'(1)=0", false, False),
        (&[r"f(x)= floor(x)"], r"f'(1)=0", false, Nothing),
    ]);
}

// A1-7 √x の 0（右だけ、+∞）
#[test]
fn a1_7_right() {
    check(&[
        (&[r"f(x)= sqrt(x)"], r"f_(+)'(0)", false, Latex(r"+∞")),
        (&[r"f(x)= sqrt(x)"], r"@lim(h,0,1) ((f(0+h)-f(0))/(h))", false, Latex(r"+∞")),
        (&[r"f(x)= sqrt(x)"], r"f_(+)'(0)=∞", false, True),
        (&[r"f(x)= sqrt(x)"], r"f_(+)'(0)=0", false, False),
    ]);
}

// A1-8 x sin(1/x) の 0（振動して無い）
#[test]
fn a1_8_right() {
    check(&[
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"f_(+)'(0)", false, Nothing),
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"f_(-)'(0)", false, Nothing),
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@lim(h,0,1) ((f(0+h)-f(0))/(h))", false, Nothing),
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@limsup(h,0,1) ((f(h)-f(0))/(h))", false, Latex(r"1")),
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@liminf(h,0,1) ((f(h)-f(0))/(h))", false, Latex(r"-1")),
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"f_(+)'(0)=0", false, Nothing),
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@lim(h,0,1) ((f(0+h)-f(0))/(h))=0", false, Nothing),
    ]);
}

#[test]
fn a1_8_wrong_2() {
    check(&[
        (&[r"f(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"f'(0)", false, Nothing),
    ]);
}

// A1-9 x|x|（1 階はある。2 階の片側）
#[test]
fn a1_9_right() {
    check(&[
        (&[r"f(x)=x abs(x)"], r"f'(0)", false, Number(0.0)),
        (&[r"f(x)=x abs(x)"], r"f''(0)", false, Nothing),
        (&[r"f(x)=x abs(x)"], r"@lim(h,0) ((f(0+h)-f(0))/(h))", false, Latex(r"0")),
        (&[r"f(x)=x abs(x)"], r"@lim(h,0,1) ((f'(0+h)-f'(0))/(h))", false, Latex(r"2")),
        (&[r"f(x)=x abs(x)"], r"@lim(h,0,-1) ((f'(0+h)-f'(0))/(h))", false, Latex(r"-2")),
        (&[r"f(x)=x abs(x)"], r"f''(0)=0", false, Nothing),
        (&[r"f(x)=x abs(x)"], r"f''(0)=2", false, Nothing),
        (&[r"f(x)=x abs(x)"], r"f'(x)=2 abs(x)", false, True),
    ]);
}

#[test]
fn a1_9_unread() {
    check(&[
        (&[r"f(x)=x abs(x)"], r"f_(+)''(0)", false, Number(2.0)),
        (&[r"f(x)=x abs(x)"], r"f_(-)''(0)", false, Number(-2.0)),
        (&[r"f(x)=x abs(x)"], r"f_(+)''(0)=2", false, True),
    ]);
}

// A1-10 |sin x| の π
#[test]
fn a1_10_right() {
    check(&[
        (&[r"f(x)= abs( sin x)"], r"f_(+)'( pi )", false, Latex(r"1")),
        (&[r"f(x)= abs( sin x)"], r"f_(-)'( pi )", false, Latex(r"-1")),
        (&[r"f(x)= abs( sin x)"], r"f'(((pi)/(3)))", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x)= abs( sin x)"], r"@lim(h,0,1) ((f( pi +h)-f( pi ))/(h))", false, Latex(r"1")),
        (&[r"f(x)= abs( sin x)"], r"@lim(h,0,-1) ((f( pi +h)-f( pi ))/(h))", false, Latex(r"-1")),
        (&[r"f(x)= abs( sin x)"], r"f_(+)'( pi )=1", false, True),
        (&[r"f(x)= abs( sin x)"], r"f_(+)'( pi )=-1", false, False),
    ]);
}

#[test]
fn a1_10_wrong_3() {
    check(&[
        (&[r"f(x)= abs( sin x)"], r"f'( pi )", false, Nothing),
    ]);
}

// A1-11 max(x, x³) の 1・スライダーの a|x|
#[test]
fn a1_11_right() {
    check(&[
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"f_(+)'(1)", false, Latex(r"3")),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"f_(-)'(1)", false, Latex(r"1")),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"f'(1)", false, Nothing),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"g_(+)'(0)", false, Latex(r"3")),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"g_(-)'(0)", false, Latex(r"-3")),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"@lim(h,0,1) ((f(1+h)-f(1))/(h))", false, Latex(r"3")),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"@lim(h,0,-1) ((f(1+h)-f(1))/(h))", false, Latex(r"1")),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"@lim(h,0,1) ((g(0+h)-g(0))/(h))", false, Latex(r"3")),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"f_(+)'(1)=3f_(-)'(1)", false, True),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"f_(+)'(1)=f_(-)'(1)", false, False),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"g_(+)'(0)=a", false, True),
        (&[r"f(x)= max (x,x^(3))", r"a=3", r"g(x)=a abs(x)"], r"g_(-)'(0)=a", false, False),
    ]);
}

// A1-12 |ln x| の 1・x^{2/3} の 0
#[test]
fn a1_12_right() {
    check(&[
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"f_(+)'(1)", false, Latex(r"1")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"f_(-)'(1)", false, Latex(r"-1")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"g_(+)'(0)", false, Latex(r"+∞")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"g_(-)'(0)", false, Latex(r"-∞")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"g'(0)", false, Nothing),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"@lim(h,0,1) ((f(1+h)-f(1))/(h))", false, Latex(r"1")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"@lim(h,0,-1) ((f(1+h)-f(1))/(h))", false, Latex(r"-1")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"@lim(h,0,1) ((g(0+h)-g(0))/(h))", false, Latex(r"+∞")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"@lim(h,0,-1) ((g(0+h)-g(0))/(h))", false, Latex(r"-∞")),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"f_(+)'(1)=1", false, True),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"f_(-)'(1)=1", false, False),
        (&[r"f(x)= abs( ln x)", r"g(x)= surd(x^(2),3)"], r"f'(1)=1", false, Nothing),
    ]);
}

// A1-13 1 点だけ跳ぶ関数（片側の微分は無限大、極限の微分は 0）
#[test]
fn a1_13_right() {
    check(&[
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"f_(+)'(0)", false, Latex(r"-∞")),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"f_(-)'(0)", false, Latex(r"+∞")),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"f'(0)", false, Nothing),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"f'(0+0)", false, Latex(r"0")),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"@lim(h,0,1) ((f(0+h)-f(0))/(h))", false, Latex(r"-∞")),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"@lim(h,0,-1) ((f(0+h)-f(0))/(h))", false, Latex(r"+∞")),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"@lim(x,0,1) f'(x)", false, Latex(r"0")),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"f'(0)=0", false, Nothing),
        (&[r"f(x)= @cases(1, (x=0); 0, (x≠0))"], r"f_(+)'(0)=0", false, False),
    ]);
}

// ---------------------------------------------------------------- A2 偏微分

// A2-1 x²y の (1,2)
#[test]
fn a2_1_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"@argat(@diff(x)  f,1,2)", false, Latex(r"4")),
        (&[r"f(x,y)=x^(2)y"], r"f_(x)(1,2)", false, Number(4.0)),
        (&[r"f(x,y)=x^(2)y"], r"@diff(x) f(1,2)", false, Latex(r"4")),
        (&[r"f(x,y)=x^(2)y"], r"@at(@pdiff(1) f,x,1,y,2)", false, Number(4.0)),
        (&[r"f(x,y)=x^(2)y"], r"@restrict(@diff(x) f,(1,2))", false, Number(4.0)),
        (&[r"f(x,y)=x^(2)y"], r"@at(@diff(x) f,x,1,y,2)", false, Latex(r"4")),
        (&[r"f(x,y)=x^(2)y"], r"@at(@diff(x) f,(x,y),(1,2))", false, Number(4.0)),
        (&[r"f(x,y)=x^(2)y"], r"@argat(@diff(y)  f,1,2)", false, Latex(r"1")),
        (&[r"f(x,y)=x^(2)y"], r"@at(@pdiff(2) f,x,1,y,2)", false, Number(1.0)),
        (&[r"f(x,y)=x^(2)y"], r"f_(y)(3,2)", false, Number(9.0)),
        (&[r"f(x,y)=x^(2)y"], r"@lim(h,0) ((f(1+h,2)-f(1,2))/(h))", false, Latex(r"4")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(x,1) ((f(x,2)-f(1,2))/(x-1))", false, Latex(r"4")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(k,0) ((f(1,2+k)-f(1,2))/(k))", false, Latex(r"1")),
        (&[r"f(x,y)=x^(2)y"], r"@at(@diff(x) f(x,2),x,1)", false, Latex(r"4")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(h,0) ((f((1,2)+he_1)-f(1,2))/(h))", false, Latex(r"4")),
        (&[r"f(x,y)=x^(2)y"], r"@argat(@diff(x)  f,1,2) = @lim(h,0) ((f(1+h,2)-f(1,2))/(h))", false, True),
        (&[r"f(x,y)=x^(2)y"], r"@argat(@diff(x)  f,1,2) = @lim(h,0) ((f(1,2+h)-f(1,2))/(h))", false, False),
        (&[r"f(x,y)=x^(2)y"], r"f_(x)=2xy", false, True),
        (&[r"f(x,y)=x^(2)y"], r"@diff(x) f = @pdiff(1) f", false, True),
    ]);
}

#[test]
fn a2_1_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"D_(x)f(1,2)", false, Number(4.0)),
        (&[r"f(x,y)=x^(2)y"], r"@falling(@diff(x) f,(1,2))", false, Number(4.0)),
    ]);
}

// A2-2 順序で違う 2 階の偏微分
#[test]
fn a2_2_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(0,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(yx)(0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@argat(@diff(y) @diff(x)  f,0,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@argat(@diff(x) @diff(y)  f,0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@restrict(@diff(x) @diff(y) f,(0,0))", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@diff(y) @diff(x) f(0,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@diff(x) @diff(y) f(0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,3)", false, Number(-3.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(y)(3,0)", false, Number(3.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(1,1)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@diff(y) @diff(x) f,x,0,y,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@diff(y) f_(x)(0,y),y,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(k,0) ((f_(x)(0,k)-f_(x)(0,0))/(k))", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(h,0) ((f_(y)(h,0)-f_(y)(0,0))/(h))", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(h,0) ((f(h,3)-f(0,3))/(h))", false, Number(-3.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(k,0) ((1)/(k))( @lim(h,0) ((f(h,k)-f(0,k))/(h))- @lim(h,0) ((f(h,0)-f(0,0))/(h)))", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(h,0) @lim(k,0) ((f(h,k)-f(h,0)-f(0,k)+f(0,0))/(hk))", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(k,0) @lim(h,0) ((f(h,k)-f(h,0)-f(0,k)+f(0,0))/(hk))", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(0,0)=f_(yx)(0,0)", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(0,0)≠f_(yx)(0,0)", false, True),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(0,0)=-1", false, True),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(0,0)=1", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(1,2)=f_(yx)(1,2)", false, True),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)=f_(yx)", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@forall(x) @forall(y) f_(xy)(x,y)=f_(yx)(x,y)", false, NotTrue),
    ]);
}

// A2-3 固定する文字で値が変わる x²+y²（u=x+y）
#[test]
fn a2_3_right() {
    check(&[
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@at(@diff(x) f(x,s-x),x,1,s,3)", false, Latex(r"-2")),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@lim(h,0) ((f(1+h,3-(1+h))-f(1,2))/(h))", false, Latex(r"-2")),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y", r"g(x,s)=f(x,s-x)"], r"g_(x)(1,3)", false, Number(-2.0)),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y", r"g(x,s)=f(x,s-x)"], r"@lim(h,0) ((g(1+h,3)-g(1,3))/(h))", false, Latex(r"-2")),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y", r"g(x,s)=f(x,s-x)"], r"@at(@pdiff(1) g,x,1,y,3)", false, Number(-2.0)),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"f_(x)(1,2)-f_(y)(1,2)((u_(x)(1,2))/(u_(y)(1,2)))", false, Number(-2.0)),
    ]);
}

#[test]
fn a2_3_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@falling(@diff(x) f,y) (1,2)", false, Number(2.0)),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@falling(@diff(x) f,u) (1,2)", false, Number(-2.0)),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@falling(@diff(x) f,u)", false, Same(r"@falling(@diff(x) f,u) =2x-2y")),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@restrict(@diff(x) f,u)", false, Same(r"@restrict(@diff(x) f,u) =2x-2y")),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@falling(@diff(x) f(x,s-x),s)", false, Same(r"@falling(@diff(x) f(x,s-x),s) =4x-2s")),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y", r"g(x,s)=f(x,s-x)"], r"@falling(@diff(x) g,s) (1,3)", false, Number(-2.0)),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@falling(@diff(x) f,u) =2x-2y", false, True),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@falling(@diff(x) f,u) =2x", false, NotTrue),
        (&[r"f(x,y)=x^(2)+y^(2)", r"u(x,y)=x+y"], r"@falling(@diff(x) f,u) = @falling(@diff(x) f,y)", false, NotTrue),
    ]);
}

// A2-4 極座標: (∂x/∂r)_θ と (∂r/∂x)_y
#[test]
fn a2_4_right() {
    check(&[
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@at(@diff(x) rho(x,y),x,3,y,4)", false, Latex(r"\frac{3}{5}")),
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@lim(h,0) ((X(2+h,((pi)/(3)))-X(2,((pi)/(3))))/(h))", true, Latex(r"\frac{1}{2}")),
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@lim(h,0) ((rho (3+h,4)- rho (3,4))/(h))", false, Latex(r"\frac{3}{5}")),
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@diff(r) X = cos theta", false, True),
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@diff(r) X =((1)/(cos theta))", false, False),
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@at(@diff(x) rho(x,y),x,3,y,4) =((5)/(3))", false, False),
    ]);
}

#[test]
fn a2_4_unread() {
    check(&[
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@falling(@diff(r) X,theta)", false, Same(r"@falling(@diff(r) X,theta) = cos theta")),
        (&[r"X(r, theta )=r cos theta", r"rho (x,y)= sqrt(x^(2)+y^(2))"], r"@falling(@diff(x) rho,y) (3,4)", false, Number(0.6)),
    ]);
}

// A2-5 気体の式 PV=T の 3 つの偏微分の積は −1
#[test]
fn a2_5_right() {
    check(&[
        (&[r"P(V,T)=((T)/(V))", r"W(T,P)=((T)/(P))", r"S(P,V)=PV"], r"@at(@pdiff(1) P,x,2,y,6)", false, Number(-1.5)),
        (&[r"P(V,T)=((T)/(V))", r"W(T,P)=((T)/(P))", r"S(P,V)=PV"], r"@at(@pdiff(1) P,x,2,y,6) * @at(@pdiff(1) W,x,6,y,3) * @at(@pdiff(1) S,x,3,y,2)", false, Number(-1.0)),
        (&[r"P(V,T)=((T)/(V))", r"W(T,P)=((T)/(P))", r"S(P,V)=PV"], r"@lim(h,0) ((P(2+h,6)-P(2,6))/(h))", true, Latex(r"-\frac{3}{2}")),
        (&[r"P(V,T)=((T)/(V))", r"W(T,P)=((T)/(P))", r"S(P,V)=PV"], r"@lim(h,0) ((P(2+h,6)-P(2,6))/(h))* @lim(h,0) ((W(6+h,3)-W(6,3))/(h))* @lim(h,0) ((S(3+h,2)-S(3,2))/(h))", true, Latex(r"-1")),
        (&[r"P(V,T)=((T)/(V))", r"W(T,P)=((T)/(P))", r"S(P,V)=PV"], r"@at(@pdiff(1) P,x,2,y,6) * @at(@pdiff(1) W,x,6,y,3) * @at(@pdiff(1) S,x,3,y,2) =-1", false, True),
        (&[r"P(V,T)=((T)/(V))", r"W(T,P)=((T)/(P))", r"S(P,V)=PV"], r"@at(@pdiff(1) P,x,2,y,6) * @at(@pdiff(1) W,x,6,y,3) * @at(@pdiff(1) S,x,3,y,2) =1", false, False),
    ]);
}

#[test]
fn a2_5_unread() {
    check(&[
        (&[r"P(V,T)=((T)/(V))", r"W(T,P)=((T)/(P))", r"S(P,V)=PV"], r"@falling(@diff(V) P,T)", false, Same(r"@falling(@diff(V) P,T) =-((T)/(V^(2)))")),
    ]);
}

// A2-6 3 変数 x e^{yz} の (1,0,2)
#[test]
fn a2_6_right() {
    check(&[
        (&[r"f(x,y,z)=xe^(yz)"], r"f_(y)(1,0,2)", false, Number(2.0)),
        (&[r"f(x,y,z)=xe^(yz)"], r"@argat(@diff(y)  f,1,0,2)", false, Latex(r"2")),
        (&[r"f(x,y,z)=xe^(yz)"], r"f_(xyz)(1,0,2)", false, Number(1.0)),
        (&[r"f(x,y,z)=xe^(yz)"], r"@argat(@diff(z) @diff(y) @diff(x)  f,1,0,2)", false, Latex(r"1")),
        (&[r"f(x,y,z)=xe^(yz)"], r"@at(@pdiff(2) f,x,1,y,0,z,2)", false, Number(2.0)),
        (&[r"f(x,y,z)=xe^(yz)"], r"@lim(h,0) ((f(1,h,2)-f(1,0,2))/(h))", false, Latex(r"2")),
        (&[r"f(x,y,z)=xe^(yz)"], r"@at(@diff(t) f(1,t,2),t,0)", false, Latex(r"2")),
        (&[r"f(x,y,z)=xe^(yz)"], r"f_(y)=xze^(yz)", false, True),
        (&[r"f(x,y,z)=xe^(yz)"], r"f_(xyz)=(1+yz)e^(yz)", false, True),
        (&[r"f(x,y,z)=xe^(yz)"], r"f_(xyz)=yze^(yz)", false, False),
    ]);
}

// A2-7 文字の名前 g(s,t)=s³ sin t
#[test]
fn a2_7_right() {
    check(&[
        (&[r"g(s,t)=s^(3) sin t"], r"g_(s)(2,((pi)/(2)))", false, Number(12.0)),
        (&[r"g(s,t)=s^(3) sin t"], r"@at(@pdiff(1) g,x,2,y,((pi)/(2)))", false, Number(12.0)),
        (&[r"g(s,t)=s^(3) sin t"], r"@diff(s) g(2,((pi)/(2)))", false, Latex(r"12")),
        (&[r"g(s,t)=s^(3) sin t"], r"g_(t)(2,0)", false, Number(8.0)),
        (&[r"g(s,t)=s^(3) sin t"], r"@at(@diff(s) g,s,2,t,((pi)/(2)))", false, Latex(r"12")),
        (&[r"g(s,t)=s^(3) sin t"], r"@at(@diff(s) g(s,t),s,2,t,((pi)/(2)))", false, Latex(r"12")),
        (&[r"g(s,t)=s^(3) sin t"], r"@lim(h,0) ((g(2+h,((pi)/(2)))-g(2,((pi)/(2))))/(h))", false, Latex(r"12")),
        (&[r"g(s,t)=s^(3) sin t"], r"@lim(h,0) ((g(2,h)-g(2,0))/(h))", false, Latex(r"8")),
        (&[r"g(s,t)=s^(3) sin t"], r"@diff(s) g =3s^(2) sin t", false, True),
        (&[r"g(s,t)=s^(3) sin t"], r"@diff(s) g =s^(3) cos t", false, False),
        (&[r"g(s,t)=s^(3) sin t"], r"g_(t)(2,0)=8", false, True),
        (&[r"g(s,t)=s^(3) sin t"], r"g_(t)(2,0)=0", false, False),
    ]);
}

#[test]
fn a2_7_unread() {
    check(&[
        (&[r"g(s,t)=s^(3) sin t"], r"g_(st)(2,0)", false, Number(12.0)),
        (&[r"g(s,t)=s^(3) sin t"], r"@diff(s) g(s,t)", false, Same(r"@diff(s) g(s,t) =3s^(2) sin t")),
    ]);
}

// A2-8 引数の順が (y,x) の関数
#[test]
fn a2_8_right() {
    check(&[
        (&[r"f(y,x)=y^(2)x"], r"@diff(y) f(3,5)", false, Latex(r"30")),
        (&[r"f(y,x)=y^(2)x"], r"@at(@pdiff(1) f,x,3,y,5)", false, Number(30.0)),
        (&[r"f(y,x)=y^(2)x"], r"@at(@pdiff(2) f,x,3,y,5)", false, Number(9.0)),
        (&[r"f(y,x)=y^(2)x"], r"@lim(h,0) ((f(3,5+h)-f(3,5))/(h))", false, Latex(r"9")),
        (&[r"f(y,x)=y^(2)x"], r"@lim(h,0) ((f(3+h,5)-f(3,5))/(h))", false, Latex(r"30")),
        (&[r"f(y,x)=y^(2)x"], r"@at(@pdiff(1) f,x,3,y,5) = @lim(h,0) ((f(3+h,5)-f(3,5))/(h))", false, True),
        (&[r"f(y,x)=y^(2)x"], r"@at(@pdiff(1) f,x,3,y,5) = @lim(h,0) ((f(3,5+h)-f(3,5))/(h))", false, False),
    ]);
}

#[test]
fn a2_8_wrong_4() {
    check(&[
        (&[r"f(y,x)=y^(2)x"], r"@argat(@diff(x)  f,3,5)", false, Number(9.0)),
        (&[r"f(y,x)=y^(2)x"], r"f_(x)(3,5)", false, Number(9.0)),
        (&[r"f(y,x)=y^(2)x"], r"f_(y)(3,5)", false, Number(30.0)),
        (&[r"f(y,x)=y^(2)x"], r"f_(x)(3,5)=9", false, True),
        (&[r"f(y,x)=y^(2)x"], r"f_(x)(3,5)=30", false, NotTrue),
    ]);
}

// A2-9 |x|+y の (0,1)（x では無い、y ではある）
#[test]
fn a2_9_right() {
    check(&[
        (&[r"f(x,y)= abs(x)+y"], r"f_(x)(0,1)", false, Nothing),
        (&[r"f(x,y)= abs(x)+y"], r"@argat(@diff(x)  f,0,1)", false, Nothing),
        (&[r"f(x,y)= abs(x)+y"], r"f_(y)(0,1)", false, Number(1.0)),
        (&[r"f(x,y)= abs(x)+y"], r"f_(x)(2,1)", false, Number(1.0)),
        (&[r"f(x,y)= abs(x)+y"], r"@lim(h,0) ((f(h,1)-f(0,1))/(h))", false, Nothing),
        (&[r"f(x,y)= abs(x)+y"], r"@lim(h,0,1) ((f(h,1)-f(0,1))/(h))", false, Latex(r"1")),
        (&[r"f(x,y)= abs(x)+y"], r"@lim(k,0) ((f(0,1+k)-f(0,1))/(k))", false, Latex(r"1")),
        (&[r"f(x,y)= abs(x)+y"], r"f_(x)(0,1)=0", false, Nothing),
        (&[r"f(x,y)= abs(x)+y"], r"f_(x)(0,1)=1", false, Nothing),
        (&[r"f(x,y)= abs(x)+y"], r"f_(y)(0,1)=1", false, True),
    ]);
}

// A2-10 xy/(x²+y²)（連続でないのに偏微分はある。2 階は無い）
#[test]
fn a2_10_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(0,0)", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,2)", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(h,0) ((f(h,0)-f(0,0))/(h))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(k,0) ((f_(x)(0,k)-f_(x)(0,0))/(k))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)=0", false, True),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(xy)(0,0)=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,2)=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, NotTrue),
    ]);
}

// A2-11 4 変数・番号つきの文字
#[test]
fn a2_11_right() {
    check(&[
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"F_(x_4)(1,2,3,4)", false, Number(24.0)),
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"@at(@diff(x_4) F,x_1,1,x_2,2,x_3,3,x_4,4)", false, Latex(r"24")),
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"@lim(h,0) ((F(1,2,3,4+h)-F(1,2,3,4))/(h))", true, Latex(r"24")),
    ]);
}

#[test]
fn a2_11_wrong_5() {
    check(&[
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"@diff(x_4) F (1,2,3,4)", false, Number(24.0)),
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"@diff(x_1) F (1,2,3,4)", false, Number(2.0)),
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"@diff(x_4) F(1,2,3,4)", false, Number(24.0)),
    ]);
}

#[test]
fn a2_11_unread() {
    check(&[
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"D_4F(1,2,3,4)", false, Number(24.0)),
        (&[r"F(x_1,x_2,x_3,x_4)=x_1x_2+x_3x_4^(2)"], r"@restrict(@diff(x_4) F,(1,2,3,4))", false, Number(24.0)),
    ]);
}

// A2-12 入れてから微分・微分してから入れる
#[test]
fn a2_12_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"f_(x)(1,2*1)", false, Number(4.0)),
        (&[r"f(x,y)=x^(2)y"], r"@at(@diff(x) f(x,2x),x,1)", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(h,0) ((f(1+h,2(1+h))-f(1,2))/(h))", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y"], r"@diff(x) f(x,2x)=f_(x)(x,2x)+2f_(y)(x,2x)", false, True),
        (&[r"f(x,y)=x^(2)y"], r"f_(x)(x,2x)=4x^(2)", false, True),
        (&[r"f(x,y)=x^(2)y"], r"f_(y)(y,x)=y^(2)", false, True),
    ]);
}

#[test]
fn a2_12_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"f_(x)(a,b)", false, Same(r"f_(x)(a,b)=2ab")),
    ]);
}

// A2-13 片側の偏微分 |x|y の (0,3)
#[test]
fn a2_13_right() {
    check(&[
        (&[r"f(x,y)= abs(x)y"], r"f_(x)(0,3)", false, Nothing),
        (&[r"f(x,y)= abs(x)y"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= abs(x)y"], r"@lim(h,0,1) ((f(h,3)-f(0,3))/(h))", false, Latex(r"3")),
        (&[r"f(x,y)= abs(x)y"], r"@lim(h,0,-1) ((f(h,3)-f(0,3))/(h))", false, Latex(r"-3")),
        (&[r"f(x,y)= abs(x)y"], r"@lim(h,0) ((f(h,0)-f(0,0))/(h))", false, Latex(r"0")),
        (&[r"f(x,y)= abs(x)y"], r"f_(x)(0,0)=0", false, True),
        (&[r"f(x,y)= abs(x)y"], r"f_(x)(0,3)=0", false, Nothing),
        (&[r"f(x,y)= abs(x)y"], r"f_(x)(0,3)=3", false, Nothing),
    ]);
}

#[test]
fn a2_13_unread() {
    check(&[
        (&[r"f(x,y)= abs(x)y"], r"@diff(x) ^(+)f(0,3)", false, Number(3.0)),
        (&[r"f(x,y)= abs(x)y"], r"((∂^(+)f)/(∂x))(0,3)", false, Number(3.0)),
    ]);
}

// ---------------------------------------------------------------- B 全微分

// B-1 x²y の (1,2)
#[test]
fn b_1_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"df_((1,2))((3,4))", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y"], r"Df(1,2) @gauss((3,4))", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y"], r"J_(f)(1,2) ⟦3;4⟧", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y"], r"J_(f)(1,2)", false, Latex(r"\begin{pmatrix}4 & 1\end{pmatrix}")),
        (&[r"f(x,y)=x^(2)y"], r"@grad f(1,2)*(3,4)", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y"], r"d f_((1,2))((3,4))", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y", r"p=(1,2)", r"v=(3,4)"], r"df_(p)(v)", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y"], r"J_(f)(1,2)(3,4)", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-(4h+k)))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[r"f(x,y)=x^(2)y"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-(3h+k)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)=x^(2)y"], r"@at(@diff(t) f(1+3t,2+4t),t,0)", false, Latex(r"16")),
        (&[r"f(x,y)=x^(2)y"], r"df=2xy dx+x^(2) dy", false, True),
        (&[r"f(x,y)=x^(2)y"], r"df=x^(2) dx+2xy dy", false, False),
        (&[r"f(x,y)=x^(2)y"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-(3h+k)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)=x^(2)y"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-(4h-k)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)=x^(2)y"], r"df_((1,2))((3,4))= @grad f(1,2)*(3,4)", false, True),
        (&[r"f(x,y)=x^(2)y"], r"df_((1,2))((3,4))= @grad f(1,2)*(4,3)", false, False),
    ]);
}

#[test]
fn b_1_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"df(1,2)(3,4)", false, Number(16.0)),
        (&[r"f(x,y)=x^(2)y"], r"df_((1,2))(3,4)", false, Number(16.0)),
        (&[r"f(x,y)=x^(2)y"], r"Df(1,2)(3,4)", false, Number(16.0)),
        (&[r"f(x,y)=x^(2)y", r"a=(1,2)", r"h=(3,4)"], r"df(a)(h)", false, Number(16.0)),
        (&[r"f(x,y)=x^(2)y"], r"f'(1,2)(3,4)", false, Number(16.0)),
        (&[r"f(x,y)=x^(2)y", r"a=(1,2)", r"L(x,y)=4x+y"], r"@lim(v,0) ((abs(f(a+v)-f(a)-L(v)))/(abs(v)))", false, Number(0.0)),
    ]);
}

// B-2 合成 f(x(t),y(t))
#[test]
fn b_2_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"x(t)= cos t", r"y(t)= sin t"], r"f_(x)(x(0),y(0))x'(0)+f_(y)(x(0),y(0))y'(0)", false, Number(1.0)),
        (&[r"f(x,y)=x^(2)y", r"x(t)= cos t", r"y(t)= sin t"], r"@lim(h,0) ((f(x(0+h),y(0+h))-f(x(0),y(0)))/(h))", false, Latex(r"1")),
        (&[r"f(x,y)=x^(2)y", r"x(t)= cos t", r"y(t)= sin t"], r"@lim(h,0) ((f(x(h),y(h))-f(x(0),y(0)))/(h))", false, Latex(r"1")),
        (&[r"f(x,y)=x^(2)y", r"x(t)= cos t", r"y(t)= sin t"], r"@diff( t) f(x(t),y(t))= cos ^(3)t+2 cos t sin ^(2)t", false, False),
    ]);
}

#[test]
fn b_2_wrong_6() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"x(t)= cos t", r"y(t)= sin t"], r"@diff( t) f(x(t),y(t))= cos ^(3)t-2 cos t sin ^(2)t", false, True),
    ]);
}

#[test]
fn b_2_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"x(t)= cos t", r"y(t)= sin t"], r"@diff( t) f(x,y)=f_(x)(x,y)x'+f_(y)(x,y)y'", true, True),
        (&[r"f(x,y)=x^(2)y", r"x(t)= cos t", r"y(t)= sin t"], r"@diff( t) f(x(t),y(t))=f_(x)(x(t),y(t))x'(t)", false, NotTrue),
    ]);
}

// B-3 xy/√(x²+y²)（偏微分は 0、全微分できない）
#[test]
fn b_3_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"df_((0,0))((1,1))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"Df(0,0) @gauss((1,1))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0,1) ((abs(f(t,t)-f(0,0)))/(sqrt(t^(2)+t^(2))))", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)-0h-0k))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)=0", false, True),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, True),
    ]);
}

// B-4 ベクトル値 F=(x²−y, xy) の (1,2)
#[test]
fn b_4_right() {
    check(&[
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"J_(F)(1,2)", false, Latex(r"\begin{pmatrix}2 & -1\\2 & 1\end{pmatrix}")),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"DF(1,2)", false, Latex(r"\begin{pmatrix}2 & -1\\2 & 1\end{pmatrix}")),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"@det J_(F)(1,2)", false, Latex(r"4")),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"dF_((1,2))((1,1))", false, Latex(r"\left(1,3\right)")),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"@mlim((h,k),(0,0)) ((abs(F(1+h,2+k)-F(1,2)-(2h-k,2h+k)))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"@mlim((h,k),(0,0)) ((abs(F(1+h,2+k)-F(1,2)-(2h+k,2h+k)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"J_(F)(1,2)= ⟦2,-1;2,1⟧", false, True),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"J_(F)(1,2)= ⟦2,2;-1,1⟧", false, False),
    ]);
}

#[test]
fn b_4_unread() {
    check(&[
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"DF(1,2) @gauss((1,1))", false, Latex(r"\left(1,3\right)")),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"@det(@jacobianof((F_1,F_2),x,y)) (1,2)", false, Number(4.0)),
        (&[r"F(x,y)=(x^(2)-y,xy)"], r"@lim(t,0) ((F(1+t,2+t)-F(1,2))/(t))", true, Latex(r"\left(1,3\right)")),
    ]);
}

// B-5 3 変数 xyz の (1,2,3)
#[test]
fn b_5_right() {
    check(&[
        (&[r"f(x,y,z)=xyz"], r"df_((1,2,3))((1,1,1))", false, Latex(r"11")),
        (&[r"f(x,y,z)=xyz"], r"Df(1,2,3) @gauss((1,1,1))", false, Latex(r"11")),
        (&[r"f(x,y,z)=xyz"], r"@grad f(1,2,3)", false, Latex(r"\left(6,3,2\right)")),
        (&[r"f(x,y,z)=xyz"], r"@mlim((h,k,l),(0,0,0)) ((abs(f(1+h,2+k,3+l)-6-6h-3k-2l))/(sqrt(h^(2)+k^(2)+l^(2))))", false, Number(0.0)),
        (&[r"f(x,y,z)=xyz"], r"@lim(t,0) ((f(1+t,2+t,3+t)-f(1,2,3))/(t))", false, Latex(r"11")),
        (&[r"f(x,y,z)=xyz"], r"df=yz dx+zx dy+xy dz", false, True),
        (&[r"f(x,y,z)=xyz"], r"df=xy dx+yz dy+zx dz", false, False),
        (&[r"f(x,y,z)=xyz"], r"@mlim((h,k,l),(0,0,0)) ((abs(f(1+h,2+k,3+l)-6-6h-3k-3l))/(sqrt(h^(2)+k^(2)+l^(2))))=0", false, Nothing),
    ]);
}

// B-6 文字の名前 g(u,v)=u e^v の (1,0)
#[test]
fn b_6_right() {
    check(&[
        (&[r"g(u,v)=ue^(v)"], r"dg_((1,0))((2,3))", false, Latex(r"5")),
        (&[r"g(u,v)=ue^(v)"], r"Dg(1,0) @gauss((2,3))", false, Latex(r"5")),
        (&[r"g(u,v)=ue^(v)"], r"J_(g)(1,0)", false, Latex(r"\begin{pmatrix}1 & 1\end{pmatrix}")),
        (&[r"g(u,v)=ue^(v)"], r"@mlim((h,k),(0,0)) ((abs(g(1+h,k)-1-h-k))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[r"g(u,v)=ue^(v)"], r"@lim(t,0) ((g(1+2t,3t)-g(1,0))/(t))", false, Latex(r"5")),
        (&[r"g(u,v)=ue^(v)"], r"dg=e^(v) du+ue^(v) dv", false, True),
        (&[r"g(u,v)=ue^(v)"], r"dg=ue^(v) du+e^(v) dv", false, False),
        (&[r"g(u,v)=ue^(v)"], r"@mlim((h,k),(0,0)) ((abs(g(1+h,k)-1-h))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
    ]);
}

// B-7 |x|+|y|（(1,1) ではできる、原点ではできない）
#[test]
fn b_7_right() {
    check(&[
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"df_((1,1))((2,5))", false, Latex(r"7")),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"Df(0,0) @gauss((2,5))", false, Nothing),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"Df(1,1) @gauss((2,5))", false, Latex(r"7")),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)-h-k))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
    ]);
}

#[test]
fn b_7_unread() {
    check(&[
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"df_((0,0))((2,5))", false, Nothing),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,1+k)-f(1,1)-h-k))/(sqrt(h^(2)+k^(2))))=0", false, True),
    ]);
}

// B-8 r² sin(1/r)（偏微分は連続でないが、全微分できる）
#[test]
fn b_8_unread() {
    check(&[
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"df_((0,0))((3,4))", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"Df(0,0) @gauss((3,4))", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(h,0) ((f(h,0)-f(0,0))/(h))", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(x,0) f_(x)(x,0)", false, Nothing),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, True),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)-h))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
    ]);
}

// B-9 時間にも直に依る f(t,x(t))（全微分と偏微分）
#[test]
fn b_9_right() {
    check(&[
        (&[r"f(t,x)=tx^(2)", r"x(t)=t^(3)"], r"f_(t)(1,1)", false, Number(1.0)),
        (&[r"f(t,x)=tx^(2)", r"x(t)=t^(3)"], r"@lim(h,0) ((f(1+h,x(1+h))-f(1,x(1)))/(h))", false, Latex(r"7")),
        (&[r"f(t,x)=tx^(2)", r"x(t)=t^(3)"], r"@diff( t) f(t,x(t))=t^(6)", false, False),
    ]);
}

#[test]
fn b_9_wrong_4() {
    check(&[
        (&[r"f(t,x)=tx^(2)", r"x(t)=t^(3)"], r"f_(t)(1,x(1))+f_(x)(1,x(1))x'(1)", false, Number(7.0)),
    ]);
}

#[test]
fn b_9_wrong_6() {
    check(&[
        (&[r"f(t,x)=tx^(2)", r"x(t)=t^(3)"], r"@diff( t) f(t,x(t))=7t^(6)", false, True),
    ]);
}

#[test]
fn b_9_unread() {
    check(&[
        (&[r"f(t,x)=tx^(2)", r"x(t)=t^(3)"], r"@diff( t) f(t,x)=f_(t)(t,x)+f_(x)(t,x)x'", true, True),
        (&[r"f(t,x)=tx^(2)", r"x(t)=t^(3)"], r"@diff( t) f(t,x(t))=f_(t)(t,x(t))", false, NotTrue),
    ]);
}

// B-10 積・商の全微分
#[test]
fn b_10_right() {
    check(&[
        (&[], r"d(xy)", false, Latex(r"y\,dx+x\,dy")),
        (&[], r"d(((x)/(y)))", false, Latex(r"\frac{1}{y}\,dx-\frac{x}{y^{2}}\,dy")),
        (&[], r"@mlim((h,k),(0,0)) ((abs((2+h)(3+k)-6-3h-2k))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[], r"d(xy)=x dy+y dx", false, True),
        (&[], r"d(xy)=x dx+y dy", false, False),
        (&[], r"d(((x)/(y)))=((y dx-x dy)/(y^(2)))", false, True),
        (&[], r"d(((x)/(y)))=((x dy-y dx)/(y^(2)))", false, False),
        (&[], r"d( sin (xy))= cos (xy)(y dx+x dy)", false, True),
    ]);
}

#[test]
#[ignore = "未対応: dx dy は dx∧dy か対称な積か決まらないので、書き方を聞き返す（真とは言わない）"]
fn b_10_unread() {
    check(&[
        (&[], r"d(xy)=dx dy", false, NotTrue),
    ]);
}

// B-11 定義の文（ε–δ ではなく、L があるか）
#[test]
fn b_11_right() {
    check(&[
        (&[r"f(x,y)=x^(2)+3y"], r"df_((2,1))((1,1))", false, Latex(r"7")),
        (&[r"f(x,y)=x^(2)+3y"], r"@grad f(2,1)", false, Latex(r"\left(4,3\right)")),
        (&[r"f(x,y)=x^(2)+3y"], r"@mlim((x,y),(2,1)) ((abs(f(x,y)-f(2,1)-4(x-2)))/(sqrt((x-2)^(2)+(y-1)^(2))))", false, Nothing),
        (&[r"f(x,y)=x^(2)+3y"], r"@mlim((x,y),(2,1)) ((abs(f(x,y)-f(2,1)-3(x-2)-4(y-1)))/(sqrt((x-2)^(2)+(y-1)^(2))))=0", false, Nothing),
    ]);
}

#[test]
fn b_11_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)+3y"], r"@mlim((x,y),(2,1)) ((abs(f(x,y)-f(2,1)-4(x-2)-3(y-1)))/(sqrt((x-2)^(2)+(y-1)^(2))))=0", false, True),
    ]);
}

// ---------------------------------------------------------------- C 方向微分

// C-1 x²y の (1,2)、向き (1,2)
#[test]
fn c_1_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"@at(@dirv((1,2)) f,x,1,y,2)", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y"], r"@at(@ddir((1,2)) f,x,1,y,2)", false, Latex(r"\frac{6\sqrt{5}}{5}")),
        (&[r"f(x,y)=x^(2)y"], r"@grad f(1,2)*(1,2)", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y", r"{vec_v} =(1,2)"], r"@at(@dirv({vec_v}) f,x,1,y,2)", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y", r"{vec_v} =(1,2)"], r"@at(@ddir({vec_v}) f,x,1,y,2)", false, Latex(r"\frac{6\sqrt{5}}{5}")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"D_(v)f(1,2)", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"@grad f(1,2)*((v)/(abs(v)))", false, Latex(r"\frac{6\sqrt{5}}{5}")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(t,0) ((f(1+t,2+2t)-f(1,2))/(t))", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y", r"a=(1,2)", r"v=(1,2)"], r"@lim(t,0) ((f(a+tv)-f(a))/(t))", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(t,0) ((f(1+((t)/(sqrt(5))),2+((2t)/(sqrt(5))))-f(1,2))/(t))", false, Latex(r"\frac{6\sqrt{5}}{5}")),
        (&[r"f(x,y)=x^(2)y", r"a=(1,2)", r"v=(1,2)"], r"@lim(t,0) ((f(a+t((v)/(abs(v))))-f(a))/(t))", false, Latex(r"\frac{6\sqrt{5}}{5}")),
        (&[r"f(x,y)=x^(2)y", r"a=(1,2)", r"v=(1,2)"], r"@at(@diff(t) f(a+tv),t,0)", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(t,0) ((f((1,2)+t(1,2))-f(1,2))/(t))", false, Latex(r"6")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"D_(v)f(1,2)= @grad f(1,2)*v", false, True),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"D_(v)f(1,2)= @grad f(1,2)*((v)/(abs(v)))", false, False),
        (&[r"f(x,y)=x^(2)y"], r"@at(@dirv((1,2)) f,x,1,y,2) = @lim(t,0) ((f(1+t,2+2t)-f(1,2))/(t))", false, True),
        (&[r"f(x,y)=x^(2)y"], r"@at(@ddir((1,2)) f,x,1,y,2) = @lim(t,0) ((f(1+t,2+2t)-f(1,2))/(t))", false, False),
        (&[r"f(x,y)=x^(2)y"], r"@at(@dirv((1,2)) f,x,1,y,2) = @lim(t,0) ((f(1+t,2+t)-f(1,2))/(t))", false, False),
        (&[r"f(x,y)=x^(2)y"], r"@at(@ddir((1,2)) f,x,1,y,2) = @lim(t,0) ((f(1+t,2+t)-f(1,2))/(t))", false, False),
    ]);
}

#[test]
fn c_1_wrong_7() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"@argat(@diff(v)  f,1,2)", false, Number(6.0)),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"@bdiff(v) f(1,2)", false, Number(6.0)),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"@diff(v) f(1,2)", false, Number(6.0)),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"@bdiff(v) f(1,2)=6", false, True),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"@bdiff(v) f(1,2)=0", false, NotTrue),
    ]);
}

#[test]
fn c_1_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"{vec_v} =(1,2)"], r"((∂f)/(∂ {vec_v}))(1,2)", false, Number(6.0)),
        (&[r"f(x,y)=x^(2)y"], r"f'((1,2);(1,2))", false, Number(6.0)),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"p=(1,2)"], r"f'(p;v)", false, Number(6.0)),
        (&[r"f(x,y)=x^(2)y"], r"@restrict(@dirv((1,2)) f,(1,2))", false, Number(6.0)),
        (&[r"f(x,y)=x^(2)y"], r"@restrict(@ddir((1,2)) f,(1,2))", false, Number(2.6832815729997477)),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)"], r"(v* @grad )f(1,2)", false, Number(6.0)),
    ]);
}

// C-2 x²y/(x⁴+y²)（全部の向きにあるのに連続でない）
#[test]
fn c_2_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@ddir((1,1)) f,x,0,y,0)", false, Number(0.7071067811865475)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((2,1)) f,x,0,y,0)", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@ddir((2,1)) f,x,0,y,0)", false, Number(1.7888543819998317)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((3,-2)) f,x,0,y,0)", false, Number(-4.5)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@ddir((3,-2)) f,x,0,y,0)", false, Number(-1.2480754415067656)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))", r"v=(2,1)"], r"D_(v)f(0,0)", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(2t,t)-f(0,0))/(t))", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(3t,-2t)-f(0,0))/(t))", false, Number(-4.5)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(t,0)-f(0,0))/(t))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Same(r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=((a^(2))/(b))")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(x,0) f(x,x^(2))", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((2,1)) f,x,0,y,0) =((2^(2))/(1))", false, True),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@ddir((2,1)) f,x,0,y,0) =((2^(2))/(1))", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0) = @grad f(0,0)*(1,1)", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0) =0", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(2t,t)-f(0,0))/(t))=4", false, True),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(2t,t)-f(0,0))/(t))=0", false, NotTrue),
    ]);
}

// C-3 3 変数 xyz の (1,2,3)、向き (1,1,1)
#[test]
fn c_3_right() {
    check(&[
        (&[r"f(x,y,z)=xyz"], r"@at(@dirv((1,1,1)) f,x,1,y,2,z,3)", false, Latex(r"11")),
        (&[r"f(x,y,z)=xyz"], r"@at(@ddir((1,1,1)) f,x,1,y,2,z,3)", false, Latex(r"\frac{11\sqrt{3}}{3}")),
        (&[r"f(x,y,z)=xyz"], r"@grad f(1,2,3)*(1,1,1)", false, Latex(r"11")),
        (&[r"f(x,y,z)=xyz"], r"@grad f(1,2,3)*(((1,1,1))/(sqrt(3)))", false, Latex(r"\frac{11\sqrt{3}}{3}")),
        (&[r"f(x,y,z)=xyz"], r"@lim(t,0) ((f(1+t,2+t,3+t)-f(1,2,3))/(t))", false, Latex(r"11")),
        (&[r"f(x,y,z)=xyz"], r"@lim(t,0) ((f((1,2,3)+t(1,1,1))-f(1,2,3))/(t))", false, Latex(r"11")),
        (&[r"f(x,y,z)=xyz"], r"@at(@dirv((1,1,1)) f,x,1,y,2,z,3) =11", false, True),
        (&[r"f(x,y,z)=xyz"], r"@at(@ddir((1,1,1)) f,x,1,y,2,z,3) =11", false, False),
        (&[r"f(x,y,z)=xyz"], r"@at(@dirv((1,1,1)) f,x,1,y,2,z,3) =6", false, False),
        (&[r"f(x,y,z)=xyz"], r"@at(@ddir((1,1,1)) f,x,1,y,2,z,3) =6", false, False),
    ]);
}

// C-4 |x|+|y| の原点（両側は無い、片側はある）
#[test]
fn c_4_right() {
    check(&[
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@at(@dirv((3,4)) f,x,0,y,0)", false, Nothing),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@at(@dirv((3,4)) f,x,1,y,1)", false, Latex(r"7")),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@at(@ddir((3,4)) f,x,1,y,1)", false, Latex(r"\frac{7}{5}")),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@lim(t,0) ((f(3t,4t)-f(0,0))/(t))", false, Nothing),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@lim(t,0,1) ((f(3t,4t)-f(0,0))/(t))", false, Latex(r"7")),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@lim(t,0,-1) ((f(3t,4t)-f(0,0))/(t))", false, Latex(r"-7")),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@at(@dirv((3,4)) f,x,0,y,0) =7", false, Nothing),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@at(@dirv((3,4)) f,x,0,y,0) =0", false, Nothing),
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"@lim(t,0,1) ((f(3t,4t)-f(0,0))/(t))=7", false, True),
    ]);
}

#[test]
fn c_4_unread() {
    check(&[
        (&[r"f(x,y)= abs(x)+ abs(y)"], r"D_((3,4))^(+)f(0,0)", false, Number(7.0)),
    ]);
}

// C-5 文字の名前 g(s,t)=s²−st の (2,1)、向き w=(−1,3)
#[test]
fn c_5_right() {
    check(&[
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"D_(w)g(2,1)", false, Latex(r"-9")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@at(@dirv((-1,3)) g,x,2,y,1)", false, Latex(r"-9")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@at(@ddir((-1,3)) g,x,2,y,1)", false, Latex(r"-\frac{9\sqrt{10}}{10}")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@grad g(2,1)*w", false, Latex(r"-9")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@grad g(2,1)", false, Latex(r"\left(3,-2\right)")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"Dg(2,1) @gauss(w)", false, Latex(r"-9")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@lim(r,0) ((g(2-r,1+3r)-g(2,1))/(r))", false, Latex(r"-9")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@lim(r,0) ((g((2,1)+rw)-g(2,1))/(r))", false, Latex(r"-9")),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@grad g(2,1)*w= @lim(r,0) ((g((2,1)+rw)-g(2,1))/(r))", false, True),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"@grad g(2,1)*w= @lim(r,0) ((g((2,1)-rw)-g(2,1))/(r))", false, False),
        (&[r"g(s,t)=s^(2)-st", r"w=(-1,3)"], r"Dg(2,1) @gauss(w) =9", false, False),
    ]);
}

// C-6 角で決める向き (cos θ, sin θ)
#[test]
fn c_6_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"@at(@dirv((cos((pi)/(3)),sin((pi)/(3)))) f,x,1,y,2)", false, Latex(r"\frac{4+\sqrt{3}}{2}")),
        (&[r"f(x,y)=x^(2)y"], r"@grad f(1,2)*( cos ((pi)/(3)), sin ((pi)/(3)))", false, Latex(r"\frac{4+\sqrt{3}}{2}")),
        (&[r"f(x,y)=x^(2)y"], r"@lim(t,0) ((f(1+t cos ((pi)/(3)),2+t sin ((pi)/(3)))-f(1,2))/(t))", false, Latex(r"\frac{4+\sqrt{3}}{2}")),
        (&[r"f(x,y)=x^(2)y"], r"@max(s,0,2 pi) (4 cos s+ sin s)", false, Number(4.123105625617661)),
        (&[r"f(x,y)=x^(2)y"], r"abs( @grad f(1,2))= sqrt(17)", false, True),
    ]);
}

#[test]
fn c_6_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y"], r"@at(@dirv((coss,sins)) f,x,1,y,2) =4 cos s+ sin s", false, True),
        (&[r"f(x,y)=x^(2)y"], r"@at(@dirv((coss,sins)) f,x,1,y,2) = cos s+4 sin s", false, NotTrue),
    ]);
}

// C-7 √(x²+y²) の原点
#[test]
fn c_7_right() {
    check(&[
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@at(@dirv((3,4)) f,x,0,y,0)", false, Nothing),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Nothing),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@at(@dirv((3,4)) f,x,3,y,4)", false, Latex(r"5")),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@at(@ddir((3,4)) f,x,3,y,4)", false, Latex(r"1")),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@lim(t,0) ((f(3t,4t)-f(0,0))/(t))", false, Nothing),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@lim(t,0,1) ((f(3t,4t)-f(0,0))/(t))", false, Latex(r"5")),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@at(@dirv((3,4)) f,x,0,y,0) =5", false, Nothing),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"@at(@dirv((3,4)) f,x,0,y,0) =0", false, Nothing),
        (&[r"f(x,y)= sqrt(x^(2)+y^(2))"], r"f_(x)(0,0)=0", false, Nothing),
    ]);
}

// C-8 文字の向き (a,b)
#[test]
fn c_8_right() {
    check(&[
        (&[r"f(x,y)=2x-3y"], r"@lim(t,0) ((f(x+ta,y+tb)-f(x,y))/(t))=2a-3b", false, True),
        (&[r"f(x,y)=2x-3y"], r"@lim(t,0) ((f(x+ta,y+tb)-f(x,y))/(t))=3a-2b", false, False),
        (&[r"f(x,y)=2x-3y"], r"@lim(t,0) ((f(1+ta,1+tb)-f(1,1))/(t))= @grad f(1,1)*(a,b)", false, True),
    ]);
}

#[test]
fn c_8_unread() {
    check(&[
        (&[r"f(x,y)=2x-3y"], r"@grad f(1,1)*(a,b)", false, Same(r"@grad f(1,1)*(a,b)=2a-3b")),
        (&[r"f(x,y)=2x-3y"], r"Df(1,1) @gauss((a,b))", false, Same(r"Df(1,1) @gauss((a,b)) =2a-3b")),
        (&[r"f(x,y)=2x-3y"], r"@lim(t,0) ((f(1+ta,1+tb)-f(1,1))/(t))", false, Same(r"@lim(t,0) ((f(1+ta,1+tb)-f(1,1))/(t))=2a-3b")),
    ]);
}

// C-9 2 階の方向微分 vᵀHv
#[test]
fn c_9_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"D^(2)f(1,2)[v,v]", false, Latex(r"12")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"v^(T)H_(f)(1,2)v", false, Latex(r"12")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"@lim(t,0) ((f(a+tv)-2f(a)+f(a-tv))/(t^(2)))", false, Latex(r"12")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"@at(@diff(t,2) f(a+tv),t,0)", false, Latex(r"12")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"@at(@diff(t,2) f(1+t,2+2t),t,0)", false, Latex(r"12")),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"D^(2)f(1,2)[v,v]=12", false, True),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"D^(2)f(1,2)[v,v]=6", false, False),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"D^(2)f(1,2)[v,v]= @at(@diff(t,2) f(1+t,2+2t),t,0)", false, True),
    ]);
}

#[test]
fn c_9_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"D_(v)^(2)f(1,2)", false, Number(12.0)),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"D_(v)D_(v)f(1,2)", false, Number(12.0)),
        (&[r"f(x,y)=x^(2)y", r"v=(1,2)", r"a=(1,2)"], r"D_(v)(D_(v)f)(1,2)", false, Number(12.0)),
    ]);
}

// C-10 ∛(xy) の原点（偏微分は 0、斜めは無限大）
#[test]
fn c_10_right() {
    check(&[
        (&[r"f(x,y)= surd(xy,3)"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Nothing),
        (&[r"f(x,y)= surd(xy,3)"], r"@at(@dirv((0,1)) f,x,0,y,0)", false, Latex(r"0")),
        (&[r"f(x,y)= surd(xy,3)"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Nothing),
        (&[r"f(x,y)= surd(xy,3)"], r"@lim(t,0,1) ((f(t,t)-f(0,0))/(t))", false, Latex(r"+∞")),
        (&[r"f(x,y)= surd(xy,3)"], r"@lim(t,0) ((f(0,t)-f(0,0))/(t))", false, Latex(r"0")),
        (&[r"f(x,y)= surd(xy,3)"], r"@at(@dirv((1,1)) f,x,0,y,0) =0", false, Nothing),
        (&[r"f(x,y)= surd(xy,3)"], r"@at(@dirv((0,1)) f,x,0,y,0) =0", false, True),
    ]);
}

// ---------------------------------------------------------------- D1 二重数

// D1-1 (2+ε)³
#[test]
fn d1_1_right() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"(2+ {varepsilon} )^(3)", false, Latex(r"8+12\,\varepsilon")),
        (&[r"{epsilon} ^(2)=0"], r"(2+ {epsilon} )^(3)", false, Latex(r"8+12\,\epsilon")),
        (&[], r"@lim(h,0) (((2+h)^(3)-2^(3))/(h))", false, Latex(r"12")),
        (&[r"{varepsilon} ^(2)=0"], r"(2+ {varepsilon} )^(3)=8+12 {varepsilon}", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"(2+ {varepsilon} )^(3)=8+6 {varepsilon}", false, False),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )^(3)=8+12 {varepsilon} in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )^(3)=8+6 {varepsilon} in D", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_1_unread() {
    check(&[
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )^(3)", false, Same(r"(2+ {varepsilon} )^(3)=8+12 {varepsilon}")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )^(3)=8+12 {varepsilon}", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )^(3)=8+6 {varepsilon}", false, NotTrue),
    ]);
}

// D1-2 sin(a+ε)
#[test]
fn d1_2_right() {
    check(&[
        (&[], r"@lim(h,0) ((sin (1+h)- sin 1)/(h))", false, Latex(r"\cos 1")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"sin (a+ {varepsilon} )= sin a+ {varepsilon} cos a in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"sin (a+ {varepsilon} )= sin a- {varepsilon} cos a in D", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_2_unread() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"sin (a+ {varepsilon} )", false, Same(r"sin (a+ {varepsilon} )= sin a+ {varepsilon} cos a")),
        (&[r"{varepsilon} ^(2)=0"], r"sin (((pi)/(3))+ {varepsilon} )", false, Same(r"sin (((pi)/(3))+ {varepsilon} )=((sqrt(3))/(2))+((1)/(2)) {varepsilon}")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"sin (a+ {varepsilon} )", false, Same(r"sin (a+ {varepsilon} )= sin a+ {varepsilon} cos a")),
        (&[], r"@lim(h,0) ((sin (a+h)- sin a)/(h))", false, Same(r"@lim(h,0) ((sin (a+h)- sin a)/(h))= cos a")),
    ]);
}

// D1-3 1/(a+ε)
#[test]
fn d1_3_right() {
    check(&[
        (&[], r"@lim(h,0) ((((1)/(2+h))-((1)/(2)))/(h))", false, Latex(r"-\frac{1}{4}")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"((1)/(2+ {varepsilon}))=((1)/(2))-(({varepsilon})/(4)) in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"((1)/(2+ {varepsilon}))=((1)/(2))+(({varepsilon})/(4)) in D", false, False),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )(((1)/(2))-(({varepsilon})/(4)))=1 in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"((1)/(a+ {varepsilon}))=((1)/(a))-(({varepsilon})/(a^(2))) in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"((1)/(a+ {varepsilon}))=((1)/(a))+(({varepsilon})/(a^(2))) in D", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_3_unread() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"((1)/(a+ {varepsilon}))", false, Same(r"((1)/(a+ {varepsilon}))=((1)/(a))-(({varepsilon})/(a^(2)))")),
        (&[r"{varepsilon} ^(2)=0"], r"((1)/(2+ {varepsilon}))", false, Same(r"((1)/(2+ {varepsilon}))=((1)/(2))-((1)/(4)) {varepsilon}")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"((1)/(2+ {varepsilon}))", false, Same(r"((1)/(2+ {varepsilon}))=((1)/(2))-((1)/(4)) {varepsilon}")),
        (&[r"{varepsilon} ^(2)=0"], r"((1)/({varepsilon}))", false, Nothing),
        (&[r"{varepsilon} ^(2)=0"], r"((1)/(a+ {varepsilon}))=((1)/(a))-(({varepsilon})/(a^(2)))", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"((1)/(a+ {varepsilon}))=((1)/(a))+(({varepsilon})/(a^(2)))", false, NotTrue),
    ]);
}

// D1-4 f(a+bε)=f(a)+b f′(a)ε
#[test]
fn d1_4_right() {
    check(&[
        (&[r"f(x)=x^(3)-2x", r"{varepsilon} ^(2)=0"], r"f(3+ {varepsilon} )", false, Latex(r"21+25\,\varepsilon")),
        (&[r"f(x)=x^(3)-2x", r"{varepsilon} ^(2)=0"], r"f(3+2 {varepsilon} )", false, Latex(r"21+50\,\varepsilon")),
        (&[r"f(x)=x^(3)-2x"], r"@lim(h,0) ((f(3+h)-f(3))/(h))", false, Latex(r"25")),
        (&[r"f(x)=x^(3)-2x"], r"f'(3)", false, Latex(r"25")),
        (&[r"f(x)=x^(3)-2x", r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"f(3+2 {varepsilon} )=21+50 {varepsilon} in D", false, True),
        (&[r"f(x)=x^(3)-2x", r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"f(3+2 {varepsilon} )=21+25 {varepsilon} in D", false, False),
        (&[r"f(x)=x^(3)-2x", r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"f(a+b {varepsilon} )=f(a)+bf'(a) {varepsilon} in D", false, True),
        (&[r"f(x)=x^(3)-2x", r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"f(a+b {varepsilon} )=f(a)+f'(a) {varepsilon} in D", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_4_unread() {
    check(&[
        (&[r"f(x)=x^(3)-2x", r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"f(3+ {varepsilon} )", false, Same(r"f(3+ {varepsilon} )=21+25 {varepsilon}")),
        (&[r"f(x)=x^(3)-2x", r"{varepsilon} ^(2)=0"], r"f(a+b {varepsilon} )=f(a)+bf'(a) {varepsilon}", false, True),
        (&[r"f(x)=x^(3)-2x", r"{varepsilon} ^(2)=0"], r"f(a+b {varepsilon} )=f(a)+f'(a) {varepsilon}", false, NotTrue),
    ]);
}

// D1-5 e^ε・ln(1+ε)・√(4+ε)・cos ε
#[test]
fn d1_5_right() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"e^({varepsilon})", false, Latex(r"1+\varepsilon")),
        (&[r"{varepsilon} ^(2)=0"], r"@lim(h,0) ((sqrt(4+h)-2)/(h))", false, Latex(r"\frac{1}{4}")),
        (&[r"{varepsilon} ^(2)=0"], r"e^({varepsilon})=1+ {varepsilon}", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"e^({varepsilon})=1+2 {varepsilon}", false, False),
        (&[r"{varepsilon} ^(2)=0"], r"sqrt(4+ {varepsilon})=2+(({varepsilon})/(2))", false, False),
    ]);
}

#[test]
fn d1_5_wrong_11() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"sqrt(4+ {varepsilon})=2+(({varepsilon})/(4))", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"ln (1+ {varepsilon} )= {varepsilon}", false, True),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_5_unread() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"ln (1+ {varepsilon} )", false, Same(r"ln (1+ {varepsilon} )= {varepsilon}")),
        (&[r"{varepsilon} ^(2)=0"], r"sqrt(4+ {varepsilon})", false, Same(r"sqrt(4+ {varepsilon})=2+((1)/(4)) {varepsilon}")),
        (&[r"{varepsilon} ^(2)=0"], r"cos {varepsilon}", false, Number(1.0)),
        (&[r"{varepsilon} ^(2)=0"], r"cos {varepsilon} =1", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"ln (1+ {varepsilon} )=0", false, NotTrue),
    ]);
}

// D1-6 積の微分・合成
#[test]
fn d1_6_right() {
    check(&[
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"f(1+ {varepsilon} )g(1+ {varepsilon} )", false, Latex(r"e+3e\,\varepsilon")),
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"g(f(1+ {varepsilon} ))", false, Latex(r"e+2e\,\varepsilon")),
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"@lim(h,0) ((f(1+h)g(1+h)-f(1)g(1))/(h))", false, Latex(r"3e")),
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"@lim(h,0) ((g(f(1+h))-g(f(1)))/(h))", false, Latex(r"2e")),
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"f(1+ {varepsilon} )g(1+ {varepsilon} )=e+3e {varepsilon}", false, True),
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"f(1+ {varepsilon} )g(1+ {varepsilon} )=e+2e {varepsilon}", false, False),
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"g(f(1+ {varepsilon} ))=e+2e {varepsilon}", false, True),
        (&[r"{varepsilon} ^(2)=0", r"f(x)=x^(2)", r"g(x)=e^(x)"], r"g(f(1+ {varepsilon} ))=e+e {varepsilon}", false, False),
    ]);
}

// D1-7 ほかの文字 η・d と、多変数
#[test]
fn d1_7_right() {
    check(&[
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"@lim(h,0) ((f(1+3h,2+4h)-f(1,2))/(h))", false, Latex(r"16")),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_7_unread() {
    check(&[
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"(1+ {eta} )^(5)", false, Same(r"(1+ {eta} )^(5)=1+5 {eta}")),
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"f(1+ {eta} ,2)", false, Same(r"f(1+ {eta} ,2)=2+4 {eta}")),
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"f(1+3 {eta} ,2+4 {eta} )", false, Same(r"f(1+3 {eta} ,2+4 {eta} )=2+16 {eta}")),
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"(1+ {eta} )^(5)=1+5 {eta}", false, True),
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"(1+ {eta} )^(5)=1+ {eta}", false, NotTrue),
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"f(1+3 {eta} ,2+4 {eta} )=2+16 {eta}", false, True),
        (&[r"{eta} ^(2)=0", r"f(x,y)=x^(2)y"], r"f(1+3 {eta} ,2+4 {eta} )=2+12 {eta}", false, NotTrue),
    ]);
}

// D1-8 2 階: ε₁, ε₂ と ε³=0
#[test]
fn d1_8_right() {
    check(&[
        (&[], r"@lim(h,0) (((2+h)^(3)-2*2^(3)+(2-h)^(3))/(h^(2)))", false, Latex(r"12")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(3))"], r"(2+ {varepsilon} )^(3)=8+12 {varepsilon} +6 {varepsilon} ^(2) in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(3))"], r"(2+ {varepsilon} )^(3)=8+12 {varepsilon} +12 {varepsilon} ^(2) in D", false, False),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(3))"], r"(2+ {varepsilon} )^(3)=8+12 {varepsilon} in D", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_8_unread() {
    check(&[
        (&[r"{varepsilon}_1^(2)=0", r"{varepsilon}_2^(2)=0"], r"(2+ {varepsilon}_1+ {varepsilon}_2)^(3)", false, Same(r"(2+ {varepsilon}_1+ {varepsilon}_2)^(3)=8+12 {varepsilon}_1+12 {varepsilon}_2+12 {varepsilon}_1 {varepsilon}_2")),
        (&[r"{varepsilon} ^(3)=0"], r"(2+ {varepsilon} )^(3)", false, Same(r"(2+ {varepsilon} )^(3)=8+12 {varepsilon} +6 {varepsilon} ^(2)")),
        (&[r"{varepsilon}_1^(2)=0", r"{varepsilon}_2^(2)=0"], r"(2+ {varepsilon}_1+ {varepsilon}_2)^(3)=8+12 {varepsilon}_1+12 {varepsilon}_2+12 {varepsilon}_1 {varepsilon}_2", false, True),
        (&[r"{varepsilon}_1^(2)=0", r"{varepsilon}_2^(2)=0"], r"(2+ {varepsilon}_1+ {varepsilon}_2)^(3)=8+12 {varepsilon}_1+12 {varepsilon}_2+6 {varepsilon}_1 {varepsilon}_2", false, NotTrue),
        (&[r"D=ℝ[ {varepsilon}_1, {varepsilon}_2]/( {varepsilon}_1^(2), {varepsilon}_2^(2))"], r"(2+ {varepsilon}_1+ {varepsilon}_2)^(3)=8+12 {varepsilon}_1+12 {varepsilon}_2+12 {varepsilon}_1 {varepsilon}_2 in D", false, True),
        (&[r"D=ℝ[ {varepsilon}_1, {varepsilon}_2]/( {varepsilon}_1^(2), {varepsilon}_2^(2))"], r"(2+ {varepsilon}_1+ {varepsilon}_2)^(3)=8+12 {varepsilon}_1+12 {varepsilon}_2+6 {varepsilon}_1 {varepsilon}_2 in D", false, NotTrue),
    ]);
}

// ---------------------------------------------------------------- D2 自分で作る（組・行列）

// D2-1 組の演算 ⊗
#[test]
fn d2_1_right() {
    check(&[
        (&[r"(a,b)⊗(c,d)=(ac,ad+bc)"], r"@at(@diff(x) x^(3),x,2)", false, Latex(r"12")),
        (&[r"(a,b)⊗(c,d)=(ac,ad+bc)"], r"(3,1)⊗(3,1)", false, Latex(r"\left(9,6\right)")),
        (&[r"(a,b)⊗(c,d)=(ac,ad+bc)"], r"((2,1)⊗(2,1))⊗(2,1)", false, Latex(r"\left(8,12\right)")),
        (&[r"(a,b)⊗(c,d)=(ac,ad+bc)"], r"(x,1)⊗(x,1)=(x^(2),2x)", false, True),
        (&[r"(a,b)⊗(c,d)=(ac,ad+bc)"], r"((x,1)⊗(x,1))⊗(x,1)=(x^(3),3x^(2))", false, True),
        (&[r"(a,b)⊗(c,d)=(ac,ad+bc)"], r"(3,1)⊗(3,1)=(9,6)", false, True),
        (&[r"(a,b)⊗(c,d)=(ac,ad+bc)"], r"(3,1)⊗(3,1)=(9,1)", false, False),
    ]);
}

// D2-2 組の演算（ほかの記号・名前の関数）
#[test]
fn d2_2_right() {
    check(&[
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"@at(@diff(x) x^(3),x,5)", false, Latex(r"75")),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"(5,1)⋆(5,1)", false, Latex(r"\left(25,10\right)")),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"M((5,1),(5,1))", false, Latex(r"\left(25,10\right)")),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"M((5,1),M((5,1),(5,1)))", false, Latex(r"\left(125,75\right)")),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"S((0,1))", false, Latex(r"\left(0,1\right)")),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"M((x,1),(x,1))=(x^(2),2x)", false, True),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"S(M((x,1),(x,1)))=( sin (x^(2)),2x cos (x^(2)))", false, True),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"(5,1)⋆(5,1)=(25,10)", false, True),
        (&[r"(a,b)⋆(c,d)=(ac,ad+bc)", r"M((a,b),(c,d))=(ac,ad+bc)", r"S((a,b))=( sin a,b cos a)"], r"(5,1)⋆(5,1)=(25,5)", false, False),
    ]);
}

// D2-3 割り算の演算
#[test]
fn d2_3_right() {
    check(&[
        (&[r"Q((a,b),(c,d))=(((a)/(c)),((bc-ad)/(c^(2))))"], r"@at(@diff(x) ((1)/(x)),x,2)", false, Latex(r"-\frac{1}{4}")),
        (&[r"Q((a,b),(c,d))=(((a)/(c)),((bc-ad)/(c^(2))))"], r"Q((1,0),(2,1))", false, Latex(r"\left(\frac{1}{2},-\frac{1}{4}\right)")),
        (&[r"Q((a,b),(c,d))=(((a)/(c)),((bc-ad)/(c^(2))))"], r"Q((1,0),(2,1))=(((1)/(2)),-((1)/(4)))", false, True),
        (&[r"Q((a,b),(c,d))=(((a)/(c)),((bc-ad)/(c^(2))))"], r"Q((1,0),(2,1))=(((1)/(2)),((1)/(4)))", false, False),
    ]);
}

// D2-4 行列 (a 1; 0 a) に多項式
#[test]
fn d2_4_right() {
    check(&[
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"@at(@diff(x) x^(3),x,2)", false, Latex(r"12")),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"f(A)", false, Latex(r"\begin{pmatrix}8 & 12\\0 & 8\end{pmatrix}")),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"A^( 3)", true, Latex(r"\begin{pmatrix}8 & 12\\0 & 8\end{pmatrix}")),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"A^(-1)", false, Latex(r"\begin{pmatrix}\frac{1}{2} & -\frac{1}{4}\\0 & \frac{1}{2}\end{pmatrix}")),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"A^(2)+3A+I", false, Latex(r"\begin{pmatrix}11 & 7\\0 & 11\end{pmatrix}")),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"f(A)= ⟦8,12;0,8⟧", false, True),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"f(A)= ⟦8,8;0,8⟧", false, False),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"⟦a,1;0,a⟧ ^(3)= ⟦a^(3),3a^(2);0,a^(3)⟧", false, True),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"⟦a,1;0,a⟧ ^(3)= ⟦a^(3),a^(2);0,a^(3)⟧", false, False),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"⟦a,1;0,a⟧ ^(-1)= ⟦((1)/(a)),-((1)/(a^(2)));0,((1)/(a))⟧", false, True),
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"⟦a,1;0,a⟧ ^(-1)= ⟦((1)/(a)),((1)/(a^(2)));0,((1)/(a))⟧", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d2_4_unread() {
    check(&[
        (&[r"f(X)=X^( 3)", r"A= ⟦2,1;0,2⟧"], r"⟦a,1;0,a⟧ ^(3)", false, Same(r"⟦a,1;0,a⟧ ^(3)= ⟦a^(3),3a^(2);0,a^(3)⟧")),
    ]);
}

// D2-5 行列に exp・sin
#[test]
fn d2_5_right() {
    check(&[
        (&[r"A= ⟦2,1;0,2⟧"], r"@at(@diff(x) e^(x),x,2)", false, Latex(r"e^{2}")),
        (&[r"A= ⟦2,1;0,2⟧"], r"e^(A)", false, Latex(r"\begin{pmatrix}e^{2} & e^{2}\\0 & e^{2}\end{pmatrix}")),
        (&[r"A= ⟦2,1;0,2⟧"], r"exp (A)", false, Latex(r"\begin{pmatrix}e^{2} & e^{2}\\0 & e^{2}\end{pmatrix}")),
        (&[r"A= ⟦2,1;0,2⟧"], r"sin (A)", false, Latex(r"\begin{pmatrix}\sin 2 & \cos 2\\0 & \sin 2\end{pmatrix}")),
        (&[r"A= ⟦2,1;0,2⟧"], r"e^(A)= ⟦e^(2),e^(2);0,e^(2)⟧", false, True),
        (&[r"A= ⟦2,1;0,2⟧"], r"e^(A)= ⟦e^(2),e;0,e^(2)⟧", false, False),
        (&[r"A= ⟦2,1;0,2⟧"], r"e^(⟦a,1;0,a⟧)= ⟦e^(a),e^(a);0,e^(a)⟧", false, True),
        (&[r"A= ⟦2,1;0,2⟧"], r"e^(⟦a,1;0,a⟧)= ⟦e^(a),1;0,e^(a)⟧", false, False),
        (&[r"A= ⟦2,1;0,2⟧"], r"@sum(n,0,∞) ((A^(n))/(n!))= ⟦e^(2),e;0,e^(2)⟧", false, False),
    ]);
}

#[test]
fn d2_5_wrong_10() {
    check(&[
        (&[r"A= ⟦2,1;0,2⟧"], r"@sum(n,0,∞) ((A^(n))/(n!))= ⟦e^(2),e^(2);0,e^(2)⟧", false, True),
        (&[r"A= ⟦2,1;0,2⟧"], r"@sum(n,0,∞) ((A^(n))/(n!))=e^(A)", false, True),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d2_5_unread() {
    check(&[
        (&[r"A= ⟦2,1;0,2⟧"], r"exp ⟦a,1;0,a⟧", false, Same(r"exp ⟦a,1;0,a⟧ = ⟦e^(a),e^(a);0,e^(a)⟧")),
    ]);
}

// D2-6 2 階: 3×3 のジョルダン細胞
#[test]
fn d2_6_right() {
    check(&[
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"@at(@diff(x,2) x^(3),x,2)", false, Latex(r"12")),
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"J^( 3)", true, Latex(r"\begin{pmatrix}8 & 12 & 6\\0 & 8 & 12\\0 & 0 & 8\end{pmatrix}")),
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"J^( 3)= ⟦8,12,6;0,8,12;0,0,8⟧", true, True),
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"J^( 3)= ⟦8,12,12;0,8,12;0,0,8⟧", true, False),
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"⟦a,1,0;0,a,1;0,0,a⟧ ^(4)= ⟦a^(4),4a^(3),6a^(2);0,a^(4),4a^(3);0,0,a^(4)⟧", false, True),
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"⟦a,1,0;0,a,1;0,0,a⟧ ^(4)= ⟦a^(4),4a^(3),12a^(2);0,a^(4),4a^(3);0,0,a^(4)⟧", false, False),
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"e^(J)= ⟦e^(2),e^(2),e^(2);0,e^(2),e^(2);0,0,e^(2)⟧", false, False),
    ]);
}

#[test]
fn d2_6_wrong_10() {
    check(&[
        (&[r"J= ⟦2,1,0;0,2,1;0,0,2⟧"], r"e^(J)= ⟦e^(2),e^(2),((e^(2))/(2));0,e^(2),e^(2);0,0,e^(2)⟧", false, True),
    ]);
}

// D2-7 2 階: 3 つ組の演算
#[test]
fn d2_7_right() {
    check(&[
        (&[r"(a,b,c)⊗(p,q,r)=(ap,aq+bp,ar+2bq+cp)"], r"@at(@diff(x,2) x^(2),x,3)", false, Latex(r"2")),
        (&[r"(a,b,c)⊗(p,q,r)=(ap,aq+bp,ar+2bq+cp)"], r"(3,1,0)⊗(3,1,0)", false, Latex(r"\left(9,6,2\right)")),
        (&[r"(a,b,c)⊗(p,q,r)=(ap,aq+bp,ar+2bq+cp)"], r"((2,1,0)⊗(2,1,0))⊗(2,1,0)", false, Latex(r"\left(8,12,12\right)")),
        (&[r"(a,b,c)⊗(p,q,r)=(ap,aq+bp,ar+2bq+cp)"], r"(x,1,0)⊗(x,1,0)=(x^(2),2x,2)", false, True),
        (&[r"(a,b,c)⊗(p,q,r)=(ap,aq+bp,ar+2bq+cp)"], r"(x,1,0)⊗(x,1,0)=(x^(2),2x,1)", false, False),
    ]);
}

// ---------------------------------------------------------------- D3 前向き・後ろ向き

// D3-1 x₁x₂+sin x₁ を前向きに
#[test]
fn d3_1_right() {
    check(&[
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4"], r"v_5", false, Latex(r"10+\sin 2")),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d3_1_unread() {
    check(&[
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4"], r"@diff(x_1) (x_1x_2+ sin x_1)", false, Same(r"@diff(x_1) (x_1x_2+ sin x_1)=x_2+ cos x_1")),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"w_1=1", r"w_2=0", r"w_3=w_1v_2+v_1w_2", r"w_4=w_1 cos v_1", r"w_5=w_3+w_4"], r"w_5", false, Number(4.583853163452858)),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"v_1'=1", r"v_2'=0", r"v_3'= v_1'v_2+v_1 v_2'", r"v_4'= v_1' cos v_1", r"v_5'= v_3'+ v_4'"], r"v_5'", false, Number(4.583853163452858)),
    ]);
}

// D3-2 同じ関数を後ろ向きに
#[test]
fn d3_2_right() {
    check(&[
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"F(x,y)=xy+ sin x"], r"@grad F(2,5)", false, Latex(r"\left(5+\cos 2,2\right)")),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"u_5=1", r"u_4=u_5", r"u_3=u_5", r"u_2=u_3v_1", r"u_1=u_3v_2+u_4 cos v_1"], r"u_1", false, Latex(r"5+\cos 2")),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"u_5=1", r"u_4=u_5", r"u_3=u_5", r"u_2=u_3v_1", r"u_1=u_3v_2+u_4 cos v_1"], r"u_2", false, Latex(r"2")),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"{bar_v5} =1", r"{bar_v4} = {bar_v5}", r"{bar_v3} = {bar_v5}", r"{bar_v2} = {bar_v3} v_1", r"{bar_v1} = {bar_v3} v_2+ {bar_v4} cos v_1"], r"{bar_v1}", false, Latex(r"5+\cos 2")),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"{bar_v5} =1", r"{bar_v4} = {bar_v5}", r"{bar_v3} = {bar_v5}", r"{bar_v2} = {bar_v3} v_1", r"{bar_v1} = {bar_v3} v_2+ {bar_v4} cos v_1"], r"{bar_v2}", false, Latex(r"2")),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"u_5=1", r"u_4=u_5", r"u_3=u_5", r"u_2=u_3v_1", r"u_1=u_3v_2+u_4 cos v_1"], r"5+ cos 2=u_1", false, True),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"u_5=1", r"u_4=u_5", r"u_3=u_5", r"u_2=u_3v_1", r"u_1=u_3v_2+u_4 cos v_1"], r"5- cos 2=u_1", false, False),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"u_5=1", r"u_4=u_5", r"u_3=u_5", r"u_2=u_3v_1", r"u_1=u_3v_2+u_4 cos v_1", r"F(x,y)=xy+ sin x"], r"(u_1,u_2)= @grad F(2,5)", false, True),
        (&[r"p=2", r"q=5", r"v_1=p", r"v_2=q", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"u_5=1", r"u_4=u_5", r"u_3=u_5", r"u_2=u_3v_1", r"u_1=u_3v_2+u_4 cos v_1", r"F(x,y)=xy+ sin x"], r"(u_2,u_1)= @grad F(2,5)", false, False),
    ]);
}

// D3-3 途中の値を関数の行で（文字のまま）
#[test]
fn d3_3_right() {
    check(&[
        (&[r"v_1(x,y)=x", r"v_2(x,y)=y", r"v_3(x,y)=v_1(x,y)v_2(x,y)", r"v_4(x,y)= sin (v_1(x,y))", r"v_5(x,y)=v_3(x,y)+v_4(x,y)"], r"@at(@diff(x) v_3(x,y),x,2,y,5) + @at(@diff(x) v_4(x,y),x,2,y,5)", false, Latex(r"5+\cos 2")),
        (&[r"v_1(x,y)=x", r"v_2(x,y)=y", r"v_3(x,y)=v_1(x,y)v_2(x,y)", r"v_4(x,y)= sin (v_1(x,y))", r"v_5(x,y)=v_3(x,y)+v_4(x,y)"], r"@at(@diff(x) v_5(x,y),x,2,y,5)", false, Latex(r"5+\cos 2")),
        (&[r"v_1(x,y)=x", r"v_2(x,y)=y", r"v_3(x,y)=v_1(x,y)v_2(x,y)", r"v_4(x,y)= sin (v_1(x,y))", r"v_5(x,y)=v_3(x,y)+v_4(x,y)"], r"@lim(h,0) ((v_5(2+h,5)-v_5(2,5))/(h))", false, Latex(r"5+\cos 2")),
        (&[r"v_1(x,y)=x", r"v_2(x,y)=y", r"v_3(x,y)=v_1(x,y)v_2(x,y)", r"v_4(x,y)= sin (v_1(x,y))", r"v_5(x,y)=v_3(x,y)+v_4(x,y)"], r"@diff(x) v_5 =y+ cos x", false, True),
        (&[r"v_1(x,y)=x", r"v_2(x,y)=y", r"v_3(x,y)=v_1(x,y)v_2(x,y)", r"v_4(x,y)= sin (v_1(x,y))", r"v_5(x,y)=v_3(x,y)+v_4(x,y)"], r"@diff(x) v_5 = @diff(x) v_3 + @diff(x) v_4", false, True),
    ]);
}

// D3-4 漸化式で x^8 の微分（x_{n+1}=x_n², d_{n+1}=2x_n d_n）
#[test]
fn d3_4_right() {
    check(&[
        (&[r"x_0=2", r"x_(n+1)=x_(n)^(2)", r"d_0=1", r"d_(n+1)=2x_(n)d_(n)"], r"@at(@diff(s) s^(8),s,2)", false, Latex(r"1024")),
        (&[r"x_0=2", r"x_(n+1)=x_(n)^(2)", r"d_0=1", r"d_(n+1)=2x_(n)d_(n)"], r"x_3", false, Latex(r"256")),
        (&[r"x_0=2", r"x_(n+1)=x_(n)^(2)", r"d_0=1", r"d_(n+1)=2x_(n)d_(n)"], r"d_3", false, Latex(r"1024")),
        (&[r"x_0=2", r"x_(n+1)=x_(n)^(2)", r"d_0=1", r"d_(n+1)=2x_(n)d_(n)"], r"d_3=8*2^(7)", false, True),
        (&[r"x_0=2", r"x_(n+1)=x_(n)^(2)", r"d_0=1", r"d_(n+1)=2x_(n)d_(n)"], r"d_3=8*2^(8)", false, False),
    ]);
}

// D3-5 漸化式（ほかの名前。b_{n+1}=2b_n c_n）
#[test]
fn d3_5_right() {
    check(&[
        (&[r"b_0=3", r"b_(n+1)=b_(n)^(2)", r"c_0=1", r"c_(n+1)=2b_(n)c_(n)"], r"@at(@diff(s) s^(4),s,3)", false, Latex(r"108")),
        (&[r"b_0=3", r"b_(n+1)=b_(n)^(2)", r"c_0=1", r"c_(n+1)=2b_(n)c_(n)"], r"b_2", false, Latex(r"81")),
        (&[r"b_0=3", r"b_(n+1)=b_(n)^(2)", r"c_0=1", r"c_(n+1)=2b_(n)c_(n)"], r"c_2", false, Latex(r"108")),
        (&[r"b_0=3", r"b_(n+1)=b_(n)^(2)", r"c_0=1", r"c_(n+1)=2b_(n)c_(n)"], r"c_2=108", false, True),
        (&[r"b_0=3", r"b_(n+1)=b_(n)^(2)", r"c_0=1", r"c_(n+1)=2b_(n)c_(n)"], r"c_2=54", false, False),
    ]);
}

// D3-6 後ろ向き: e^{xy}·y（文字の名前 a,b,m,n）
#[test]
fn d3_6_right() {
    check(&[
        (&[r"x_1=0", r"x_2=3", r"m=x_1x_2", r"n=e^(m)", r"k=nx_2", r"G(x,y)=ye^(xy)"], r"@grad G(0,3)", false, Latex(r"\left(9,1\right)")),
        (&[r"x_1=0", r"x_2=3", r"m=x_1x_2", r"n=e^(m)", r"k=nx_2"], r"k", false, Latex(r"3")),
        (&[r"x_1=0", r"x_2=3", r"m=x_1x_2", r"n=e^(m)", r"k=nx_2", r"g_5=1", r"g_4=g_5x_2", r"g_3=g_4n", r"g_1=g_3x_2", r"g_2=g_3x_1+g_5n"], r"g_1", false, Latex(r"9")),
        (&[r"x_1=0", r"x_2=3", r"m=x_1x_2", r"n=e^(m)", r"k=nx_2", r"g_5=1", r"g_4=g_5x_2", r"g_3=g_4n", r"g_1=g_3x_2", r"g_2=g_3x_1+g_5n"], r"g_2", false, Latex(r"1")),
        (&[r"x_1=0", r"x_2=3", r"m=x_1x_2", r"n=e^(m)", r"k=nx_2", r"g_5=1", r"g_4=g_5x_2", r"g_3=g_4n", r"g_1=g_3x_2"], r"9=g_1", false, True),
        (&[r"x_1=0", r"x_2=3", r"m=x_1x_2", r"n=e^(m)", r"k=nx_2", r"g_5=1", r"g_4=g_5x_2", r"g_3=g_4n", r"g_1=g_3x_2"], r"3=g_1", false, False),
    ]);
}

// D3-7 折れ目のある層 max(0,x)（微分できない点）
#[test]
fn d3_7_right() {
    check(&[
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"G'(2)", false, Number(12.0)),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"r'(0)", false, Nothing),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"r_(+)'(0)", false, Latex(r"1")),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"r_(-)'(0)", false, Latex(r"0")),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"G'(((1)/(2)))", false, Number(0.0)),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"@lim(h,0) ((G(2+h)-G(2))/(h))", true, Latex(r"12")),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"@lim(h,0) ((r(h)-r(0))/(h))", false, Nothing),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"2r(3)*r'(3)*2", false, Number(12.0)),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"G'(2)=6", false, False),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"r'(0)=0", false, Nothing),
        (&[r"r(x)= max (0,x)", r"G(x)=r(2x-1)^(2)"], r"r'(0)=1", false, Nothing),
    ]);
}

// ---------------------------------------------------------------- E1 フレシェ（行列）

// E1-1 X²（XH+HX）
#[test]
fn e1_1_right() {
    check(&[
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X) @gauss(H)", false, Latex(r"\begin{pmatrix}5 & 7\\8 & 13\end{pmatrix}")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"{D_H} f(X)", false, Latex(r"\begin{pmatrix}5 & 7\\8 & 13\end{pmatrix}")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Latex(r"\begin{pmatrix}5 & 7\\8 & 13\end{pmatrix}")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@at(@diff(t) f(X+tH),t,0)", false, Latex(r"\begin{pmatrix}5 & 7\\8 & 13\end{pmatrix}")),
        (&[r"f(X)=X^( 2)"], r"Df(X) @gauss(H) =XH+HX", false, True),
        (&[r"f(X)=X^( 2)"], r"Df(X) @gauss(H) =2XH", false, False),
        (&[r"f(X)=X^( 2)"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))=XH+HX", false, True),
        (&[r"f(X)=X^( 2)"], r"@lim(H,0) ((@norm(f(X+H)-f(X)-(XH+HX)))/(@norm(H)))=0", false, True),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X) @gauss(H) = @lim(t,0) ((f(X+tH)-f(X))/(t))", false, True),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X) @gauss(H) =2XH", false, False),
    ]);
}

#[test]
fn e1_1_wrong_8() {
    check(&[
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"f'(X) @gauss(H)", false, Same(r"f'(X) @gauss(H) = ⟦5,7;8,13⟧")),
    ]);
}

#[test]
fn e1_1_wrong_1() {
    check(&[
        (&[r"f(X)=X^( 2)"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))=2XH", false, NotTrue),
        (&[r"f(X)=X^( 2)"], r"@lim(H,0) ((@norm(f(X+H)-f(X)-(2XH)))/(@norm(H)))=0", false, NotTrue),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e1_1_unread() {
    check(&[
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X)(H)", false, Same(r"Df(X)(H)= ⟦5,7;8,13⟧")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"df_(X)(H)", false, Same(r"df_(X)(H)= ⟦5,7;8,13⟧")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧"], r"@lim(H,0) ((@norm(f(X+H)-f(X)-(XH+HX)))/(@norm(H)))", false, Number(0.0)),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧"], r"@lim(H,0) ((@norm(f(X+H)-f(X)-(XH+HX)))/(@norm(H)))=0", false, True),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,2;3,4⟧"], r"@lim(H,0) ((@norm(f(X+H)-f(X)-(2XH)))/(@norm(H)))=0", false, NotTrue),
    ]);
}

// E1-2 X^{-1}（−X⁻¹HX⁻¹）
#[test]
fn e1_2_right() {
    check(&[
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X) @gauss(H)", false, Latex(r"\begin{pmatrix}\frac{7}{2} & -\frac{3}{2}\\-\frac{5}{2} & 1\end{pmatrix}")),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"{D_H} f(X)", false, Latex(r"\begin{pmatrix}\frac{7}{2} & -\frac{3}{2}\\-\frac{5}{2} & 1\end{pmatrix}")),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Latex(r"\begin{pmatrix}\frac{7}{2} & -\frac{3}{2}\\-\frac{5}{2} & 1\end{pmatrix}")),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@at(@diff(t) f(X+tH),t,0)", false, Latex(r"\begin{pmatrix}\frac{7}{2} & -\frac{3}{2}\\-\frac{5}{2} & 1\end{pmatrix}")),
        (&[r"f(X)=X^(-1)"], r"Df(X) @gauss(H) =-X^(-1)HX^(-1)", false, True),
        (&[r"f(X)=X^(-1)"], r"Df(X) @gauss(H) =-X^(-2)H", false, False),
        (&[r"f(X)=X^(-1)"], r"Df(X) @gauss(H) =X^(-1)HX^(-1)", false, False),
        (&[r"f(X)=X^(-1)"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))=-X^(-1)HX^(-1)", false, True),
    ]);
}

#[test]
fn e1_2_wrong_8() {
    check(&[
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"f'(X) @gauss(H)", false, Same(r"f'(X) @gauss(H) = ⟦((7)/(2)),-((3)/(2));-((5)/(2)),1⟧")),
    ]);
}

#[test]
fn e1_2_wrong_1() {
    check(&[
        (&[r"f(X)=X^(-1)"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))=-X^(-2)H", false, NotTrue),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e1_2_unread() {
    check(&[
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X)(H)", false, Same(r"Df(X)(H)= ⟦((7)/(2)),-((3)/(2));-((5)/(2)),1⟧")),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"df_(X)(H)", false, Same(r"df_(X)(H)= ⟦((7)/(2)),-((3)/(2));-((5)/(2)),1⟧")),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧"], r"@lim(H,0) ((@norm(f(X+H)-f(X)-(-X^(-1)HX^(-1))))/(@norm(H)))=0", false, True),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;3,4⟧"], r"@lim(H,0) ((@norm(f(X+H)-f(X)-(-X^(-2)H)))/(@norm(H)))=0", false, NotTrue),
    ]);
}

// E1-3 det X
#[test]
fn e1_3_right() {
    check(&[
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X) @gauss(H)", false, Latex(r"-4")),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"{D_H} f(X)", false, Latex(r"-4")),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"D @det (X) @gauss(H)", false, Latex(r"-4")),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Latex(r"-4")),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@at(@diff(t) f(X+tH),t,0)", false, Latex(r"-4")),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@lim(t,0) ((@det (X+tH)- @det X)/(t))", false, Latex(r"-4")),
        (&[r"f(X)= @det X"], r"Df(X) @gauss(H) = @det X @tr (X^(-1)H)", false, True),
        (&[r"f(X)= @det X"], r"Df(X) @gauss(H) = @tr (X^(-1)H)", false, False),
        (&[r"f(X)= @det X"], r"Df(X) @gauss(H) = @det H", false, False),
    ]);
}

#[test]
fn e1_3_wrong_8() {
    check(&[
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"f'(X) @gauss(H)", false, Number(-4.0)),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e1_3_unread() {
    check(&[
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X)(H)", false, Number(-4.0)),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"df_(X)(H)", false, Number(-4.0)),
        (&[r"f(X)= @det X"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))= @det X @tr (X^(-1)H)", false, True),
        (&[r"f(X)= @det X"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))= @det X @tr (XH)", false, NotTrue),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧"], r"@lim(H,0) ((abs(f(X+H)-f(X)- @det X @tr (X^(-1)H)))/(@norm(H)))=0", false, True),
        (&[r"f(X)= @det X", r"X= ⟦1,2;3,4⟧"], r"@lim(H,0) ((abs(f(X+H)-f(X)- @tr (X^(-1)H)))/(@norm(H)))=0", false, NotTrue),
    ]);
}

// E1-4 XᵀX（文字の名前 A, K）
#[test]
fn e1_4_right() {
    check(&[
        (&[r"g(A)=A^(T)A", r"A= ⟦1,2;0,1⟧", r"K= ⟦2,0;1,1⟧"], r"Dg(A) @gauss(K)", false, Latex(r"\begin{pmatrix}4 & 5\\5 & 2\end{pmatrix}")),
        (&[r"g(A)=A^(T)A", r"A= ⟦1,2;0,1⟧", r"K= ⟦2,0;1,1⟧"], r"@lim(s,0) ((g(A+sK)-g(A))/(s))", false, Latex(r"\begin{pmatrix}4 & 5\\5 & 2\end{pmatrix}")),
        (&[r"g(A)=A^(T)A"], r"Dg(A) @gauss(K) =K^(T)A+A^(T)K", false, True),
        (&[r"g(A)=A^(T)A"], r"Dg(A) @gauss(K) =2A^(T)K", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e1_4_unread() {
    check(&[
        (&[r"g(A)=A^(T)A"], r"@lim(s,0) ((g(A+sK)-g(A))/(s))=K^(T)A+A^(T)K", false, True),
        (&[r"g(A)=A^(T)A"], r"@lim(s,0) ((g(A+sK)-g(A))/(s))=2A^(T)K", false, NotTrue),
    ]);
}

// E1-5 3 次の X²・tr X³
#[test]
fn e1_5_right() {
    check(&[
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))", r"X= ⟦1,0,2;0,1,0;1,0,0⟧", r"H= ⟦0,1,0;0,0,1;0,0,0⟧"], r"Df(X) @gauss(H)", false, Latex(r"\begin{pmatrix}0 & 2 & 0\\1 & 0 & 1\\0 & 1 & 0\end{pmatrix}")),
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))", r"X= ⟦1,0,2;0,1,0;1,0,0⟧", r"H= ⟦0,1,0;0,0,1;0,0,0⟧"], r"Dq(X) @gauss(H)", false, Latex(r"0")),
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))", r"X= ⟦1,0,2;0,1,0;1,0,0⟧", r"H= ⟦0,1,0;0,0,1;0,0,0⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Latex(r"\begin{pmatrix}0 & 2 & 0\\1 & 0 & 1\\0 & 1 & 0\end{pmatrix}")),
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))", r"X= ⟦1,0,2;0,1,0;1,0,0⟧", r"H= ⟦0,1,0;0,0,1;0,0,0⟧"], r"@lim(t,0) ((q(X+tH)-q(X))/(t))", false, Latex(r"0")),
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))"], r"Dq(X) @gauss(H) =3 @tr (X^(2)H)", false, True),
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))"], r"Dq(X) @gauss(H) =3 @tr (XH)", false, False),
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))", r"X= ⟦1,0,2;0,1,0;1,0,0⟧", r"H= ⟦0,1,0;0,0,1;0,0,0⟧"], r"Df(X) @gauss(H) =XH+HX", false, True),
        (&[r"f(X)=X^( 2)", r"q(X)= @tr (X^(3))", r"X= ⟦1,0,2;0,1,0;1,0,0⟧", r"H= ⟦0,1,0;0,0,1;0,0,0⟧"], r"Df(X) @gauss(H) =2HX", false, False),
    ]);
}

// E1-6 AXB・XAX（1 次と 2 次）
#[test]
fn e1_6_right() {
    check(&[
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"Df(X) @gauss(H)", false, Latex(r"AHB")),
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"Df(X) @gauss(H) =AHB", false, True),
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"Df(X) @gauss(H) =ABH", false, False),
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"Dg(X) @gauss(H) =HAX+XAH", false, True),
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"Dg(X) @gauss(H) =2XAH", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e1_6_unread() {
    check(&[
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Same(r"@lim(t,0) ((f(X+tH)-f(X))/(t))=AHB")),
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"@lim(t,0) ((g(X+tH)-g(X))/(t))=HAX+XAH", false, True),
        (&[r"f(X)=AXB", r"g(X)=XAX"], r"@lim(t,0) ((g(X+tH)-g(X))/(t))=2XAH", false, NotTrue),
    ]);
}

// E1-7 e^X・ln det X
#[test]
fn e1_7_right() {
    check(&[
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X", r"X= ⟦1,0;0,2⟧", r"H= ⟦0,1;1,0⟧"], r"Df(X) @gauss(H)", false, Latex(r"\begin{pmatrix}0 & e^{2}-e\\e^{2}-e & 0\end{pmatrix}")),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X", r"X= ⟦2,0;0,2⟧", r"H= ⟦1,3;1,4⟧"], r"Dg(X) @gauss(H)", false, Latex(r"\frac{5}{2}")),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X", r"X= ⟦1,0;0,2⟧", r"H= ⟦0,1;1,0⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Latex(r"\begin{pmatrix}0 & e^{2}-e\\e^{2}-e & 0\end{pmatrix}")),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X", r"X= ⟦2,0;0,2⟧", r"H= ⟦1,3;1,4⟧"], r"@lim(t,0) ((g(X+tH)-g(X))/(t))", false, Latex(r"\frac{5}{2}")),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X"], r"Df(X) @gauss(H) =e^(X)H", false, False),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X"], r"Df(X) @gauss(H) = @int(s,0,1)(e^(sX)He^((1-s)X))", false, True),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X"], r"Dg(X) @gauss(H) = @tr (X^(-1)H)", false, True),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X"], r"Dg(X) @gauss(H) = @tr (XH)", false, False),
        (&[r"f(X)=e^(X)", r"g(X)= ln @det X", r"X= ⟦1,0;0,2⟧", r"H= ⟦0,1;1,0⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))=e^(X)H", false, False),
    ]);
}

// E1-8 逆行列の無い X（当てはまらない）
#[test]
fn e1_8_right() {
    check(&[
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;2,4⟧", r"H= ⟦1,0;0,1⟧"], r"Df(X) @gauss(H)", false, Nothing),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;2,4⟧", r"H= ⟦1,0;0,1⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Nothing),
        (&[r"f(X)=X^(-1)", r"X= ⟦1,2;2,4⟧", r"H= ⟦1,0;0,1⟧"], r"Df(X) @gauss(H) =-X^(-1)HX^(-1)", false, Nothing),
    ]);
}

// E1-9 フロベニウスのノルムの 2 乗
#[test]
fn e1_9_right() {
    check(&[
        (&[r"f(X)= @lpnorm(X,F) ^(2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Number(17.999999999330605)),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e1_9_unread() {
    check(&[
        (&[r"f(X)= @lpnorm(X,F) ^(2)", r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"Df(X) @gauss(H)", false, Number(18.0)),
        (&[r"f(X)= @lpnorm(X,F) ^(2)"], r"Df(X) @gauss(H) =2 @tr (X^(T)H)", false, True),
        (&[r"f(X)= @lpnorm(X,F) ^(2)"], r"Df(X) @gauss(H) =2 @tr (XH)", false, NotTrue),
    ]);
}

// E1-10 ベクトルの 2 次形式 xᵀAx
#[test]
fn e1_10_right() {
    check(&[
        (&[r"A= ⟦1,2;0,3⟧", r"f(x,y)=x^(2)+2xy+3y^(2)"], r"Df(1,2) @gauss((3,4))", false, Latex(r"74")),
        (&[r"A= ⟦1,2;0,3⟧", r"f(x,y)=x^(2)+2xy+3y^(2)"], r"@grad f(1,2)", false, Latex(r"\left(6,14\right)")),
        (&[r"A= ⟦1,2;0,3⟧", r"f(x,y)=x^(2)+2xy+3y^(2)"], r"@lim(t,0) ((f(1+3t,2+4t)-f(1,2))/(t))", false, Latex(r"74")),
        (&[r"A= ⟦1,2;0,3⟧", r"f(x,y)=x^(2)+2xy+3y^(2)"], r"(1,2)(A+A^(T)) ⟦3;4⟧", false, Latex(r"74")),
        (&[r"A= ⟦1,2;0,3⟧", r"f(x,y)=x^(2)+2xy+3y^(2)"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-14h-6k))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
    ]);
}

// ---------------------------------------------------------------- E2 汎関数

// E2-1 ∫₀¹u²dx
#[test]
fn e2_1_right() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"DF(u) @gauss(v)", false, Latex(r"\frac{1}{2}")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"{delta} F(u) @gauss(v)", false, Latex(r"\frac{1}{2}")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"(({delta} F)/({delta} u))", false, Latex(r"2u\left(x\right)")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@lim(t,0) ((@int(x,0,1)((u(x)+tv(x))^(2)) - @int(x,0,1)(u(x)^(2)))/(t))", false, Latex(r"\frac{1}{2}")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"@lim(t,0) ((@int(x,0,1)((x^(2)+tx)^(2)) - @int(x,0,1)(x^(4)))/(t))", false, Latex(r"\frac{1}{2}")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"DF(u) @gauss(v) =2 @int(x,0,1)(u(x)v(x))", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"DF(u) @gauss(v) = @int(x,0,1)(u(x)v(x))", false, False),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"{delta} F(u) @gauss(v) =2 @int(x,0,1)(uv)", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"(({delta} F)/({delta} u))=2u", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"(({delta} F)/({delta} u))=u", false, False),
    ]);
}

#[test]
fn e2_1_wrong_9() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"DF(u) @gauss(v) = @lim(t,0) ((F(u+tv)-F(u))/(t))", true, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"DF(u) @gauss(v) = @at(@diff(t) F(u+tv),t,0)", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"{delta} F(u) @gauss(v) = @lim(t,0) ((F(u+tv)-F(u))/(t))", true, True),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e2_1_unread() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"{delta} F(u;v)", false, Number(0.5)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"{delta} F[u;v]", false, Number(0.5)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"dF(u)(v)", false, Number(0.5)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"{delta} F(u,v)", false, Number(0.5)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@lim(t,0) ((F(u+tv)-F(u))/(t))", true, Number(0.5)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@at(@diff(t) F(u+tv),t,0)", false, Number(0.5)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"{delta} F[u;v]=2 @int(x,0,1)(uv)", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"{delta} F[u;v]= @int(x,0,1)(uv)", false, NotTrue),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"@lim(t,0) ((F(u+tv)-F(u))/(t))=2 @int(x,0,1)(u(x)v(x))", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"@lim(t,0) ((F(u+tv)-F(u))/(t))= @int(x,0,1)(u(x)v(x))", false, NotTrue),
    ]);
}

// E2-2 角の括弧で書いた F[u]
#[test]
#[ignore = "未対応: 読めない"]
fn e2_2_unread() {
    check(&[
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)"], r"F[u]", false, Number(0.2)),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"{delta} F[u;v]", false, Number(0.5)),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"{delta} F[u](v)", false, Number(0.5)),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))"], r"(({delta} F)/({delta} u))", false, Same(r"(({delta} F)/({delta} u))=2u(x)")),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"DF[u] @gauss(v)", false, Number(0.5)),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@lim(t,0) ((F[u+tv]-F[u])/(t))", false, Number(0.5)),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@at(@diff(t) F[u+tv],t,0)", false, Number(0.5)),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))"], r"(({delta} F)/({delta} u))=2u", false, True),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))"], r"(({delta} F)/({delta} u))=u", false, NotTrue),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))"], r"{delta} F[u;v]=2 @int(x,0,1)(uv)", false, True),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))"], r"{delta} F[u;v]= @int(x,0,1)(uv)", false, NotTrue),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))"], r"@lim(t,0) ((F[u+tv]-F[u])/(t))=2 @int(x,0,1)(uv)", false, True),
        (&[r"F[u]= @int(x,0,1)(u(x)^(2))"], r"@lim(t,0) ((F[u+tv]-F[u])/(t))= @int(x,0,1)(uv)", false, NotTrue),
    ]);
}

// E2-3 ∫₀¹u′²dx（端の項）
#[test]
fn e2_3_right() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"DF(u) @gauss(v)", false, Latex(r"2")),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"(({delta} F)/({delta} u))", false, Latex(r"-2u''\left(x\right)")),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"DF(u) @gauss(v) =2 @int(x,0,1)(u'(x)v'(x))", false, True),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"DF(u) @gauss(v) =2u'(1)v(1)-2u'(0)v(0)-2 @int(x,0,1)(u''(x)v(x))", false, True),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"DF(u) @gauss(v) =-2 @int(x,0,1)(u''(x)v(x))", false, False),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"(({delta} F)/({delta} u))=-2u''", false, True),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"(({delta} F)/({delta} u))=2u''", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e2_3_unread() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@lim(t,0) ((F(u+tv)-F(u))/(t))", true, Number(2.0)),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@at(@diff(t) F(u+tv),t,0)", false, Number(2.0)),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"@lim(t,0) ((F(u+tv)-F(u))/(t))=2 @int(x,0,1)(u'(x)v'(x))", false, True),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))"], r"@lim(t,0) ((F(u+tv)-F(u))/(t))=-2 @int(x,0,1)(u''(x)v(x))", false, NotTrue),
    ]);
}

// E2-4 ∫₀^π(y′²−y²)dt（文字の名前 K, y, t）
#[test]
fn e2_4_right() {
    check(&[
        (&[r"K(y)= @int(t,0,pi)((y'(t)^(2)-y(t)^(2)))"], r"(({delta} K)/({delta} y))", false, Latex(r"-2y\left(x\right)-2y''\left(x\right)")),
        (&[r"K(y)= @int(t,0,pi)((y'(t)^(2)-y(t)^(2)))"], r"(({delta} K)/({delta} y))=-2y''-2y", false, True),
        (&[r"K(y)= @int(t,0,pi)((y'(t)^(2)-y(t)^(2)))"], r"(({delta} K)/({delta} y))=2y''-2y", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e2_4_unread() {
    check(&[
        (&[r"K(y)= @int(t,0,pi)((y'(t)^(2)-y(t)^(2)))", r"y(t)= sin t", r"w(t)=t( pi -t)"], r"DK(y) @gauss(w)", false, Number(0.0)),
        (&[r"K(y)= @int(t,0,pi)((y'(t)^(2)-y(t)^(2)))", r"y(t)= sin t", r"w(t)=t( pi -t)"], r"@lim(s,0) ((K(y+sw)-K(y))/(s))", true, Number(0.0)),
        (&[r"K(y)= @int(t,0,pi)((y'(t)^(2)-y(t)^(2)))", r"y(t)= sin t"], r"(({delta} K)/({delta} y))=0", false, True),
        (&[r"K(y)= @int(t,0,pi)((y'(t)^(2)-y(t)^(2)))", r"y(t)=t^(2)"], r"(({delta} K)/({delta} y))=0", false, NotTrue),
    ]);
}

// E2-5 曲線の長さ ∫√(1+u′²)dx
#[test]
fn e2_5_right() {
    check(&[
        (&[r"S(u)= @int(x,0,1)(sqrt(1+u'(x)^(2)))", r"u(x)=x", r"v(x)=x"], r"DS(u) @gauss(v)", false, Latex(r"\frac{\sqrt{2}}{2}")),
        (&[r"S(u)= @int(x,0,1)(sqrt(1+u'(x)^(2)))", r"u(x)=2x+1"], r"(({delta} S)/({delta} u))=0", false, True),
        (&[r"S(u)= @int(x,0,1)(sqrt(1+u'(x)^(2)))", r"u(x)=x^(2)"], r"(({delta} S)/({delta} u))=0", false, False),
        (&[r"S(u)= @int(x,0,1)(sqrt(1+u'(x)^(2)))"], r"DS(u) @gauss(v) = @int(x,0,1)(((u'(x)v'(x))/(sqrt(1+u'(x)^(2)))))", false, True),
        (&[r"S(u)= @int(x,0,1)(sqrt(1+u'(x)^(2)))"], r"DS(u) @gauss(v) = @int(x,0,1)(((v'(x))/(sqrt(1+u'(x)^(2)))))", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e2_5_unread() {
    check(&[
        (&[r"S(u)= @int(x,0,1)(sqrt(1+u'(x)^(2)))", r"u(x)=x", r"v(x)=x"], r"@lim(t,0) ((S(u+tv)-S(u))/(t))", true, Number(0.7071067811865476)),
    ]);
}

// E2-6 ∫₀¹x e^{u}dx
#[test]
fn e2_6_right() {
    check(&[
        (&[r"E(u)= @int(x,0,1)(xe^(u(x)))", r"u(x)=0", r"v(x)=x"], r"DE(u) @gauss(v)", false, Latex(r"\frac{1}{3}")),
        (&[r"E(u)= @int(x,0,1)(xe^(u(x)))"], r"(({delta} E)/({delta} u))", false, Latex(r"xe^{u\left(x\right)}")),
        (&[r"E(u)= @int(x,0,1)(xe^(u(x)))"], r"(({delta} E)/({delta} u))=xe^(u)", false, True),
        (&[r"E(u)= @int(x,0,1)(xe^(u(x)))"], r"(({delta} E)/({delta} u))=e^(u)", false, False),
        (&[r"E(u)= @int(x,0,1)(xe^(u(x)))"], r"DE(u) @gauss(v) = @int(x,0,1)(xe^(u(x))v(x))", false, True),
        (&[r"E(u)= @int(x,0,1)(xe^(u(x)))"], r"DE(u) @gauss(v) = @int(x,0,1)(xv(x))", false, False),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e2_6_unread() {
    check(&[
        (&[r"E(u)= @int(x,0,1)(xe^(u(x)))", r"u(x)=0", r"v(x)=x"], r"@lim(t,0) ((E(u+tv)-E(u))/(t))", true, Number(0.3333333333333333)),
    ]);
}

// E2-7 積分でない汎関数 u(1)²
#[test]
#[ignore = "未対応: 読めない"]
fn e2_7_unread() {
    check(&[
        (&[r"P(u)=u(1)^(2)", r"u(x)=x+2", r"v(x)=x^(2)"], r"DP(u) @gauss(v)", false, Number(6.0)),
        (&[r"P(u)=u(1)^(2)", r"u(x)=x+2", r"v(x)=x^(2)"], r"@lim(t,0) ((P(u+tv)-P(u))/(t))", true, Number(6.0)),
        (&[r"P(u)=u(1)^(2)"], r"DP(u) @gauss(v) =2u(1)v(1)", false, True),
        (&[r"P(u)=u(1)^(2)"], r"DP(u) @gauss(v) =u(1)v(1)", false, NotTrue),
    ]);
}

// E2-8 ∫|u|dx の u=0（ガトー微分が無い）
#[test]
#[ignore = "未対応: 読めない"]
fn e2_8_unread() {
    check(&[
        (&[r"N(u)= @int(x,0,1)(abs(u(x)))", r"u(x)=0", r"v(x)=x"], r"DN(u) @gauss(v)", false, Nothing),
        (&[r"N(u)= @int(x,0,1)(abs(u(x)))", r"u(x)=0", r"v(x)=x"], r"@lim(t,0) ((N(u+tv)-N(u))/(t))", true, Nothing),
        (&[r"N(u)= @int(x,0,1)(abs(u(x)))", r"u(x)=0", r"v(x)=x"], r"@lim(t,0,1) ((N(u+tv)-N(u))/(t))", true, Number(0.5)),
        (&[r"N(u)= @int(x,0,1)(abs(u(x)))", r"u(x)=0", r"v(x)=x"], r"DN(u) @gauss(v) =0", false, NotTrue),
        (&[r"N(u)= @int(x,0,1)(abs(u(x)))", r"u(x)=0", r"v(x)=x"], r"DN(u) @gauss(v) =((1)/(2))", false, NotTrue),
    ]);
}

// E2-9 フレシェの定義（ノルムで割る極限）
#[test]
fn e2_9_right() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=1", r"v(x)=x^(2)"], r"DF(u) @gauss(v)", false, Latex(r"\frac{2}{3}")),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e2_9_unread() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x"], r"@lim(t,0) ((abs(F(u+tv)-F(u)-2 @int(x,0,1)(u(x)tv(x)) ))/(abs(t)))", false, Number(0.0)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"@lim(v,0) ((abs(F(u+v)-F(u)-2 @int(x,0,1)(u(x)v(x)) ))/(@norm(v)))=0", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"@lim(v,0) ((abs(F(u+v)-F(u)- @int(x,0,1)(u(x)v(x)) ))/(@norm(v)))=0", false, NotTrue),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"F(u+v)-F(u)-2 @int(x,0,1)(u(x)v(x)) = @int(x,0,1)(v(x)^(2))", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))"], r"F(u+v)-F(u)-2 @int(x,0,1)(u(x)v(x)) =0", false, NotTrue),
    ]);
}

// ---------------------------------------------------------------- E3 ガトーとフレシェの違い

// E3-1 x³y/(x⁶+y²)
#[test]
fn e3_1_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((2,-3)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"Df(0,0) @gauss((1,1))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"df_((0,0))((1,1))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(x,0) f(x,x^(3))", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(x,0,1) ((abs(f(x,x^(3))))/(sqrt(x^(2)+x^(6))))", false, Number(f64::INFINITY)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(x,0) f(x,x^(3))=((1)/(2))", false, True),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(x,0) f(x,x^(3))=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=0", false, True),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0) =0", false, True),
    ]);
}

// E3-2 x²y/(x²+y²)（向きについて 1 次でない）
#[test]
fn e3_2_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@ddir((1,1)) f,x,0,y,0)", false, Number(0.35355339059327373)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((0,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"df_((0,0))((1,1))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Same(r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=((a^(2)b)/(a^(2)+b^(2)))")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0) = @at(@dirv((1,0)) f,x,0,y,0) + @at(@dirv((0,1)) f,x,0,y,0)", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, True),
    ]);
}

// E3-3 xy²/(x²+y⁴)（y²=x の上で 1/2）
#[test]
fn e3_3_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,2)) f,x,0,y,0)", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@ddir((1,2)) f,x,0,y,0)", false, Number(1.7888543819998317)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((0,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(t,2t)-f(0,0))/(t))", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(y,0) f(y^(2),y)", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(y,0) f(y^(2),y)=((1)/(2))", false, True),
    ]);
}

// E3-4 y=x² の上だけ x、ほかは 0（分母の無い例）
#[test]
fn e3_4_right() {
    check(&[
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@lim(t,0) ((f(t,t^(2))-f(0,0))/(t))", false, Latex(r"1")),
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@lim(t,0) ((f(t,t^(2))-f(0,0))/(t))=1", false, True),
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"@lim(t,0) ((f(t,t^(2))-f(0,0))/(t))=0", false, False),
    ]);
}

#[test]
fn e3_4_unread() {
    check(&[
        (&[r"f(x,y)= @cases(x, (y=x^(2)); 0, (y≠x^(2)))"], r"df_((0,0))((1,1))", false, Nothing),
    ]);
}

// E3-5 フレシェ微分もある例 x²y²/(x²+y²)
#[test]
fn e3_5_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"df_((0,0))((1,1))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, True),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)-h))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
    ]);
}

// E3-6 3 変数 xyz/(x²+y²+z²) の原点
#[test]
fn e3_6_unread() {
    check(&[
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"@at(@dirv((1,1,1)) f,x,0,y,0,z,0)", false, Number(0.3333333333333333)),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"@at(@ddir((1,1,1)) f,x,0,y,0,z,0)", false, Number(0.19245008972987526)),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"f_(x)(0,0,0)", false, Number(0.0)),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"df_((0,0,0))((1,1,1))", false, Nothing),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"@lim(t,0) ((f(t,t,t)-f(0,0,0))/(t))", false, Number(0.3333333333333333)),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"@mlim((h,k,l),(0,0,0)) ((abs(f(h,k,l)))/(sqrt(h^(2)+k^(2)+l^(2))))", false, Nothing),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"@mlim((h,k,l),(0,0,0)) ((abs(f(h,k,l)))/(sqrt(h^(2)+k^(2)+l^(2))))=0", false, NotTrue),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), ((x,y,z)≠(0,0,0)); 0, ((x,y,z)=(0,0,0)))"], r"@at(@dirv((1,1,1)) f,x,0,y,0,z,0) =0", false, NotTrue),
    ]);
}

// E3-7 文字の名前 g(s,t)=s³t/(s⁶+t²)（E3-1 の名前を替えたもの）
#[test]
fn e3_7_unread() {
    check(&[
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), ((s,t)≠(0,0)); 0, ((s,t)=(0,0)))"], r"@at(@dirv((1,1)) g,x,0,y,0)", false, Number(0.0)),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), ((s,t)≠(0,0)); 0, ((s,t)=(0,0)))"], r"dg_((0,0))((1,1))", false, Nothing),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), ((s,t)≠(0,0)); 0, ((s,t)=(0,0)))"], r"@lim(r,0) ((g(r,2r)-g(0,0))/(r))", false, Number(0.0)),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), ((s,t)≠(0,0)); 0, ((s,t)=(0,0)))"], r"@lim(s,0) g(s,s^(3))", false, Number(0.5)),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), ((s,t)≠(0,0)); 0, ((s,t)=(0,0)))"], r"@mlim((s,t),(0,0)) ((abs(g(s,t)))/(sqrt(s^(2)+t^(2))))=0", false, NotTrue),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), ((s,t)≠(0,0)); 0, ((s,t)=(0,0)))"], r"@lim(s,0) g(s,s^(3))=((1)/(2))", false, True),
    ]);
}

// ---------------------------------------------------------------- A1 片側微分

// A1-14 とがった点・切れ目の f′(a)（値の無い点を、ほかの形で）
#[test]
fn a1_14_right() {
    check(&[
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"f'(0)", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"g'(0)", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"r'(1)", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"s'(1)", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"f_(-)'(2 pi )", false, Latex(r"-1")),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"g_(-)'(0)", false, Latex(r"-1")),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"@lim(h,0) ((f( pi +h)-f( pi ))/(h))", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"@lim(h,0) ((g(h)-g(0))/(h))", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"@lim(h,0) ((q(((pi)/(2))+h)-q(((pi)/(2))))/(h))", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"@lim(h,0) ((p( pi +h)-p( pi ))/(h))", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"f'( pi )=1", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"p'( pi )=0", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"q'(((pi)/(2)))=1", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"g'(0)=1", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"r'(1)=2", false, Nothing),
    ]);
}

#[test]
fn a1_14_wrong_3() {
    check(&[
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"f'( pi )", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"f'(2 pi )", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"p'( pi )", false, Nothing),
        (&[r"f(x)= abs( sin x)", r"g(x)= abs(e^(x)-1)", r"p(x)= max ( sin x,0)", r"q(x)= abs( cos x)", r"r(x)= abs(x^(3)-x)", r"s(x)= abs( ln x)"], r"q'(((pi)/(2)))", false, Nothing),
    ]);
}

// A1-15 1 点で決め直した関数の f′(0)
#[test]
fn a1_15_right() {
    check(&[
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"f'(0)", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"p'(0)", false, Number(0.0)),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"p''(0)", false, Number(-0.3333333332968886)),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"r'(0)", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@lim(h,0) ((f(h)-f(0))/(h))", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@lim(h,0) ((q(h)-q(0))/(h))", false, Latex(r"0")),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@lim(h,0) ((r(h)-r(0))/(h))", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"@lim(h,0) ((s(h)-s(0))/(h))", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"f'(0)=0", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"g'(0)=0", false, False),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"p''(0)=0", false, False),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"r'(0)=1", false, Nothing),
    ]);
}

#[test]
fn a1_15_wrong_2() {
    check(&[
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"g'(0)", false, Number(0.5)),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"q'(0)", false, Number(0.0)),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"s'(0)", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"q''(0)", false, Nothing),
        (&[r"f(x)= @cases(x^(2), (x≠0); 1, (x=0))", r"g(x)= @cases(((1- cos x)/(x)), (x≠0); 0, (x=0))", r"p(x)= @cases(((sin x)/(x)), (x≠0); 1, (x=0))", r"q(x)= @cases(x^(2) sin ((1)/(x)), (x≠0); 0, (x=0))", r"r(x)= @cases(x+1, (x>=0); x, (x<0))", r"s(x)= @cases(x sin ((1)/(x)), (x≠0); 0, (x=0))"], r"g'(0)=((1)/(2))", false, True),
    ]);
}

// ---------------------------------------------------------------- A2 偏微分

// A2-14 原点だけ決め直した関数の偏微分（0 でない値）
#[test]
fn a2_14_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((f(h,0)-f(0,0))/(h))", false, Latex(r"1")),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((g(0,h)-g(0,0))/(h))", false, Latex(r"-2")),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((p(h,0)-p(0,0))/(h))", false, Nothing),
    ]);
}

#[test]
fn a2_14_wrong_2() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@argat(@diff(x)  g,0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@argat(@diff(y)  g,0,0)", false, Number(-2.0)),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@at(@pdiff(1) f,x,0,y,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"p_(x)(0,0)", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@grad g(0,0)", false, Latex(r"\left(1,-2\right)")),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)=1", false, True),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"g_(y)(0,0)=-2", false, True),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"g(x,y)= @cases(((x^(3)-2y^(3))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"p(x,y)= @cases(x+y, (x^(2)+y^(2)≠0); 1, (x^(2)+y^(2)=0))"], r"@grad g(0,0)=(1,-2)", false, True),
    ]);
}

// A2-15 順序で違う 2 階（別の例 x³y/(x²+y²)。f_xy=0・f_yx=1）
#[test]
fn a2_15_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(k,0) ((f_(x)(0,k)-f_(x)(0,0))/(k))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((f_(y)(h,0)-f_(y)(0,0))/(h))", false, Number(1.0)),
    ]);
}

#[test]
fn a2_15_wrong_2() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(yx)(0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@argat(@diff(x) @diff(y)  f,0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xx)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)=f_(yx)(0,0)", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(yx)(0,0)=1", false, True),
    ]);
}

// A2-16 x が 1 番目でない引数（座標の文字 x,y,z を並べ替えた関数）
#[test]
fn a2_16_right() {
    check(&[
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"@at(@diff(x) f,t,1,x,5)", false, Latex(r"10")),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"@at(@pdiff(2) f,x,1,y,5)", false, Number(10.0)),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"@lim(h,0) ((f(1,5+h)-f(1,5))/(h))", false, Latex(r"10")),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"@lim(h,0) ((g(2,0,3+h)-g(2,0,3))/(h))", false, Latex(r"12")),
    ]);
}

#[test]
fn a2_16_wrong_4() {
    check(&[
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"f_(x)(1,5)", false, Number(10.0)),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"@argat(@diff(x)  f,1,5)", false, Number(10.0)),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"g_(x)(2,0,3)", false, Number(12.0)),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"k_(x)(1,1)", false, Number(3.0)),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"f_(x)(1,5)=10", false, True),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"f_(x)(1,5)=25", false, NotTrue),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"f_(x)(1,5)= @lim(h,0) ((f(1,5+h)-f(1,5))/(h))", false, True),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"k_(x)(1,1)=3", false, True),
        (&[r"f(t,x)=tx^(2)", r"g(y,z,x)=x^(2)y", r"k(u,x)=u+3x"], r"k_(x)(1,1)=1", false, NotTrue),
    ]);
}

// ---------------------------------------------------------------- B 全微分

// B-12 合成（関数の名前を x(t), y(t) でなく p, q に）
#[test]
fn b_12_right() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"p(t)= cos t", r"q(t)= sin t"], r"@at(@diff(t) f(p(t),q(t)),t,0)", false, Latex(r"1")),
        (&[r"f(x,y)=x^(2)y", r"p(t)= cos t", r"q(t)= sin t"], r"f_(x)(p(0),q(0))p'(0)+f_(y)(p(0),q(0))q'(0)", false, Number(1.0)),
        (&[r"f(x,y)=x^(2)y", r"p(t)= cos t", r"q(t)= sin t"], r"@lim(h,0) ((f(p(h),q(h))-f(p(0),q(0)))/(h))", false, Latex(r"1")),
        (&[r"f(x,y)=x^(2)y", r"p(t)= cos t", r"q(t)= sin t"], r"@diff(t) f(p(t),q(t))= cos ^(3)t-2 cos t sin ^(2)t", false, True),
    ]);
}

#[test]
fn b_12_unread() {
    check(&[
        (&[r"f(x,y)=x^(2)y", r"p(t)= cos t", r"q(t)= sin t"], r"@diff(t) f(p(t),q(t))= cos ^(3)t", false, NotTrue),
        (&[r"f(x,y)=x^(2)y", r"p(t)= cos t", r"q(t)= sin t"], r"@diff(t) f(p(t),q(t))=f_(x)(p(t),q(t))p'(t)+f_(y)(p(t),q(t))q'(t)", false, True),
        (&[r"f(x,y)=x^(2)y", r"p(t)= cos t", r"q(t)= sin t"], r"@diff(t) f(p(t),q(t))=f_(x)(p(t),q(t))p'(t)", false, NotTrue),
    ]);
}

// B-13 合成（いちばん短い形 x(t)=t³）
#[test]
fn b_13_right() {
    check(&[
        (&[r"x(t)=t^(3)"], r"x'(1)", false, Latex(r"3")),
        (&[r"x(t)=t^(3)"], r"@lim(h,0) ((x(1+h)^(2)-x(1)^(2))/(h))", false, Latex(r"6")),
        (&[r"x(t)=t^(3)"], r"@diff( t) x(t)^(2)=2t^(3)", false, False),
        (&[r"x(t)=t^(3)"], r"@diff( t) x(t)=t^(2)", false, False),
        (&[r"x(t)=t^(3)"], r"x'=3t^(2)", true, Says("この方程式の解です")),
        (&[r"x(t)=t^(3)"], r"x'(t)=3t^(2)", false, True),
    ]);
}

#[test]
fn b_13_wrong_6() {
    check(&[
        (&[r"x(t)=t^(3)"], r"@diff( t) x(t)^(2)=6t^(5)", false, True),
        (&[r"x(t)=t^(3)"], r"@diff( t) x(t)=3t^(2)", false, True),
    ]);
}

// ---------------------------------------------------------------- C 方向微分

// C-11 スライダーの向き (a,b)、a=2・b=3
#[test]
fn c_11_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=3"], r"@at(@dirv((a,b)) f,x,0,y,0)", false, Number(1.3333333333333335)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=3"], r"@at(@ddir((a,b)) f,x,0,y,0)", false, Number(0.36980013081681945)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=3"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Latex(r"\frac{4}{3}")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=3"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=((a^(2))/(b))", false, True),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=3"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=((b^(2))/(a))", false, False),
    ]);
}

// ---------------------------------------------------------------- D1 二重数

// D1-9 環の行 D=ℝ[ε]/(ε²) で、e^ε・√・cos・ln と積
#[test]
fn d1_9_right() {
    check(&[
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )^(3) in D", false, Says(r"値 [12ε + 8]")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )(3- {varepsilon} ) in D", false, Says(r"値 [ε + 6]")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"@lim(h,0) (((2+h)(3-h)-6)/(h))", false, Latex(r"1")),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"e^({varepsilon})=1+ {varepsilon} in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"e^({varepsilon})=1+2 {varepsilon} in D", false, False),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"sqrt(4+ {varepsilon})=2+(({varepsilon})/(4)) in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"sqrt(4+ {varepsilon})=2+(({varepsilon})/(2)) in D", false, False),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"cos {varepsilon} =1 in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"cos {varepsilon} =1+ {varepsilon} in D", false, False),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"ln (1+ {varepsilon} )= {varepsilon} in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"ln (1+ {varepsilon} )=0 in D", false, False),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )(3- {varepsilon} )=6+ {varepsilon} in D", false, True),
        (&[r"D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"], r"(2+ {varepsilon} )(3- {varepsilon} )=6- {varepsilon} in D", false, False),
    ]);
}

// D1-10 ε²=0 の行での根号と対数（短い再現）
#[test]
fn d1_10_right() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"(1+ {varepsilon} )^(2)", false, Latex(r"1+2\,\varepsilon")),
        (&[r"{varepsilon} ^(2)=0"], r"@lim(h,0) ((sqrt(1+h)-1)/(h))", false, Latex(r"\frac{1}{2}")),
        (&[r"{varepsilon} ^(2)=0"], r"sqrt(1+ {varepsilon})=1+ {varepsilon}", false, False),
        (&[r"{varepsilon} ^(2)=0"], r"e^(2 {varepsilon})=1+2 {varepsilon}", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"(1+ {varepsilon} )^(2)=1+2 {varepsilon}", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"(1+ {varepsilon} )^(2)=1", false, False),
    ]);
}

#[test]
fn d1_10_wrong_11() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"sqrt(1+ {varepsilon})=1+(({varepsilon})/(2))", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"ln (1+ {varepsilon} )= {varepsilon}", false, True),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn d1_10_unread() {
    check(&[
        (&[r"{varepsilon} ^(2)=0"], r"sqrt(1+ {varepsilon})=1", false, NotTrue),
        (&[r"{varepsilon} ^(2)=0"], r"sin {varepsilon} = {varepsilon}", false, True),
        (&[r"{varepsilon} ^(2)=0"], r"sin {varepsilon} =0", false, NotTrue),
    ]);
}

// ---------------------------------------------------------------- D2 自分で作る（組・行列）

// D2-8 3 次のべき零行列の e^N（短い再現）
#[test]
fn d2_8_right() {
    check(&[
        (&[r"N= ⟦0,1,0;0,0,1;0,0,0⟧"], r"@at(@diff(x,2) e^(x),x,0)", false, Latex(r"1")),
        (&[r"N= ⟦0,1,0;0,0,1;0,0,0⟧"], r"e^(N)", false, Latex(r"\begin{pmatrix}1 & 1 & \frac{1}{2}\\0 & 1 & 1\\0 & 0 & 1\end{pmatrix}")),
        (&[r"N= ⟦0,1,0;0,0,1;0,0,0⟧"], r"I+N+((N^(2))/(2))", false, Latex(r"\begin{pmatrix}1 & 1 & \frac{1}{2}\\0 & 1 & 1\\0 & 0 & 1\end{pmatrix}")),
        (&[r"N= ⟦0,1,0;0,0,1;0,0,0⟧"], r"e^(N)= ⟦1,1,((1)/(2));0,1,1;0,0,1⟧", false, True),
        (&[r"N= ⟦0,1,0;0,0,1;0,0,0⟧"], r"e^(N)=I+N+((N^(2))/(2))", false, True),
        (&[r"N= ⟦0,1,0;0,0,1;0,0,0⟧"], r"e^(N)=I+N", false, False),
    ]);
}

// ---------------------------------------------------------------- D3 前向き・後ろ向き

// D3-8 前向き（微分の名前を m₁…m₅ に）
#[test]
fn d3_8_right() {
    check(&[
        (&[r"v_1=2", r"v_2=5", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"m_1=1", r"m_2=0", r"m_3=m_1v_2+v_1m_2", r"m_4=m_1 cos v_1", r"m_5=m_3+m_4", r"F(x,y)=xy+ sin x"], r"F_(x)(2,5)", false, Number(4.583853163452858)),
        (&[r"v_1=2", r"v_2=5", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"m_1=1", r"m_2=0", r"m_3=m_1v_2+v_1m_2", r"m_4=m_1 cos v_1", r"m_5=m_3+m_4", r"F(x,y)=xy+ sin x"], r"@argat(@diff(x)  F,2,5)", false, Latex(r"5+\cos 2")),
        (&[r"v_1=2", r"v_2=5", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"m_1=1", r"m_2=0", r"m_3=m_1v_2+v_1m_2", r"m_4=m_1 cos v_1", r"m_5=m_3+m_4", r"F(x,y)=xy+ sin x"], r"m_5", false, Latex(r"5+\cos 2")),
        (&[r"v_1=2", r"v_2=5", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"m_1=1", r"m_2=0", r"m_3=m_1v_2+v_1m_2", r"m_4=m_1 cos v_1", r"m_5=m_3+m_4", r"F(x,y)=xy+ sin x"], r"@argat(@diff(x)  F,2,5)=m_5", true, True),
        (&[r"v_1=2", r"v_2=5", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"m_1=1", r"m_2=0", r"m_3=m_1v_2+v_1m_2", r"m_4=m_1 cos v_1", r"m_5=m_3+m_4", r"F(x,y)=xy+ sin x"], r"@argat(@diff(y)  F,2,5)=m_5", true, False),
        (&[r"v_1=2", r"v_2=5", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"m_1=1", r"m_2=0", r"m_3=m_1v_2+v_1m_2", r"m_4=m_1 cos v_1", r"m_5=m_3+m_4", r"F(x,y)=xy+ sin x"], r"5+ cos 2=m_5", false, True),
        (&[r"v_1=2", r"v_2=5", r"v_3=v_1v_2", r"v_4= sin v_1", r"v_5=v_3+v_4", r"m_1=1", r"m_2=0", r"m_3=m_1v_2+v_1m_2", r"m_4=m_1 cos v_1", r"m_5=m_3+m_4", r"F(x,y)=xy+ sin x"], r"5- cos 2=m_5", false, False),
    ]);
}

// D3-9 式で決めた数の組と、同じ値の組（短い再現）
#[test]
fn d3_9_right() {
    check(&[
        (&[r"a= sqrt(2)", r"b=1"], r"@at(@diff(x) ((x^(2))/(2)),x,sqrt(2))", false, Latex(r"\sqrt{2}")),
        (&[r"a= sqrt(2)", r"b=1"], r"a", false, Latex(r"\sqrt{2}")),
        (&[r"a= sqrt(2)", r"b=1"], r"(a,b)=( sqrt(2),1)", false, True),
        (&[r"a= sqrt(2)", r"b=1"], r"(a,b)=( sqrt(2),2)", false, False),
        (&[r"a= sqrt(2)", r"b=1"], r"(a,1)=( sqrt(2),1)", false, True),
        (&[r"a= sqrt(2)", r"b=1"], r"(b,a)=(1, sqrt(2))", false, True),
    ]);
}

// ---------------------------------------------------------------- E1 フレシェ（行列）

// E1-11 決めていない X, H の定義の極限（ほかの式・名前で）
#[test]
fn e1_11_right() {
    check(&[
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"Dg(P) @gauss(Q)", false, Latex(r"PQ+QP")),
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))=X^(2)H+XHX+HX^(2)", false, True),
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"@lim(t,0) ((g(P+tQ)-g(P))/(t))=PQ+QP", false, True),
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"@lim(t,0) (((X+tH)^(2)-X^(2))/(t))=XH+HX", false, True),
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"(X+H)^(2)=X^(2)+XH+HX+H^(2)", false, True),
    ]);
}

#[test]
fn e1_11_wrong_1() {
    check(&[
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))=3X^(2)H", false, NotTrue),
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"@lim(t,0) ((g(P+tQ)-g(P))/(t))=2PQ", false, NotTrue),
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"@lim(t,0) (((X+tH)^(2)-X^(2))/(t))=2XH", false, NotTrue),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e1_11_unread() {
    check(&[
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"@lim(t,0) (((X+tH)^(2)-X^(2))/(t))", false, Same(r"@lim(t,0) (((X+tH)^(2)-X^(2))/(t))=XH+HX")),
        (&[r"f(X)=X^( 3)", r"g(P)=P^( 2)", r"k(X)=XAX"], r"Df(X) @gauss(H) = @lim(t,0) ((f(X+tH)-f(X))/(t))", false, True),
    ]);
}

// E1-12 フレシェの定義を成分で（4 変数の極限）
#[test]
fn e1_12_right() {
    check(&[
        (&[r"X= ⟦1,2;3,4⟧", r"H= ⟦0,1;1,1⟧"], r"D(Y↦Y^(2))(X) @gauss(H)", false, Latex(r"\begin{pmatrix}5 & 7\\8 & 13\end{pmatrix}")),
    ]);
}

// E1-13 f'(X)[H]・f'(a)[h] の [ ]（短い再現）
#[test]
fn e1_13_right() {
    check(&[
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"Df(X) @gauss(H)", false, Latex(r"\begin{pmatrix}0 & 6\\0 & 0\end{pmatrix}")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"g'(2) @gauss(5)", false, Latex(r"60")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"Dg(2) @gauss(5)", false, Latex(r"60")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"@lim(t,0) ((f(X+tH)-f(X))/(t))", false, Latex(r"\begin{pmatrix}0 & 6\\0 & 0\end{pmatrix}")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"@lim(t,0) ((g(2+5t)-g(2))/(t))", false, Latex(r"60")),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"f'(X) @gauss(H) =Df(X) @gauss(H)", false, True),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"f'(X) @gauss(H) =H", false, False),
    ]);
}

#[test]
fn e1_13_wrong_8() {
    check(&[
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"g'(2) @gauss(((1)/(2)))", false, Number(6.0)),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"g'(2) @gauss(((1)/(2))) =6", false, True),
        (&[r"f(X)=X^( 2)", r"X= ⟦1,0;0,1⟧", r"H= ⟦0,3;0,0⟧", r"g(x)=x^(3)"], r"g'(2) @gauss(((1)/(2))) =0", false, NotTrue),
    ]);
}

// ---------------------------------------------------------------- E2 汎関数

// E2-10 定義の極限を、t を引数にした関数で書く
#[test]
fn e2_10_right() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"DF(u) @gauss(v)", false, Latex(r"\frac{1}{2}")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"g'(0)", false, Number(0.5)),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"@lim(t,0) ((g(t)-g(0))/(t))", false, Latex(r"\frac{1}{2}")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"@at(@diff(t) @int(x,0,1)((u(x)+tv(x))^(2)),t,0)", false, Latex(r"\frac{1}{2}")),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"g'(0)=DF(u) @gauss(v)", false, True),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"g'(0)= @int(x,0,1)(u(x)v(x))", false, False),
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"DF(u) @gauss(v) = @lim(t,0) ((g(t)-g(0))/(t))", false, True),
    ]);
}

#[test]
fn e2_10_wrong_9() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u(x)^(2))", r"u(x)=x^(2)", r"v(x)=x", r"g(t)= @int(x,0,1)((u(x)+tv(x))^(2))"], r"DF(u) @gauss(v) = @lim(t,0) ((F(u+tv)-F(u))/(t))", true, True),
    ]);
}

// E2-11 決めていない u, v の定義の極限（ほかの汎関数）
#[test]
fn e2_11_right() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"E(u)= @int(x,0,1)(u(x))"], r"DE(u) @gauss(v)", false, Latex(r"\int_{0}^{1}v\left(t\right)\,dt")),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"E(u)= @int(x,0,1)(u(x))"], r"(({delta} E)/({delta} u))", false, Latex(r"1")),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"E(u)= @int(x,0,1)(u(x))"], r"DE(u) @gauss(v) =E(u)", false, False),
    ]);
}

#[test]
fn e2_11_wrong_9() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"E(u)= @int(x,0,1)(u(x))"], r"DE(u) @gauss(v) = @lim(t,0) ((E(u+tv)-E(u))/(t))", true, True),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"E(u)= @int(x,0,1)(u(x))"], r"DE(u) @gauss(v) =E(v)", false, True),
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"E(u)= @int(x,0,1)(u(x))"], r"DE(u) @gauss(v) =E(u+v)-E(u)", false, True),
    ]);
}

#[test]
#[ignore = "未対応: 読めない"]
fn e2_11_unread() {
    check(&[
        (&[r"F(u)= @int(x,0,1)(u'(x)^(2))", r"E(u)= @int(x,0,1)(u(x))"], r"DF(u) @gauss(v) = @lim(t,0) ((F(u+tv)-F(u))/(t))", true, True),
    ]);
}

// ---------------------------------------------------------------- E3 ガトーとフレシェの違い

// E3-8 x³y/(x⁶+y²)、向き (a,b) をスライダーに
#[test]
fn e3_8_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=-1"], r"@at(@dirv((a,b)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=-1"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=-1"], r"@lim(x,0) f(x,x^(3))", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=-1"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=0", false, True),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"a=2", r"b=-1"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=1", false, False),
    ]);
}

// E3-9 条件を「その他」と書く
#[test]
fn e3_9_right() {
    check(&[
        (&[r"f(x,y)= @cases(0, (x=0,y=0); ((x^(3)y)/(x^(6)+y^(2))))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(0, (x=0,y=0); ((x^(3)y)/(x^(6)+y^(2))))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(0, (x=0,y=0); ((x^(3)y)/(x^(6)+y^(2))))"], r"@lim(x,0) f(x,x^(3))", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x,y)= @cases(0, (x=0,y=0); ((x^(3)y)/(x^(6)+y^(2))))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases(0, (x=0,y=0); ((x^(3)y)/(x^(6)+y^(2))))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)= @cases(0, (x=0,y=0); ((x^(3)y)/(x^(6)+y^(2))))"], r"@lim(x,0) f(x,x^(3))=((1)/(2))", false, True),
    ]);
}

// ---------------------------------------------------------------- A2 偏微分

// A2-2b 順序で違う 2 階の偏微分（条件を x²+y²≠0 と書く）
#[test]
fn a2_2b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,3)", false, Number(-3.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(y)(3,0)", false, Number(3.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(1,1)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@diff(y) f_(x)(0,y),y,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(k,0) ((f_(x)(0,k)-f_(x)(0,0))/(k))", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((f_(y)(h,0)-f_(y)(0,0))/(h))", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((f(h,3)-f(0,3))/(h))", false, Latex(r"-3")),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)=1", false, False),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(1,2)=f_(yx)(1,2)", false, True),
    ]);
}

#[test]
fn a2_2b_wrong_2() {
    check(&[
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(yx)(0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@argat(@diff(y) @diff(x)  f,0,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@argat(@diff(x) @diff(y)  f,0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@restrict(@diff(x) @diff(y) f,(0,0))", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@diff(y) @diff(x) f(0,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@diff(x) @diff(y) f(0,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@diff(y) @diff(x) f,x,0,y,0)", false, Number(-1.0)),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)=f_(yx)(0,0)", false, NotTrue),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)≠f_(yx)(0,0)", false, True),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)=-1", false, True),
        (&[r"f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)=f_(yx)", false, NotTrue),
    ]);
}

// A2-10b xy/(x²+y²)（連続でないのに偏微分はある。2 階は無い）（条件を x²+y²≠0 と書く）
#[test]
fn a2_10b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,2)", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((f(h,0)-f(0,0))/(h))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(k,0) ((f_(x)(0,k)-f_(x)(0,0))/(k))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((x,y),(0,0)) f(x,y)", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,2)=0", false, False),
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, Nothing),
    ]);
}

#[test]
fn a2_10b_wrong_2() {
    check(&[
        (&[r"f(x,y)= @cases(((xy)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(xy)(0,0)", false, Nothing),
    ]);
}

// ---------------------------------------------------------------- B 全微分

// B-3b xy/√(x²+y²)（偏微分は 0、全微分できない）（条件を x²+y²≠0 と書く）
#[test]
fn b_3b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0,1) ((abs(f(t,t)-f(0,0)))/(sqrt(t^(2)+t^(2))))", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)-0h-0k))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
    ]);
}

#[test]
fn b_3b_wrong_2() {
    check(&[
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)=0", false, True),
    ]);
}

#[test]
fn b_3b_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((xy)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"df_((0,0))((1,1))", false, Nothing),
    ]);
}

// B-8b r² sin(1/r)（偏微分は連続でないが、全微分できる）（条件を x²+y²≠0 と書く）
#[test]
fn b_8b_right() {
    check(&[
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"Df(0,0) @gauss((3,4))", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(h,0) ((f(h,0)-f(0,0))/(h))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)-h))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
    ]);
}

#[test]
fn b_8b_wrong_2() {
    check(&[
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(y)(0,0)", false, Number(0.0)),
    ]);
}

#[test]
fn b_8b_unread() {
    check(&[
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"df_((0,0))((3,4))", false, Number(0.0)),
        (&[r"f(x,y)= @cases((x^(2)+y^(2)) sin ((1)/(sqrt(x^(2)+y^(2)))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(x,0) f_(x)(x,0)", false, Nothing),
    ]);
}

// ---------------------------------------------------------------- C 方向微分

// C-2b x²y/(x⁴+y²)（全部の向きにあるのに連続でない）（条件を x²+y²≠0 と書く）
#[test]
fn c_2b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(1.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((1,1)) f,x,0,y,0)", false, Number(0.7071067811865475)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((2,1)) f,x,0,y,0)", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((2,1)) f,x,0,y,0)", false, Number(1.7888543819998317)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((3,-2)) f,x,0,y,0)", false, Number(-4.5)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((3,-2)) f,x,0,y,0)", false, Number(-1.2480754415067656)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))", r"v=(2,1)"], r"D_(v)f(0,0)", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Latex(r"1")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(2t,t)-f(0,0))/(t))", false, Latex(r"4")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(3t,-2t)-f(0,0))/(t))", false, Latex(r"-\frac{9}{2}")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(t,0)-f(0,0))/(t))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(x,0) f(x,x^(2))", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((x,y),(0,0)) f(x,y)", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((2,1)) f,x,0,y,0) =((2^(2))/(1))", false, False),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,1)) f,x,0,y,0) =0", false, False),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((1,1)) f,x,0,y,0) =0", false, False),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(2t,t)-f(0,0))/(t))=4", false, True),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(2t,t)-f(0,0))/(t))=0", false, False),
    ]);
}

#[test]
fn c_2b_wrong_2() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,1)) f,x,0,y,0) = @grad f(0,0)*(1,1)", false, NotTrue),
    ]);
}

#[test]
fn c_2b_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(4)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Same(r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=((a^(2))/(b))")),
    ]);
}

// ---------------------------------------------------------------- E3 ガトーとフレシェの違い

// E3-1b x³y/(x⁶+y²)（条件を x²+y²≠0 と書く）
#[test]
fn e3_1b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((2,-3)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(y)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"Df(0,0) @gauss((1,1))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(x,0) f(x,x^(3))", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(x,0,1) ((abs(f(x,x^(3))))/(sqrt(x^(2)+x^(6))))", false, Latex(r"+∞")),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(x,0) f(x,x^(3))=((1)/(2))", false, True),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(x,0) f(x,x^(3))=0", false, False),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, Nothing),
    ]);
}

#[test]
fn e3_1b_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"df_((0,0))((1,1))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(3)y)/(x^(6)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=0", false, True),
    ]);
}

// E3-2b x²y/(x²+y²)（向きについて 1 次でない）（条件を x²+y²≠0 と書く）
#[test]
fn e3_2b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.5)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((1,1)) f,x,0,y,0)", false, Number(0.35355339059327373)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,0)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((0,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((x,y),(0,0)) f(x,y)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,1)) f,x,0,y,0) = @at(@dirv((1,0)) f,x,0,y,0) + @at(@dirv((0,1)) f,x,0,y,0)", false, False),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((1,1)) f,x,0,y,0) = @at(@ddir((1,0)) f,x,0,y,0) + @at(@ddir((0,1)) f,x,0,y,0)", false, False),
    ]);
}

#[test]
fn e3_2b_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"df_((0,0))((1,1))", false, Nothing),
        (&[r"f(x,y)= @cases(((x^(2)y)/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))", false, Same(r"@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=((a^(2)b)/(a^(2)+b^(2)))")),
    ]);
}

// E3-3b xy²/(x²+y⁴)（y²=x の上で 1/2）（条件を x²+y²≠0 と書く）
#[test]
fn e3_3b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,2)) f,x,0,y,0)", false, Number(4.0)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@ddir((1,2)) f,x,0,y,0)", false, Number(1.7888543819998317)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((0,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(t,2t)-f(0,0))/(t))", false, Latex(r"4")),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(y,0) f(y^(2),y)", false, Latex(r"\frac{1}{2}")),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Nothing),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, Nothing),
        (&[r"f(x,y)= @cases(((xy^(2))/(x^(2)+y^(4))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(y,0) f(y^(2),y)=((1)/(2))", false, True),
    ]);
}

// E3-5b フレシェ微分もある例 x²y²/(x²+y²)（条件を x²+y²≠0 と書く）
#[test]
fn e3_5b_right() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@at(@dirv((1,1)) f,x,0,y,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"f_(x)(0,0)", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)))/(sqrt(h^(2)+k^(2))))", false, Number(0.0)),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@lim(t,0) ((f(t,t)-f(0,0))/(t))", false, Latex(r"0")),
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"@mlim((h,k),(0,0)) ((abs(f(h,k)-f(0,0)-h))/(sqrt(h^(2)+k^(2))))=0", false, Nothing),
    ]);
}

#[test]
fn e3_5b_unread() {
    check(&[
        (&[r"f(x,y)= @cases(((x^(2)y^(2))/(x^(2)+y^(2))), (x^(2)+y^(2)≠0); 0, (x^(2)+y^(2)=0))"], r"df_((0,0))((1,1))", false, Number(0.0)),
    ]);
}

// E3-6b 3 変数 xyz/(x²+y²+z²) の原点（条件を x²+y²≠0 と書く）
#[test]
fn e3_6b_right() {
    check(&[
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"@at(@dirv((1,1,1)) f,x,0,y,0,z,0)", false, Number(0.33333333333333337)),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"@at(@ddir((1,1,1)) f,x,0,y,0,z,0)", false, Number(0.1924500897298753)),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"@lim(t,0) ((f(t,t,t)-f(0,0,0))/(t))", false, Latex(r"\frac{1}{3}")),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"@mlim((h,k,l),(0,0,0)) ((abs(f(h,k,l)))/(sqrt(h^(2)+k^(2)+l^(2))))", false, Nothing),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"@mlim((h,k,l),(0,0,0)) ((abs(f(h,k,l)))/(sqrt(h^(2)+k^(2)+l^(2))))=0", false, Nothing),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"@at(@dirv((1,1,1)) f,x,0,y,0,z,0) =0", false, False),
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"@at(@ddir((1,1,1)) f,x,0,y,0,z,0) =0", false, False),
    ]);
}

#[test]
fn e3_6b_wrong_2() {
    check(&[
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"f_(x)(0,0,0)", false, Number(0.0)),
    ]);
}

#[test]
fn e3_6b_unread() {
    check(&[
        (&[r"f(x,y,z)= @cases(((xyz)/(x^(2)+y^(2)+z^(2))), (x^(2)+y^(2)+z^(2)≠0); 0, (x^(2)+y^(2)+z^(2)=0))"], r"df_((0,0,0))((1,1,1))", false, Nothing),
    ]);
}

// E3-7b 文字の名前 g(s,t)=s³t/(s⁶+t²)（E3-1 の名前を替えたもの）（条件を x²+y²≠0 と書く）
#[test]
fn e3_7b_right() {
    check(&[
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), (s^(2)+t^(2)≠0); 0, (s^(2)+t^(2)=0))"], r"@at(@dirv((1,1)) g,x,0,y,0)", false, Number(0.0)),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), (s^(2)+t^(2)≠0); 0, (s^(2)+t^(2)=0))"], r"@lim(r,0) ((g(r,2r)-g(0,0))/(r))", false, Latex(r"0")),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), (s^(2)+t^(2)≠0); 0, (s^(2)+t^(2)=0))"], r"@lim(s,0) g(s,s^(3))", false, Latex(r"\frac{1}{2}")),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), (s^(2)+t^(2)≠0); 0, (s^(2)+t^(2)=0))"], r"@mlim((s,t),(0,0)) ((abs(g(s,t)))/(sqrt(s^(2)+t^(2))))=0", false, Nothing),
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), (s^(2)+t^(2)≠0); 0, (s^(2)+t^(2)=0))"], r"@lim(s,0) g(s,s^(3))=((1)/(2))", false, True),
    ]);
}

#[test]
fn e3_7b_unread() {
    check(&[
        (&[r"g(s,t)= @cases(((s^(3)t)/(s^(6)+t^(2))), (s^(2)+t^(2)≠0); 0, (s^(2)+t^(2)=0))"], r"dg_((0,0))((1,1))", false, Nothing),
    ]);
}

// ---------------------------------------------------------------- 自分の例（da1。名前・式・次元を変え、正しい主張と間違った主張を対で）

#[test]
fn da1_one_sided() {
    check(&[
        (&[r"g(t)=t abs(t-1)"], r"g_(+)''(1)", false, Latex(r"2")),
        (&[r"g(t)=t abs(t-1)"], r"D_(-)^(2)g(1)", false, Latex(r"-2")),
        (&[r"g(t)=t abs(t-1)"], r"g_(+)''(1)=2", false, True),
        (&[r"g(t)=t abs(t-1)"], r"g_(+)''(1)=-2", false, False),
        (&[r"g(t)=t abs(t-1)"], r"g_(-)''(1)=-2", false, True),
        (&[r"g(t)=t abs(t-1)"], r"D_(+)g'(1)", false, Nothing),
        (&[r"g(t)=t abs(t-1)"], r"@at(((d^(+)g)/(dt)),t,1)", false, Latex(r"1")),
        (&[r"g(t)=t abs(t-1)"], r"((d^(+)g)/(dt))(1)", false, Latex(r"1")),
        (&[r"g(t)=t abs(t-1)"], r"∂^(-)g(1)", false, Latex(r"-1")),
        (&[r"g(t)=t abs(t-1)"], r"(@diff(t) g)_(-)(1)=1", false, False),
        (&[r"g(t)=t abs(t-1)"], r"g'(1^(-))", false, Latex(r"-1")),
        (&[r"g(t)=t abs(t-1)"], r"((d^(-))/(dt))g(1)=-1", false, True),
        (&[r"f(x)=x^(2)abs(x)"], r"f_(+)'''(0)", false, Latex(r"6")),
        (&[r"f(x)=x^(2)abs(x)"], r"f_(-)'''(0)=-6", false, True),
        (&[r"f(x)=x^(2)abs(x)"], r"f_(-)'''(0)=6", false, False),
        (&[r"f(x)=sqrt(x)"], r"f_(+)''(0)", false, Nothing),
        (&[r"a=2", r"f(x)=a x abs(x)"], r"f_(+)''(0)", false, Latex(r"4")),
        (&[r"h(p,q)=abs(p-1)q^(2)"], r"((∂^(+)h)/(∂p))(1,3)", false, Latex(r"9")),
        (&[r"h(p,q)=abs(p-1)q^(2)"], r"((∂^(-)h)/(∂p))(1,3)=-9", false, True),
        (&[r"h(p,q)=abs(p-1)q^(2)"], r"((∂^(-)h)/(∂p))(1,3)=9", false, False),
        (&[r"h(p,q)=abs(p-1)q^(2)"], r"@diff(q) ^(+)h(1,3)", false, Latex(r"0")),
    ]);
}

#[test]
fn da1_partials() {
    check(&[
        (&[r"h(p,q)=abs(p-1)q^(2)"], r"D_(q)h(2,3)", false, Latex(r"6")),
        (&[r"h(p,q)=abs(p-1)q^(2)"], r"D_(pq)h(2,3)=6", false, True),
        (&[r"h(p,q)=abs(p-1)q^(2)"], r"D_(pq)h(2,3)=9", false, False),
        (&[r"K(p,q,r,s)=pq+r s^(3)"], r"D_3K(1,2,3,2)", false, Latex(r"8")),
        (&[r"K(p,q,r,s)=pq+r s^(3)"], r"D_4K(1,2,3,2)=36", false, True),
        (&[r"K(p,q,r,s)=pq+r s^(3)"], r"D_4K(1,2,3,2)=8", false, False),
        (&[r"K(p,q,r)=pq r^(2)"], r"D_3K(1,2,3)", false, Latex(r"12")),
        (&[r"G(x,y)=(xy,x-y^(2))"], r"@det(@jacobianof((G_1,G_2),x,y)) (3,1)", false, Latex(r"-5")),
        (&[r"G(x,y)=(xy,x-y^(2))"], r"@det(@jacobianof((G_1,G_2),x,y)) (3,1)=-5", false, True),
        (&[r"G(x,y)=(xy,x-y^(2))"], r"@det(@jacobianof((G_1,G_2),x,y)) (3,1)=5", false, False),
        (&[r"p(u,v)=u v", r"q(u,v)=u+v"], r"@det(@jacobianof((p,q),u,v)) (3,1)", false, Latex(r"-2")),
        (&[r"f(x,y)=x^(2)y"], r"f_(xy)(a,b)", false, Latex(r"2a")),
        (&[r"f(x,y)=x^(2)y"], r"f_(xy)(a,b)=2a", false, True),
        (&[r"f(x,y)=x^(2)y"], r"f_(xy)(a,b)=2b", false, False),
        (&[r"f(x,y)=x^(2)y"], r"@lim(h,0) ((f(a+h,b)-f(a,b))/(h))=2ab", false, True),
        (&[r"f(x,y)=x^(2)y"], r"@lim(h,0) ((f(a+h,b)-f(a,b))/(h))=ab", false, False),
        (&[r"f(x,y)= @cases(((x^(3)-y^(3))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(1,1)=-f_(y)(1,1)", false, True),
        (&[r"f(x,y)= @cases(((x^(3)-y^(3))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"f_(x)(1,1)=f_(y)(1,1)", false, False),
    ]);
}

#[test]
fn da1_held_letters() {
    check(&[
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@falling(@diff(T) U,P) =3TV", false, True),
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@falling(@diff(T) U,P) =2TV", false, False),
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@falling(@diff(T) U,V) =2TV", false, True),
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@falling(@diff(T) U,P) (1,2)", false, Latex(r"6")),
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@falling(@diff(P) U,V) =2TV^(2)", false, True),
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@restrict(@diff(T) V,P)", false, Latex(r"\frac{V}{T}")),
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@falling(@diff(V) P,T) @falling(@diff(T) V,P) @falling(@diff(P) T,V) =-1", false, True),
        (&[r"U(T,V)=T^(2)V", r"P(T,V)=((T)/(V))"], r"@falling(@diff(V) P,T) @falling(@diff(T) V,P) @falling(@diff(P) T,V) =1", false, False),
        (&[r"f(x,y,z)=xyz", r"u(x,y,z)=x+y+z"], r"@falling(@diff(x) f,(y,u)) (1,2,3)", false, Latex(r"4")),
        (&[r"f(x,y,z)=xyz", r"u(x,y,z)=x+y+z"], r"@submat(@diff(x) f,y,u) =yz-xy", false, True),
        (&[r"f(x,y,z)=xyz", r"u(x,y,z)=x+y+z"], r"@submat(@diff(x) f,y,u) =yz", false, False),
        (&[r"f(x,y,z)=xyz", r"u(x,y,z)=x+y+z"], r"@submat(@diff(x) f,y,z) =yz", false, True),
        (&[], r"@falling(@diff(p) (p^(2)+pq),q)", false, Latex(r"2p+q")),
    ]);
}

#[test]
fn da1_total() {
    check(&[
        (&[r"k(p,q)=p e^(q)"], r"dk(2,0)(1,3)", false, Latex(r"7")),
        (&[r"k(p,q)=p e^(q)"], r"dk(2,0)(1,3)=7", false, True),
        (&[r"k(p,q)=p e^(q)"], r"dk(2,0)(1,3)=6", false, False),
        (&[r"k(p,q)=p e^(q)"], r"k'(2,0)(1,3)", false, Latex(r"7")),
        (&[r"m(p,q)=p abs(p)+q"], r"dm(0,0)(2,5)", false, Latex(r"5")),
        (&[r"m(p,q)=p abs(q)"], r"dm(0,0)(2,5)", false, Latex(r"0")),
        (&[r"m(p,q)=p abs(q)"], r"dm(1,0)(2,5)", false, Nothing),
        (&[r"m(p,q)= @cases(((pq)/(p^(2)+q^(2))), ((p,q)≠(0,0)); 0, ((p,q)=(0,0)))"], r"dm(0,0)(1,1)", false, Nothing),
        (&[r"G(s,t)=(st,s+t)"], r"dG(1,1)(2,1)", false, Latex(r"\left(3,3\right)")),
        (&[r"G(s,t)=(st,s+t)"], r"@lim(h,0) ((G(1+2h,1+h)-G(1,1))/(h))", false, Latex(r"\left(3,3\right)")),
        (&[r"f(x,y)=xy", r"x(t)=t^(2)", r"y(t)=e^(t)"], r"@diff( t) f(x,y)=f_(x)(x,y)x'+f_(y)(x,y)y'", false, True),
        (&[r"f(x,y)=xy", r"x(t)=t^(2)", r"y(t)=e^(t)"], r"@diff( t) f(x,y)=f_(x)(x,y)x'", false, False),
        (&[r"f(x,y)=xy", r"x(t)=t^(2)", r"y(t)=e^(t)"], r"@diff( t) f(x,y)=f_(x) x'+f_(y) y'", false, True),
        (&[r"f(x,y)=xy", r"x(t)=t^(2)", r"y(t)=e^(t)"], r"@diff( t) f(x,y)=0", false, False),
        (&[r"f(x,y)=xy", r"x(t)=t^(2)", r"y(t)=e^(t)"], r"@diff( t) f(x,y)= @diff(x) f @diff(t) x + @diff(y) f @diff(t) y", false, True),
        (&[r"f(t,x)=t^(2)x", r"x(t)=sin t"], r"@diff( t) f(t,x)= @diff(t) f(t,x)+ @diff(x) f(t,x) x'", false, True),
        (&[r"f(t,x)=t^(2)x", r"x(t)=sin t"], r"@diff( t) f(t,x)= @diff(t) f(t,x)", false, False),
    ]);
}

#[test]
fn da1_directions() {
    check(&[
        (&[r"n(p,q)=abs(p)+2abs(q)"], r"n'((0,0);(1,-3))", false, Latex(r"7")),
        (&[r"n(p,q)=abs(p)+2abs(q)"], r"n'((0,0);(1,-3))=7", false, True),
        (&[r"n(p,q)=abs(p)+2abs(q)"], r"n'((0,0);(1,-3))=-5", false, False),
        (&[r"n(p,q)=abs(p)+2abs(q)"], r"D_((1,-3))^(-)n(0,0)", false, Latex(r"-7")),
        (&[r"f(x)=abs(x)"], r"f'(0;-2)", false, Latex(r"2")),
        (&[r"f(x,y)=x^(3)+xy^(2)", r"v=(1,1)", r"u=(0,1)"], r"D_(v)^(2)f(1,1)", false, Latex(r"12")),
        (&[r"f(x,y)=x^(3)+xy^(2)", r"v=(1,1)", r"u=(0,1)"], r"D_(v)^(2)f(1,1)=12", false, True),
        (&[r"f(x,y)=x^(3)+xy^(2)", r"v=(1,1)", r"u=(0,1)"], r"D_(v)^(2)f(1,1)=6", false, False),
        (&[r"f(x,y)=x^(3)+xy^(2)", r"v=(1,1)", r"u=(0,1)"], r"D_(u)(D_(v)f)(1,1)=4", false, True),
        (&[r"f(x,y)=x^(3)+xy^(2)", r"v=(1,1)", r"u=(0,1)"], r"D_(u)D_(v)f(1,1)=2", false, False),
        (&[r"f(x,y,z)=xyz", r"{vec_n} =(1,0,2)"], r"((∂f)/(∂ {vec_n}))(1,2,3)", false, Latex(r"10")),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(s,0) ((f(sa,sb)-f(0,0))/(s))=((a^(3))/(a^(2)+b^(2)))", false, True),
        (&[r"f(x,y)= @cases(((x^(3))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@lim(s,0) ((f(sa,sb)-f(0,0))/(s))=a", false, False),
    ]);
}

#[test]
fn da1_squeeze() {
    check(&[
        (&[r"f(x,y)=x^(2)+xy"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-4h-k))/(sqrt(h^(2)+k^(2))))=0", false, True),
        (&[r"f(x,y)=x^(2)+xy"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-4h-2k))/(sqrt(h^(2)+k^(2))))=0", false, NotTrue),
        (&[r"f(x,y)=x^(2)+xy"], r"@mlim((h,k),(0,0)) ((abs(f(1+h,2+k)-f(1,2)-4h-k))/(sqrt(h^(2)+k^(2))))=1", false, False),
        (&[], r"@mlim((x,y),(0,0)) ((x^(3)+y^(3))/(x^(2)+xy+y^(2)))=0", false, True),
        (&[], r"@mlim((x,y),(0,0)) ((xy)/(x^(2)+xy+y^(2)))=0", false, NotTrue),
        (&[], r"@mlim((x,y),(0,0)) ((x^(2)y)/(x^(4)+y^(2)))=0", false, NotTrue),
        (&[r"f(x,y)= @cases(((x^(3)-y^(3))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, True),
        (&[r"f(x,y)= @cases(((x^(3)-y^(3))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"], r"@mlim((x,y),(0,0)) f(x,y)=1", false, False),
        (&[r"f(x,y)= @cases(((y^(3))/(x^(2))), (x≠0); 0, (x=0))"], r"@mlim((x,y),(0,0)) f(x,y)=0", false, NotTrue),
    ]);
}

/// 式を決めていない関数の微分 ∂u/∂x を、動かない文字の微分 0 と読んで真偽を言わない（$c$ は文字のままの定数）
#[test]
fn da1_undefined_functions_are_not_constants() {
    for row in [r"@diff(x) u=f'(x)", r"@diff(x) u=0", r"@diff(x) (c f(x))= @diff(x) u"] {
        let got = ask(&[r"f(x)=x^(2)"], row, false);
        assert!(got.verdict().is_none() && !got.error.is_empty(), "{row}: {got:?}");
    }
    check(&[(&[r"f(x)=x^(2)"], r"@diff(x) (c f(x))=2cx", false, True), (&[r"f(x)=x^(2)"], r"@diff(x) (c f(x))=cx", false, False)]);
}
