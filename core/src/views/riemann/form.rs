//! 本来の形を出す（文書 28 の 2.5a の (a)）: $R(f,\Delta,\zeta)$ → $\sum_kf(\zeta_k)(x_k-x_{k-1})$ → 一般項を入れた形 → 閉じた形・厳密値 → 数。
//!
//! 和の文は [`Shape`]（番号と範囲・関数の値・小片の大きさ）から [`Shape::tex`] が組む。小片の種類（2 重・線・面）を足すときは、
//! 種類ごとに `Shape` を作ればよい（番号は 2 つ以上でもよい）

use super::super::partition::{plain, short};
use super::{bin, num, tidy, Integrand, Kind, Sum, Tags, INDEX};
use crate::ellipsis::tex_of;
use crate::exact::{convert::Converter, latex, term::Term};
use crate::expand::{split_subscript, Expander};
use crate::parser::{BinOp, Expr};

/// 項を並べて書く数
const LISTED: usize = 6;
/// 厳密値の道に使う仕事の量
const WORK: u64 = 300_000;
/// 厳密値を項ごとに足す区間の数
const EXACT: usize = 400;

/// 足すものの文: $\sum_{k=1}^{n}$（値）（小片の大きさ）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Shape {
    /// 番号の文字・始まり・終わり（2 重の和なら 2 つ）
    pub indices: Vec<[String; 3]>,
    /// 関数の値 $f(\zeta_k)$
    pub value: String,
    /// 小片の大きさ $(x_k-x_{k-1})$
    pub size: String,
}

impl Shape {
    pub fn tex(&self) -> String {
        let sums: String = self.indices.iter().map(|[k, a, b]| format!("\\sum_{{{k}={a}}}^{{{b}}}")).collect();
        format!("{sums}{}{}", self.value, self.size)
    }
}

/// 本来の形の段
#[derive(Debug, Clone, Default)]
pub(crate) struct Stages {
    /// 画面に並べる LaTeX（上から）
    pub lines: Vec<String>,
    /// 行として足せる、書いた形 $\sum_kf(\zeta_k)(x_k-x_{k-1})$
    pub row: Option<String>,
    /// 行として足せる、一般項の形
    pub general: Option<String>,
    /// 続けて書いた全部（写すとき）
    pub whole: String,
}

/// 名前の LaTeX（`Delta1` → `\Delta_{1}`・`bar_S` → `\overline{S}`・`one_Q` → `\mathbf{1}_{\mathbb{Q}}`）
pub(crate) fn name_tex(name: &str) -> String {
    if let Some(s) = name.strip_prefix("bar_") {
        return format!("\\overline{{{s}}}");
    }
    if let Some(s) = name.strip_prefix("under_") {
        return format!("\\underline{{{s}}}");
    }
    if let Some(s) = name.strip_prefix("one_") {
        return format!("\\mathbf{{1}}_{{{}}}", if matches!(s, "Q" | "Z" | "N" | "R") { format!("\\mathbb{{{s}}}") } else { name_tex(s) });
    }
    let (head, digits) = split_subscript(name).unwrap_or((name, ""));
    let base = match head {
        "Delta" | "Gamma" | "Theta" | "Lambda" | "Xi" | "Pi" | "Sigma" | "Phi" | "Psi" | "Omega" | "varepsilon" | "varphi" => format!("\\{head}"),
        _ => tex_of(&Expr::Var(head.into())),
    };
    if digits.is_empty() { base } else { format!("{base}_{{{digits}}}") }
}

/// 和の引数の LaTeX（名前・`partition(…)`・並び・式）
pub(super) fn argument(e: &Expr) -> String {
    let list = |v: &[Expr]| v.iter().map(argument).collect::<Vec<_>>().join(",");
    match e {
        Expr::Var(n) => name_tex(n),
        Expr::Index { name, index } => format!("{}_{{{}}}", name_tex(name), argument(index)),
        Expr::List(v, ..) => format!("\\left[{}\\right]", list(v)),
        Expr::Op { op, args } if op == "partition" => format!("\\operatorname{{partition}}\\left({}\\right)", list(args)),
        e => tex_of(e),
    }
}

/// $x_{k+s}$
fn node(letter: &str, s: i32) -> Expr {
    let k = Expr::Var(INDEX.into());
    let index = match s {
        0 => k,
        s if s < 0 => bin(BinOp::Sub, k, num(f64::from(-s))),
        s => bin(BinOp::Add, k, num(f64::from(s))),
    };
    Expr::Index { name: letter.into(), index: Box::new(index) }
}

