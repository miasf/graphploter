//! 量が近づく極限 $\lim_{q(X) \to q_0} E(X)$（文書 28 の 2.4・RL3・RL6）: どんな $\varepsilon$ にも、$0 < |q(X) - q_0| < \delta$ なら
//! $|E(X) - L| < \varepsilon$ となる $\delta$ があること。$X$ は数・点・数列の番号・分割。
//!
//! 届く文（どれも、→ の左が式の極限 `@mlim((左),(近づく先)[,向き]) 中身`。解析器は [`crate::parser::PLIM`] の節にする）:
//!
//! - `@mlim((abs({Delta})),(0)) R(f,{Delta},{zeta})`（`@norm({Delta})`・`d({Delta})`・`@mesh(x)`（$\max_k\Delta x_k$）も。節の中では `mesh` の命令）
//! - `@mlim((a_(n)),(0)) (1+a_(n))^(1/a_(n))`・`@mlim((x^(2)+y^(2)),(0)) …`・`@mlim((@norm(x)),(∞)) …`
//!
//! 差し込み口は 3 つ: 行 [`row`]（パネル・絵を自分で出すとき。`views::SHAPES` の `netlimit`）、式の中の値 [`value`]、
//! 今までの道へ入る手前の [`blocked`]（分割の極限を、変数の決まらない極限と言わないため）。テストは `core/tests/view_netlimit.rs`
//!
//! **受け持つ形**（[`Form::read`]）: 今までの道が扱えなかったものだけ。変数の数と成分の数が違う・近づく先が ±∞・数列の項・ベクトルの名前。
//! 変数と成分の数が同じで近づく先が有限なもの（$\lim_{|h|\to0}$・$\lim_{2x\to1}$）は、今までの答えのまま。
//!
//! **計算**: $X$ の作り方（[`points::Points`]・[`terms::Terms`]。どちらも [`spread::Nearby`]）が $\delta = 2^{-k}$ ごとの $E$ の広がりを出し、
//! [`spread::judge`] が判定する。中身が $q$ だけの式なら、$q$ を 1 つの変数と見た今までの極限の値も使う（ゆっくりした極限も決まる）。
//! 厳密値は [`exact`]。
//!
//! **分割を足すとき（RL6）**: (1) [`Nearby`](spread::Nearby) を分割で作る（等分・片寄り・乱数の分割で $|\Delta|$ が段に入るもの。`End::at` は区間の数など）、
//! (2) [`Source`] に枝を足し、[`Source::label`]・[`Source::shell`] に 1 行ずつ、(3) [`Form::read`] の `over_partitions` の所で [`blocked`] の代わりに形を返す。
//! 判定・文・δ のグラフ・▶・⚙ の段の数は、そのまま使える

pub mod careful;
mod draw;
pub mod exact;
pub mod points;
pub mod spread;
pub mod terms;

use crate::eval::Program;
use crate::expand::{Expander, Val};
use crate::parser::{unroll_mlim, Expr, PLIM, PLIM_NONE, PLIM_PAIR};
use crate::views::{soon, Row, Shaped};
use spread::{judge, Nearby, Shell, Verdict, STEPS};

/// → の左の式の並び
fn lefts<'a>(var: &str, body: &'a Expr) -> &'a [Expr] {
    match unroll_mlim(var, body).1 {
        Expr::Op { op, args } if op == PLIM_PAIR => args.split_last().map_or(&[], |(_, l)| l),
        _ => &[],
    }
}

/// 分割の幅 $|\Delta|$ が近づく極限か
fn over_partitions(var: &str, body: &Expr) -> bool {
    lefts(var, body).iter().any(|l| matches!(l, Expr::Op { op, .. } if op == "mesh"))
}

/// ∞・−∞ の節か
fn infinite(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) if v.is_infinite() => Some(*v),
        Expr::Neg(a) => infinite(a).map(|v| -v),
        _ => None,
    }
}