pub(super) fn wrapped(e: &Expr) -> String {
    let t = tex_of(e);
    if matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) || matches!(e, Expr::Num(v) if *v < 0.0) { format!("\\left({t}\\right)") } else { t }
}

/// 書けない形（[`tex_of`] の …）を含まない LaTeX
pub(super) fn readable(t: String) -> Option<String> {
    (!t.contains("\\ldots")).then_some(t)
}

/// 点 `at` での関数の値の LaTeX（名前なら $f(\cdot)$、式ならその式）
fn value_at(s: &Sum, f: &Integrand, at: &Expr) -> Option<String> {
    match f {
        Integrand::Named(n) => Some(format!("{}\\left({}\\right)", name_tex(n), tex_of(at))),
        Integrand::Body(..) => match s.written.first() {
            Some(Expr::Var(n)) if n.starts_with("one_") => Some(format!("{}\\left({}\\right)", name_tex(n), tex_of(at))),
            _ => readable(wrapped(&f.at(at))),
        },
    }
}

/// 代表点の名前（ζ と書いた行）
pub(super) fn tag_name(s: &Sum) -> Option<String> {
    match &s.tags {
        Tags::Term(_, Expr::Index { name, .. }) => return Some(name.clone()),
        Tags::Chosen(c) => return Some(c.name().into()),
        _ => {}
    }
    match s.written.get(2) {
        Some(Expr::Var(n)) => Some(n.clone()),
        Some(Expr::Index { name, .. }) => Some(name.clone()),
        _ => None,
    }
}

/// 番号 k の代表点を書いた形の式（$\zeta_k$・$x_{k-1}$・$\frac{x_{k-1}+x_k}2$）
pub(super) fn written_tag(s: &Sum, letter: &str) -> Expr {
    if let (Some(name), false) = (tag_name(s), matches!(s.tags, Tags::Share(_))) {
        return Expr::Index { name, index: Box::new(Expr::Var(INDEX.into())) };
    }
    let (a, b) = (node(letter, -1), node(letter, 0));
    match &s.tags {
        Tags::Share(t) if *t == 0.0 => a,
        Tags::Share(t) if *t == 1.0 => b,
        Tags::Share(t) if *t == 0.5 => bin(BinOp::Div, bin(BinOp::Add, a, b), num(2.0)),
        Tags::Share(t) => bin(BinOp::Add, bin(BinOp::Mul, num(tidy(1.0 - t)), a), bin(BinOp::Mul, num(*t), b)),
        Tags::Term(v, e) => e.substitute(&|n| (n == v).then(|| Expr::Var(INDEX.into()))),
        _ => Expr::Index { name: "zeta".into(), index: Box::new(Expr::Var(INDEX.into())) },
    }
}

/// 小片の大きさを書いた形 $(x_k-x_{k-1})$・$(g(x_k)-g(x_{k-1}))$
fn written_size(s: &Sum, letter: &str) -> Option<String> {
    let (a, b) = (node(letter, -1), node(letter, 0));
    let t = match &s.weight {
        None => format!("{}-{}", tex_of(&b), tex_of(&a)),
        Some(g) => format!("{}-{}", value_at(&Sum { written: Vec::new(), ..s.clone() }, g, &b)?, value_at(&Sum { written: Vec::new(), ..s.clone() }, g, &a)?),
    };
    Some(format!("\\left({t}\\right)"))
}

/// 区間の数の LaTeX と、スライダーを使う式なら、その式
fn count(s: &Sum) -> (String, Option<Expr>) {
    let named = s.count.as_ref().filter(|e| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        !v.is_empty() && !v.iter().any(|n| n == INDEX)
    });
    match named {
        Some(e) => (tex_of(e), Some(e.clone())),
        None => (s.nodes.count().to_string(), None),
    }
}

/// 1 段目の、足すものの文
pub(crate) fn written(s: &Sum) -> Option<Shape> {
    let letter = s.letter.as_deref().unwrap_or("x");
    let indices = vec![[INDEX.to_string(), "1".into(), count(s).0]];
    let size = written_size(s, letter)?;
    if s.kind == Kind::Tagged {
        return Some(Shape { indices, value: value_at(s, &s.f, &written_tag(s, letter))?, size });
    }
    let x = Expr::Var("x".into());
    let op = if s.kind == Kind::Upper { "\\sup" } else { "\\inf" };
    let over = format!("{op}_{{x\\in\\left[{},{}\\right]}}", tex_of(&node(letter, -1)), tex_of(&node(letter, 0)));
    Some(Shape { indices, value: format!("{over}{}", value_at(s, &s.f, &x)?), size: format!("\\cdot {size}") })
}

/// 2 段目: 等分の一般項を入れた文
fn general(x: &mut Expander, s: &Sum) -> Option<Shape> {
    let (n_tex, n) = count(s);
    let k = Expr::Var(INDEX.into());
    let (at, size) = s.general(&k, &n.unwrap_or_else(|| num(s.nodes.count() as f64)))?;
    let value = match s.f.opened(x, &at).and_then(|e| readable(wrapped(&e))) {
        Some(t) => t,
        None => value_at(s, &s.f, &at)?,
    };
    let size = if s.weight.is_some() { readable(wrapped(&size))? } else { readable(tex_of(&size))? };
    let size = if matches!(s.general(&k, &num(1.0)), Some((_, Expr::Bin(BinOp::Add | BinOp::Sub, ..)))) && s.weight.is_none() { format!("\\left({size}\\right)") } else { size };
    Some(Shape { indices: vec![[INDEX.into(), "1".into(), n_tex]], value, size: if size == "1" { String::new() } else { format!("\\cdot {size}") } })
}

/// 画面に出す数だけの式（長い小数は 6 桁。丸めたら真）
pub(super) fn rounded(e: &Expr) -> (Expr, bool) {
    let cut = std::cell::Cell::new(false);
    let out = e.rewrite(&|n| match n {
        Expr::Num(v) if v.is_finite() && v.fract() != 0.0 => {
            let near = tidy(*v);
            if format!("{near}").len() <= 9 {
                return Some(num(near));
            }
            cut.set(true);
            Some(num(short(*v).parse().unwrap_or(*v)))
        }
        _ => None,
    });
    (out, cut.get())
}

/// 規則の無い選び方・等分でない分割: 項を並べた文（多ければ、初めと終わり）
fn listed(x: &mut Expander, s: &Sum) -> Option<String> {
    let n = s.nodes.count();
    let ks: Vec<usize> = if n <= LISTED { (1..=n).collect() } else { vec![1, 2, 3, n] };
    let mut out = String::new();
    let mut cut = false;
    for (j, &k) in ks.iter().enumerate() {
        let (at, a) = rounded(&s.tag(x, k).ok()?);
        let (size, b) = rounded(&match s.size(k) {
            Expr::Bin(BinOp::Sub, p, q) => match (*p, *q) {
                (Expr::Num(p), Expr::Num(q)) => num(tidy(p - q)),
                (p, q) => bin(BinOp::Sub, p, q),
            },
            e => e,
        });
        cut |= a || b;
        let value = match s.f.opened(x, &at).and_then(|e| readable(wrapped(&e))) {
            Some(t) => t,
            None => value_at(s, &s.f, &at)?,
        };
        if j == 3 && n > LISTED {
            out.push_str("+\\cdots");
        }
        if j > 0 {
            out.push('+');
        }
        out.push_str(&format!("{value}\\cdot {}", readable(wrapped(&size))?));
    }
    Some(format!("{}{out}", if cut { "\\approx " } else { "=" }))
}

/// 数の LaTeX と、ちょうどその値か
pub(crate) fn number_tex(v: f64) -> (String, bool) {
    if v.is_infinite() {
        return (if v > 0.0 { "\\infty".into() } else { "-\\infty".into() }, true);
    }
    let v = tidy(v);
    let t = plain(v);
    if t.len() <= 11 && t.parse::<f64>().is_ok_and(|c| c == v) { (t, true) } else { (short(v), false) }
}

/// 厳密値の道の答えと、小数で書いた式か
pub(crate) fn exact(x: &Expander, e: &Expr) -> Option<(Term, bool)> {
    let (out, _) = crate::exact::with_work_limit(WORK, || {
        let mut c = Converter::new(x.defs, x.params);
        let t = c.term(e).ok()?;
        Some((t, c.decimal))
    });
    out
}