/// 受け持つ形（読んだもの。式は展開する前）
#[derive(Clone)]
pub(crate) struct Form {
    /// 動かす文字（書いた名前）
    pub vars: Vec<String>,
    pub lefts: Vec<Expr>,
    /// 近づく先（式と値）
    pub to: Vec<Expr>,
    pub targets: Vec<f64>,
    pub side: i8,
    pub body: Expr,
    /// 数列の番号で動かすか
    pub sequence: bool,
}

impl Form {
    /// `args` は [近づく先…, 向き]、`body` は [`PLIM_PAIR`] の節を包んだもの。今までの道の形・分割なら `None`
    pub(crate) fn read(x: &Expander, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Form>, String> {
        let (all, inner) = unroll_mlim(var, body);
        let Expr::Op { op, args: pair } = inner else { return Ok(None) };
        let (Some((side, to)), Some((body, lefts))) = (args.split_last(), pair.split_last()) else { return Ok(None) };
        if op != PLIM_PAIR || lefts.len() != to.len() || over_partitions(var, inner) {
            return Ok(None);
        }
        let vars: Vec<String> = all.into_iter().filter(|v| v != PLIM_NONE && !x.params.contains_key(v) && x.defs.get(v).is_none()).collect();
        if vars.is_empty() {
            return Ok(None);
        }
        let vector = vars.iter().any(|v| v.starts_with("vec_"));
        let sequence = vars.len() == 1 && !vector && lefts.iter().chain([body]).any(|e| !terms::indexed(e, &vars[0]).is_empty());
        if !sequence && !vector && vars.len() == lefts.len() && to.iter().all(|t| infinite(t).is_none()) {
            return Ok(None);
        }
        if let Some(v) = vars.iter().find(|v| to.iter().any(|t| t.uses_var(v))) {
            return Err(format!("極限の変数 {v} を、近づく先にも使っています（→ の右には、{v} を使わない値を書いてください）"));
        }
        if sequence && lefts.len() != 1 {
            return Err("数列の項の組の極限は、まだ書けません（成分ごとに書いてください）".into());
        }
        let targets = to
            .iter()
            .map(|t| {
                if let Some(v) = infinite(t) {
                    return Ok(v);
                }
                let e = Expander::new(x.defs, x.params).scalar(t)?;
                let p = Program::compile_with(&e, &[], x.params).map_err(|_| "→ の右には、数とスライダーだけで決まる値を書いてください".to_string())?;
                crate::expand::note_params(p.used_params());
                let mut v = [num_complex::Complex64::default()];
                p.eval_batch(&[], &mut v);
                let v = crate::limit::real_sample(v[0]);
                if v.is_finite() { Ok(v) } else { Err("→ の右には、実数か ±∞ を書いてください".to_string()) }
            })
            .collect::<Result<Vec<f64>, String>>()?;
        let side = match side {
            Expr::Num(v) if *v != 0.0 => v.signum() as i8,
            _ => 0,
        };
        let form = Form { vars, lefts: lefts.to_vec(), to: to.to_vec(), targets, side, body: body.clone(), sequence };
        Ok(Some(if vector { form.components(x)? } else { form }))
    }

    /// ベクトルの名前 $\mathbf x$ を、成分の組 $(x, y)$ にする。成分の数は、中身が展開できるほう（2 つ、だめなら 3 つ）
    fn components(self, x: &Expander) -> Result<Form, String> {
        if self.vars.len() != 1 {
            return Err("ベクトルの極限では、→ の左の文字をベクトル 1 つにしてください".into());
        }
        let name = self.vars[0].clone();
        let mut failed = String::new();
        for n in 2..=3 {
            let vars: Vec<String> = ["x", "y", "z"][..n].iter().map(|v| if self.body.uses_var(v) { format!("{v}₁") } else { v.to_string() }).collect();
            let tuple = Expr::Tuple(vars.iter().map(|v| Expr::Var(v.clone())).collect());
            let put = |e: &Expr| e.substitute(&|v| (v == name).then(|| tuple.clone()));
            let form = Form { vars, lefts: self.lefts.iter().map(put).collect(), body: put(&self.body), ..self.clone() };
            match form.expanded(x) {
                Ok((_, _, body)) if !matches!(body, Expr::Tuple(_)) => return Ok(form),
                Ok(_) => return Err(BODY_TUPLE.into()),
                Err(e) if failed.is_empty() => failed = e,
                Err(_) => {}
            }
        }
        Err(failed)
    }

    /// 動かす文字を、書けない名前（`#q0` …）にして展開した（名前, 左, 中身）
    fn expanded(&self, x: &Expander) -> Result<(Vec<String>, Vec<Expr>, Expr), String> {
        let names: Vec<String> = (0..self.vars.len()).map(|i| format!("#q{i}")).collect();
        let open = |e: &Expr| -> Result<Expr, String> {
            let e = e.substitute(&|v| self.vars.iter().position(|w| w == v).map(|i| Expr::Var(names[i].clone())));
            Expander::new(x.defs, x.params).scalar(&e).map_err(|e| names.iter().zip(&self.vars).fold(e, |e, (n, v)| e.replace(n.as_str(), v)))
        };
        Ok((names.clone(), self.lefts.iter().map(open).collect::<Result<_, _>>()?, open(&self.body)?))
    }

    /// 中身が量 $q$ だけの式なら、$q$ を文字 `t` に置き換えたもの
    pub(crate) fn by_quantity(&self, t: &str) -> Option<Expr> {
        let [left] = self.lefts.as_slice() else { return None };
        let e = self.body.rewrite(&|node| (node == left).then(|| Expr::Var(t.into())));
        (!self.vars.iter().any(|v| e.uses_var(v))).then_some(e)
    }

    /// 量の文（「a_n」「q」）
    fn quantity(&self) -> String {
        match self.lefts.as_slice() {
            [Expr::Index { name, index }] => match &**index {
                Expr::Var(v) => format!("{name}_{v}"),
                _ => "→ の左".into(),
            },
            _ => "→ の左の式".into(),
        }
    }

    /// 段 δ で調べる所の文（$0 < |q - q_0| < \delta$。∞ なら $q > 1/\delta$）
    fn near_text(&self) -> String {
        match self.targets.as_slice() {
            [v] if v.is_infinite() && *v > 0.0 => "→ の左が 1/δ より大きい所".into(),
            [v] if v.is_infinite() => "→ の左が −1/δ より小さい所".into(),
            _ => format!("→ の左と {} の差が δ より小さい所（ちょうどは除く）", self.target_text()),
        }
    }

    /// 図の線の名前
    fn line_text(&self) -> &'static str {
        match self.targets.as_slice() {
            [v] if v.is_infinite() && *v > 0.0 => "→ の左 = 1/δ",
            [v] if v.is_infinite() => "→ の左 = −1/δ",
            _ => "→ の左 = 近づく先 ± δ",
        }
    }