/// 厳密値の LaTeX（長すぎれば `None`）
pub(crate) fn exact_tex(x: &Expander, t: &Term, decimal: bool, v: f64) -> Option<String> {
    let engine = latex::to_engine(t);
    let e = crate::parser::parse_with(&engine, &[]).ok()?;
    let near = super::constant(x, &e)?;
    ((near - v).abs() <= 1e-9 * v.abs().max(1e-3)).then(|| latex::to_latex(t, &latex::Style { decimal, input: false })).filter(|t| t.len() <= 80 && !long_digits(t))
}

/// 7 桁以上の整数を含むか（小数で書いた端などから出る 8511664/1698385 は、読んでも分からないので数だけにする）
fn long_digits(t: &str) -> bool {
    t.split(|c: char| !c.is_ascii_digit()).any(|d| d.len() >= 7)
}

/// 3 段目: 文字 n の閉じた形と、厳密値
fn closed(x: &mut Expander, s: &Sum, v: f64) -> (Option<String>, Option<String>) {
    use crate::exact::{assume::Props, finite_sum, Budget};
    let n = s.nodes.count();
    let k = Expr::Var(INDEX.into());
    let (_, symbol) = count(s);
    let mut form = None;
    let mut exact_value = None;
    // n がスライダーの式なら、文字のままの閉じた形
    if let (Some(e), true) = (&symbol, s.weight.is_none()) {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        let term = s.general(&k, e).and_then(|(at, size)| Some(bin(BinOp::Mul, s.f.opened(x, &at)?, size)));
        if let Some(t) = term {
            let (found, _) = crate::exact::with_work_limit(WORK, || {
                let mut c = Converter::new(x.defs, x.params);
                let binds: Vec<(String, Term)> = names.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
                let hi = c.term_with(binds.clone(), e).ok()?;
                for n in &names {
                    c.assume.set(n, Props::INTEGER);
                }
                c.assume.set(INDEX, Props::INTEGER);
                let all = binds.into_iter().chain([(INDEX.to_string(), Term::Sym(INDEX.into()))]).collect();
                let t = c.term_with(all, &t).ok()?;
                let one = c.term(&num(1.0)).ok()?;
                let f = finite_sum::closed_form(&t, INDEX, &one, &hi, &Budget::new(WORK)).ok()??;
                Some((f, c.decimal))
            });
            if let Some((f, decimal)) = found {
                let mut c = Converter::new(x.defs, x.params);
                let now = names.iter().try_fold(f.clone(), |t, n| {
                    let v = c.term(&num(x.params.get(n)?.re)).ok()?;
                    crate::exact::diff::subst_checked(&t, n, &v).ok()
                });
                exact_value = now.and_then(|t| exact_tex(x, &t, decimal, v));
                if exact_value.is_some() {
                    form = Some(latex::to_latex(&f, &latex::Style { decimal, input: false })).filter(|t| t.len() <= 200);
                }
            }
        }
    }
    if exact_value.is_none() && n <= EXACT {
        let mut parts = Vec::new();
        for j in 1..=n {
            let Ok(at) = s.tag(x, j) else { return (form, None) };
            let value = match s.f.opened(x, &at) {
                Some(e) => e,
                None => match super::number(x, &s.f.at(&at)) {
                    Ok(v) if v.fract() == 0.0 => num(v),
                    _ => return (form, None),
                },
            };
            let size = match &s.weight {
                None => s.nodes.width(j),
                Some(g) => match (g.opened(x, &s.nodes.expr(j)), g.opened(x, &s.nodes.expr(j - 1))) {
                    (Some(b), Some(a)) => bin(BinOp::Sub, b, a),
                    _ => return (form, None),
                },
            };
            parts.push(bin(BinOp::Mul, value, size));
        }
        exact_value = exact(x, &super::balanced(&parts)).and_then(|(t, decimal)| exact_tex(x, &t, decimal, v));
    }
    (form, exact_value)
}

/// 上の和・下の和の上限・下限が、どの小区間でも同じ側の端の値なら、その側の割合（上がるだけ・下がるだけの関数）
pub(crate) fn end_share(x: &mut Expander, s: &Sum, cells: &[[f64; 2]]) -> Option<f64> {
    if s.kind == Kind::Tagged || cells.len() != s.nodes.count() || s.weight.is_some() {
        return None;
    }
    let j = usize::from(s.kind == Kind::Upper);
    [1.0, 0.0].into_iter().find(|&t| {
        let ks: Vec<usize> = (1..=cells.len()).collect();
        let near = |a: f64, b: f64| a == b || (a - b).abs() <= 1e-12 * a.abs().max(b.abs());
        s.with_share(t).heights(x, &ks).iter().zip(cells).all(|(h, c)| near(h.1, c[j]))
    })
}