    fn target_text(&self) -> String {
        let t: Vec<String> = self.targets.iter().map(|v| number(*v)).collect();
        let mark = ["⁻", "", "⁺"][(self.side + 1) as usize];
        if t.len() == 1 { format!("{}{mark}", t[0]) } else { format!("({})", t.join(", ")) }
    }
}

const BODY_TUPLE: &str = "量が近づく極限の中身が組のものは、まだ書けません（成分ごとに 1 行ずつ書いてください）";
const NO_VALUE: &str = "→ の左が近づく所で、中身の値が見つかりません（実数の値にならないか、丸めに埋もれています）";
const COORDINATES: &str = "座標を使う、量が近づく極限は、まだ書けません（中身を → の左の量だけの式にすると書けます）";

/// 数の文（有効 5 桁。±∞ も）
fn number(v: f64) -> String {
    if v != 0.0 && v.is_finite() && !(1e-4..1e7).contains(&v.abs()) {
        return crate::sci2(v).replace('-', "−");
    }
    crate::limit::number_text(v)
}

/// $2^{-k}$ の文「2⁻⁴⁰」
fn power(k: usize) -> String {
    let digits: String = k.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c.to_digit(10).unwrap_or(0) as usize]).collect();
    format!("2⁻{digits}")
}

/// $X$ の作り方
#[derive(Clone)]
pub(crate) enum Source {
    Points(Box<points::Points>),
    Terms(Box<terms::Terms>),
}

impl Source {
    fn shell(&mut self, k: usize) -> Result<Option<Shell>, String> {
        match self {
            Source::Points(p) => p.shell(k),
            Source::Terms(t) => t.shell(k),
        }
    }

    /// $X$ の文（「(x, y) = (0.01, 0.0001)」「n = 1024」）
    fn label(&self, form: &Form, at: &[f64]) -> String {
        match self {
            Source::Points(_) => {
                let v: Vec<String> = at.iter().map(|v| number(*v)).collect();
                if v.len() == 1 { format!("{} = {}", form.vars[0], v[0]) } else { format!("({}) = ({})", form.vars.join(", "), v.join(", ")) }
            }
            Source::Terms(_) => format!("{} = {}", form.vars[0], at.first().copied().unwrap_or(f64::NAN)),
        }
    }
}

/// 調べている途中・終わった結果
#[derive(Clone)]
pub(crate) struct Net {
    pub form: Form,
    pub source: Source,
    /// 使えた段（遠い順）
    pub shells: Vec<Shell>,
    /// 次に調べる段
    pub next: usize,
}

/// 答えと、その根拠の文
pub(crate) struct Answer {
    pub verdict: Verdict,
    pub why: Vec<String>,
}

impl Net {
    fn new(x: &Expander, form: Form) -> Result<Net, String> {
        crate::expand::mark_numeric();
        let source = if form.sequence {
            let t = terms::Terms::new(x, &form.lefts[0], form.targets[0], form.side, &form.body, &form.vars[0])?;
            check_sequence(x, &form, &t)?;
            Source::Terms(Box::new(t))
        } else {
            let (names, lefts, body) = form.expanded(x)?;
            if matches!(body, Expr::Tuple(_)) || lefts.iter().any(|l| matches!(l, Expr::Tuple(_))) {
                return Err(BODY_TUPLE.into());
            }
            if free(&body, &names, x) || lefts.iter().any(|l| free(l, &names, x)) {
                return Err(COORDINATES.into());
            }
            let p = points::Points::new(&lefts, &form.targets, form.side, &body, &names, x.params)?;
            if !p.reachable() {
                return Err(format!("→ の左の式が {} に近づくような {} の近づき方が見つかりません", form.target_text(), form.vars.join(", ")));
            }
            Source::Points(Box::new(p))
        };
        Ok(Net { form, source, shells: Vec::new(), next: 1 })
    }