/// 行に書いた和 $R(f,\Delta,\zeta)$ の LaTeX
pub(crate) fn head(s: &Sum) -> String {
    let args: Vec<String> = s.written.iter().take(3).filter(|a| !matches!(a, Expr::Text(_))).map(argument).collect();
    let g = s.written.get(3).map_or(String::new(), |g| format!(";{}", argument(g)));
    format!("{}\\left({}{g}\\right)", name_tex(&s.name), args.join(","))
}

/// 足す関数の LaTeX（$f(x)$ か、x の式）
pub(crate) fn integrand_tex(s: &Sum) -> String {
    value_at(s, &s.f, &Expr::Var("x".into())).unwrap_or_else(|| "f\\left(x\\right)".into())
}

/// 式の厳密値の LaTeX（値 `v` と合うときだけ）
pub(crate) fn exact_value(x: &Expander, e: &Expr, v: f64) -> Option<String> {
    let (t, decimal) = exact(x, e)?;
    exact_tex(x, &t, decimal, v)
}

/// 和の本来の形の全部の段。`v` は値、`cells` は上の和・下の和の小区間ごとの下限と上限。Σ で書いた行（`written` が空）では 1 段目を省く
pub(crate) fn stages(x: &mut Expander, s: &Sum, v: Option<f64>, cells: &[[f64; 2]]) -> Stages {
    let mut out = Stages::default();
    let mut chain: Vec<String> = Vec::new();
    let own = !s.written.is_empty();
    let shape = written(s);
    if own {
        let head = head(s);
        chain.push(match &shape {
            Some(t) => format!("{head}={}", t.tex()),
            None => head,
        });
        // 行として足せるのは、x_k がこの分割の点で、代表点に名前があるとき
        let named = s.kind != Kind::Tagged || matches!(s.tags, Tags::Share(_)) || tag_name(s).is_some();
        if s.letter.is_some() && named {
            out.row = shape.map(|t| t.tex());
        }
    }
    // 上がるだけ・下がるだけの関数の上の和・下の和は、端の値の和と同じ
    let ends = end_share(x, s, cells).map(|t| s.with_share(t));
    if let Some(t) = ends.as_ref().and_then(written) {
        chain.push(format!("={}", t.tex()));
    }
    let tagged = ends.as_ref().unwrap_or(s);
    // 代表点の決まり
    let mut rule = None;
    if s.kind == Kind::Tagged {
        rule = match &s.tags {
            Tags::Chosen(c) => c.explain(x).ok(),
            Tags::Items(v) => {
                let shown: Vec<String> = v.iter().take(8).map(|e| tex_of(&rounded(e).0)).collect();
                let rest = if v.len() > 8 { format!(",\\dots\\right)\\ \\text{{（{} 個）}}", v.len()) } else { "\\right)".into() };
                Some(format!("{}=\\left({}{rest}", tag_name(s).map_or("\\zeta".into(), |n| name_tex(&n)), shown.join(",")))
            }
            _ => None,
        };
    }
    if !s.arbitrary() && tagged.kind == Kind::Tagged {
        if let Some(t) = general(x, tagged) {
            let t = t.tex();
            chain.push(format!("={t}"));
            out.general = Some(t);
        } else if let Some(t) = listed(x, tagged) {
            chain.push(t);
        }
        if let Some(v) = v.filter(|v| v.is_finite()) {
            let (form, value) = closed(x, tagged, v);
            let (n, sure) = number_tex(v);
            let mut last = String::new();
            if let Some(f) = form.filter(|f| Some(f) != value.as_ref()) {
                last.push_str(&format!("={f}"));
            }
            if let Some(t) = value.filter(|t| *t != n) {
                last.push_str(&format!("={t}"));
            }
            last.push_str(&format!("{}{n}", if sure { "=" } else { "\\approx " }));
            chain.push(last);
        }
    } else if let Some(v) = v.filter(|_| !s.arbitrary()) {
        let (n, sure) = number_tex(v);
        chain.push(format!("{}{n}", if sure { "=" } else { "\\approx " }));
    }
    out.whole = chain.concat();
    if let Some(r) = rule {
        chain.insert(usize::from(own), r);
    }
    out.lines = chain;
    out
}