    /// `steps` 段目まで調べる。`stop` が真を返したら途中でやめる（続きは、もう一度呼べばよい）
    fn run(&mut self, steps: usize, mut stop: impl FnMut() -> bool) -> Result<bool, String> {
        while self.next <= steps {
            let shell = self.source.shell(self.next)?;
            self.shells.extend(shell);
            self.next += 1;
            if self.next <= steps && stop() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// 答え: 広がりの判定と、量だけの式のときの 1 変数の極限・数列の極限を合わせる。食い違えば「決められない」
    fn answer(&self, x: &Expander) -> Answer {
        let limit = |e: &Expr, var: &str, to: Expr, side: i8| -> Option<f64> {
            let mut args = vec![to];
            if side != 0 {
                args.push(if side > 0 { Expr::Num(1.0) } else { Expr::Neg(Box::new(Expr::Num(1.0))) });
            }
            let e = Expr::Binder { op: "lim".into(), var: var.into(), args, body: Box::new(e.clone()) };
            // 途中の知らせ（振れ幅の文など）は、この行の説明にしない
            let e = Expander::new(x.defs, x.params).scalar(&e).ok()?;
            let p = Program::compile_with(&e, &[], x.params).ok()?;
            let mut v = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut v);
            Some(crate::limit::real_sample(v[0])).filter(|v| !v.is_nan())
        };
        let mut why = Vec::new();
        let by = self.form.by_quantity("#t").and_then(|e| limit(&e, "#t", self.target_expr(), self.reached()));
        let along = match &self.source {
            Source::Points(p) => p.along(),
            Source::Terms(_) => limit(&self.form.body, &self.form.vars[0], Expr::Num(f64::INFINITY), 0),
        };
        let mut verdict = judge(&self.shells, by.or(along));
        let size = self.shells.iter().flat_map(|s| [s.hi.e.abs(), s.lo.e.abs()]).filter(|v| v.is_finite()).fold(0.0, f64::max);
        let same = |a: f64, b: f64| a == b || (a - b).abs() <= 1e-4 * size.max(a.abs()).max(b.abs());
        // 広がりだけでは決まらない（ゆっくりした極限・項の少ない数列）なら、1 変数の極限の値を使う。食い違えばどちらも採らない
        for (v, how) in [(by, "中身が → の左の量だけの式なので、その量を 1 つの変数と見た極限で決めました"), (along.filter(|_| self.form.sequence), "番号を大きくした極限で決めました")] {
            let Some(v) = v else { continue };
            match verdict {
                Verdict::Unknown if why.is_empty() => {
                    // 広がりが、値から離れたまま止まっていないこと
                    if self.closing(v) {
                        verdict = if v.is_finite() { Verdict::Value(v) } else { Verdict::Infinite(v) };
                        why.push(how.to_string());
                    }
                }
                Verdict::Value(w) | Verdict::Infinite(w) if !same(v, w) => {
                    verdict = Verdict::Unknown;
                    why = vec!["広がりと、1 変数の極限の値が食い違いました".into()];
                }
                _ => {}
            }
        }
        // 0 の近くの丸めの残りは 0
        if let (Verdict::Value(v), Some(last)) = (&mut verdict, self.shells.last()) {
            if v.abs() <= 1e-15 * size || (by.or(along).is_none() && v.abs() <= 2.0 * (last.hi.e - last.lo.e)) {
                *v = 0.0;
            }
        }
        if let Verdict::Differ(lo, hi) = &mut verdict {
            // 標本の端は、段ごとのばらつきの桁まで（sin n の 0.99998 は 1）
            let tail = &self.shells[self.shells.len() - self.shells.len() / 3..];
            tidy(lo, tail.iter().map(|s| s.lo.e));
            tidy(hi, tail.iter().map(|s| s.hi.e));
            let (l, h) = (*lo, *hi);
            for (a, b) in [(lo, h), (hi, l)] {
                if a.is_finite() && a.abs() <= if b.is_finite() { 1e-6 * b.abs() } else { 1e-6 } {
                    *a = 0.0;
                }
            }
        }
        Answer { verdict, why }
    }

    /// 段が進むほど値に近づいている（`v` が ∞ なら大きくなっている）か。段が少なければ真（数列の項が急に近づくとき）
    fn closing(&self, v: f64) -> bool {
        let off: Vec<f64> = self.shells.iter().map(|s| if v.is_finite() { (s.hi.e - v).abs().max((s.lo.e - v).abs()) } else { -(s.lo.e * v.signum()).min(s.hi.e * v.signum()) }).collect();
        match off.len() {
            0..=2 => true,
            n => off[n - 1] < off[0] && off[n - 1] <= off[n / 2],
        }
    }

    fn target_expr(&self) -> Expr {
        Expr::Num(self.form.targets[0])
    }

    /// 近づける側（0 両側・1 上・−1 下）
    fn reached(&self) -> i8 {
        if self.form.targets[0].is_infinite() {
            return 0;
        }
        let (above, below) = match &self.source {
            Source::Points(p) => (p.above, p.below),
            Source::Terms(t) => t.sides(self.form.targets[0]),
        };
        i8::from(above) - i8::from(below)
    }
}

/// 端の値を、段ごとのばらつきの桁に丸める
fn tidy(v: &mut f64, seen: impl Iterator<Item = f64> + Clone) {
    let spread = seen.clone().fold(f64::NEG_INFINITY, f64::max) - seen.fold(f64::INFINITY, f64::min);
    if v.is_finite() && spread.is_finite() && spread > 1e-9 * v.abs() {
        let unit = 10f64.powf((2.0 * spread).log10().ceil());
        *v = (*v / unit).round() * unit;
    }
}

/// 展開した式が、動かす文字とスライダー以外の文字を使うか
fn free(e: &Expr, names: &[String], x: &Expander) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| !names.contains(v) && !x.params.contains_key(v))
}

/// $a_n \to q_0$ か。近づかない・いつまでもちょうど $q_0$ なら誤り
fn check_sequence(x: &Expander, form: &Form, t: &terms::Terms) -> Result<(), String> {
    let (q, to, target) = (form.quantity(), form.target_text(), form.targets[0]);
    if t.stuck() {
        return Err(format!("{q} は途中からずっと {to} ちょうどなので、{to} への近づき方がありません（極限は {q} ≠ {to} の項で考えます）"));
    }
    let lim = Expr::Binder { op: "lim".into(), var: form.vars[0].clone(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(form.lefts[0].clone()) };
    let v = match Expander::new(x.defs, x.params).scalar(&lim) {
        Ok(Expr::Num(v)) => Some(v),
        _ => None,
    };
    match (v, t.approaches()) {
        (Some(v), Some(true) | None) if v == target || (v - target).abs() <= 1e-6 * target.abs().max(1.0) && target.is_finite() => Ok(()),
        (None, Some(true)) => Ok(()),
        (Some(v), _) if v != target && !((v - target).abs() <= 1e-6 * target.abs().max(1.0)) => Err(format!("{q} は {to} に近づきません（{} に近づきます）", number(v))),
        (_, Some(false)) => Err(format!("{q} は {to} に近づきません")),
        _ => Err(format!("{q} が {to} に近づくかを、数値では決められません")),
    }
}

/// 行の文
fn kind(a: &Answer, shells: &[Shell]) -> String {
    match a.verdict {
        Verdict::Value(v) => format!("極限 ≈ {}", precise(v, shells)),
        Verdict::Infinite(v) => format!("極限 = {}", number(v)),
        Verdict::Differ(lo, hi) => format!("極限なし（近づき方で {} から {} まで）", number(lo), number(hi)),
        Verdict::Unknown => "極限を数値では決められません".into(),
    }
}

/// 値の文: 近づいた桁まで（4〜10 桁）
fn precise(v: f64, shells: &[Shell]) -> String {
    let w = shells.last().map_or(0.0, |s| (s.hi.e - v).abs().max((s.lo.e - v).abs()));
    if v == 0.0 || w <= 1e-9 * v.abs() {
        return crate::multilimit::num(v);
    }
    let digits = (-(w / v.abs()).log10()).clamp(7.0, 10.0) as i32;
    let unit = 10f64.powi(digits - 1 - v.abs().log10().floor() as i32);
    crate::multilimit::num((v * unit).round() / unit)
}

/// 極限だけの行。分割は [`blocked`] の誤りのまま（RL6）、今までの形は今までの道
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.trim_start_matches(|c: char| c.is_whitespace() || c == '(').starts_with("@mlim") {
        return Ok(Shaped::No);
    }
    let Ok(Expr::Binder { op, var, args, body }) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    if op != PLIM {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let x = Expander::new(&defs, row.params);
    let Some(form) = Form::read(&x, &var, &args, &body)? else { return Ok(Shaped::No) };
    if !row.draw {
        return Ok(Shaped::Scene(crate::scene::Scene::new("量が近づく極限")));
    }
    // 座標を使う中身（量だけの式）は、座標の関数として今までの道で描く
    if form.pointwise(&x) {
        return Ok(Shaped::No);
    }
    let steps = row.settings.number("steps", STEPS as f64).max(6.0) as usize;
    let key = row.key("netlimit");
    let job = crate::timing::job();
    let net = match crate::timing::resume::<Net>(&key) {
        crate::timing::Resumed::Done(n) | crate::timing::Resumed::Paused(n) => n,
        crate::timing::Resumed::Continue(old) => {
            let mut n = match old {
                Some(n) => n,
                None => Net::new(&x, form)?,
            };
            let done = n.run(steps, || job.out_of_time())?;
            crate::timing::save(&key, n.clone(), done);
            n
        }
    };
    if net.next <= steps {
        crate::timing::note_unfinished(&format!("δ = {} まで", power(net.next - 1)));
    }
    if net.shells.is_empty() && net.next > steps {
        return Err(NO_VALUE.into());
    }
    let a = net.answer(&x);
    draw::scene(row, &net, &a, steps).map(Shaped::Scene)
}

impl Form {
    /// 中身が座標を使うか（行を今までの道に渡して、座標の関数として描く）
    fn pointwise(&self, x: &Expander) -> bool {
        let known = |v: &String| self.vars.contains(v) || x.params.contains_key(v);
        let mut vars = Vec::new();
        self.body.collect_vars(&mut vars);
        ["x", "y", "z"].iter().any(|c| vars.iter().any(|v| v == c && !known(v)))
    }
}

/// 式の中の極限の値（`args` は [近づく先…, 向き]、`body` は [`PLIM_PAIR`] の節を包んだもの）。自分の形でなければ `None`
pub(crate) fn value(x: &mut Expander, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Expr>, String> {
    let Some(form) = Form::read(x, var, args, body)? else { return Ok(None) };
    if form.pointwise(x) {
        return form.by_coordinates(x).map(Some);
    }
    let mut net = Net::new(x, form)?;
    net.run(STEPS, || false)?;
    if net.shells.is_empty() {
        return Err(NO_VALUE.into());
    }
    let a = net.answer(x);
    match a.verdict {
        Verdict::Value(v) | Verdict::Infinite(v) => Ok(Some(Expr::Num(v))),
        Verdict::Differ(lo, hi) => Err(format!("極限は存在しません（近づき方で {} から {} まで変わります）", number(lo), number(hi))),
        Verdict::Unknown => Err("極限を数値では決められません（δ を小さくしても、値の広がりが 1 点に縮むか分かりません）".into()),
    }
}

impl Form {
    /// 座標を使う中身: 量だけの式なら、量を 1 つの変数と見た点ごとの極限（$\lim_{a_n\to0}(1+xa_n)^{1/a_n}$）
    fn by_coordinates(self, x: &mut Expander) -> Result<Expr, String> {
        let body = self.by_quantity("#t").ok_or(COORDINATES)?;
        // 量が近づくこと（中身は使わない）と、近づける側
        let mut net = Net::new(x, Form { body: self.lefts[0].clone(), ..self })?;
        net.run(12, || false)?;
        let mut args = vec![net.target_expr()];
        match net.reached() {
            0 => {}
            s if s > 0 => args.push(Expr::Num(1.0)),
            _ => args.push(Expr::Neg(Box::new(Expr::Num(1.0)))),
        }
        match x.val(&Expr::Binder { op: "lim".into(), var: "#t".into(), args, body: Box::new(body) })? {
            Val::S(e) => Ok(e),
            Val::Fn { .. } => Err(COORDINATES.into()),
        }
    }
}

/// 今までの「→ の左が式の極限」へ入る手前: 分割の極限なら、まだ計算できないと言う
pub(crate) fn blocked(_: &mut Expander, var: &str, _: &[Expr], body: &Expr) -> Result<(), String> {
    if over_partitions(var, body) { Err(soon("分割の幅が 0 に近づく極限 lim_{|Δ|→0}")) } else { Ok(()) }
}
