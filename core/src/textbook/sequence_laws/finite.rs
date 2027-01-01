//! 有限個の項の和・積の不等式: $\left(\sum_{k=1}^na_kb_k\right)^2\le\sum_{k=1}^na_k^2\sum_{k=1}^nb_k^2$・$\left\lvert\sum a_k\right\rvert\le\sum\lvert a_k\rvert$・
//! $\sqrt[n]{a_1a_2\cdots a_n}\le\frac{a_1+a_2+\cdots+a_n}n$・$\prod(1+a_k)\ge1+\sum a_k\ (a_k\ge0)$。
//!
//! - 項に決まった数の並びを入れて成り立たなければ、その並びを反例に偽
//! - 真と言うのは、両辺がコーシー・シュワルツ、三角不等式、ミンコフスキー、相加相乗、$\prod(1+u_k)\ge1+\sum u_k$ の形になるときだけ
//! - どちらでもなければ、何も答えない（ほかの道が読む）
//!
//! 条件は、後ろに並べた $a_k\ge0$ と、上の行の $a_n>0$。累乗根の中にある数列は、断りが無ければ正の数と読む

use super::proof::form;
use super::{bare, sequences, side, split, Sheet};
use crate::derivatives::{answer, Answer};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::{Frac, Poly};
use crate::views::set_of_sets::{matching, outside};

/// 試す項の数
const LONG: usize = 5;
/// 試す並び（1 行は n = 5 まで。後ろの番号は b_{n+1} のためにも使う）
const ROWS: [[f64; 7]; 7] = [
    [1.0, 2.0, 3.0, 1.0, 2.0, 1.0, 3.0],
    [2.0, 1.0, 1.0, 3.0, 1.0, 2.0, 1.0],
    [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    [0.5, 0.25, 2.0, 0.5, 0.125, 1.0, 0.5],
    [1.0, -1.0, 2.0, -3.0, 1.0, -2.0, 1.0],
    [-2.0, 1.0, -0.5, 1.0, -1.0, 2.0, -3.0],
    [-1.0, -2.0, -1.0, -3.0, -2.0, -1.0, -1.0],
];

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn square(e: Expr) -> Expr {
    bin(BinOp::Pow, e, Expr::Num(2.0))
}

/// `a_1a_2…a_(n)` を積の記号に
fn multiplied(text: &str) -> String {
    let mut out = text.to_string();
    while let Some(at) = out.find('…') {
        let before = out[..at].trim_end();
        let Some(name) = before.strip_suffix("_2").and_then(|b| b.chars().next_back()).filter(char::is_ascii_lowercase) else { return out };
        let head = format!("{name}_1{name}_2");
        let squeezed: String = before.chars().filter(|c| !c.is_whitespace()).collect();
        let tail = out[at + '…'.len_utf8()..].trim_start();
        let Some(rest) = tail.strip_prefix(&format!("{name}_(")) else { return out };
        let Some(end) = matching(&tail[2..]) else { return out };
        if !squeezed.ends_with(&head) {
            return out;
        }
        // 空白の入り方によらず、2 つの因子の前まで
        let Some(from) = before.rfind(&format!("{name}_1")) else { return out };
        out = format!("{}@prod(k,1,{}) {name}_(k){}", &out[..from], &rest[..end - 1], &tail[2 + end + 1..]);
    }
    out
}

struct At<'a> {
    rows: &'a [(&'a str, [f64; 7])],
    n: usize,
}

impl At<'_> {
    fn eval(&self, e: &Expr, vars: &[(&str, f64)]) -> Option<f64> {
        let go = |e: &Expr| self.eval(e, vars);
        Some(match e {
            Expr::Num(v) => *v,
            Expr::Var(v) => match vars.iter().rev().find(|x| x.0 == v) {
                Some(x) => x.1,
                None if v == "n" => self.n as f64,
                None => return None,
            },
            Expr::Index { name, index } => {
                let k = go(index)?;
                let row = self.rows.iter().find(|r| r.0 == name)?;
                (k >= 1.0 && k.fract() == 0.0).then(|| row.1.get(k as usize - 1).copied()).flatten()?
            }
            Expr::Neg(a) => -go(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => a / b,
                    BinOp::Pow => a.powf(b),
                }
            }
            Expr::Call(Func::Abs, v) => go(&v[0])?.abs(),
            Expr::Call(Func::Sqrt, v) => go(&v[0])?.sqrt(),
            Expr::Call(Func::Surd, v) => go(&v[0])?.powf(1.0 / go(&v[1])?),
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") => {
                let [lo, hi] = args.as_slice() else { return None };
                let (lo, hi) = (go(lo)?, go(hi)?);
                let mut out = if op == "sum" { 0.0 } else { 1.0 };
                let mut k = lo;
                while k <= hi && k < 99.0 {
                    let mut vars = vars.to_vec();
                    vars.push((var, k));
                    let t = self.eval(body, &vars)?;
                    if op == "sum" { out += t } else { out *= t }
                    k += 1.0;
                }
                out
            }
            _ => return None,
        })
    }
}

/// `e` の 2 乗（根号・絶対値を外して）
fn squared(e: &Expr) -> Expr {
    match e {
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => bin(*op, squared(a), squared(b)),
        Expr::Call(Func::Sqrt, v) => v[0].clone(),
        Expr::Call(Func::Abs, v) => square(v[0].clone()),
        e => square(e.clone()),
    }
}

/// 0 以上と、形から分かる式
fn plain(e: &Expr, positive: &dyn Fn(&str) -> bool) -> bool {
    let go = |e: &Expr| plain(e, positive);
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Var(v) => v == "n",
        Expr::Index { name, .. } => positive(name),
        Expr::Call(Func::Abs | Func::Sqrt, _) => true,
        Expr::Call(Func::Surd, v) => go(&v[0]),
        Expr::Bin(BinOp::Pow, a, b) => matches!(**b, Expr::Num(v) if v.rem_euclid(2.0) == 0.0) || go(a),
        Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => go(a) && go(b),
        Expr::Binder { op, body, .. } => matches!(op.as_str(), "sum" | "prod") && go(body),
        _ => false,
    }
}

/// 1 から n までの和（`op` が prod なら積）の、番号の文字と中身
fn ranged<'e>(e: &'e Expr, what: &str) -> Option<(&'e str, &'e Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    (op == what && matches!(args.as_slice(), [Expr::Num(one), Expr::Var(n)] if *one == 1.0 && n == "n")).then_some((var.as_str(), &**body))
}

/// 中身の番号をそろえた式
fn term(v: &str, body: &Expr) -> Expr {
    body.substitute(&|x: &str| (x == v).then(|| Expr::Var("ǀk".into())))
}

fn same(a: &Expr, b: &Expr) -> bool {
    form(a).zip(form(b)).is_some_and(|(a, b)| a.same(&b) == Some(true))
}

/// 式にある和の、中身と、全体
fn sums(e: &Expr, out: &mut Vec<(Expr, Expr)>) {
    if let Some((v, body)) = ranged(e, "sum") {
        let t = term(v, body);
        if !out.iter().any(|o| o.0 == t) {
            out.push((t, e.clone()));
        }
        return;
    }
    match e {
        Expr::Neg(a) => sums(a, out),
        Expr::Bin(_, a, b) => {
            sums(a, out);
            sums(b, out);
        }
        Expr::Call(_, v) => v.iter().for_each(|e| sums(e, out)),
        _ => {}
    }
}

/// n だけの、正の数を掛けた違いか
fn positive_factor(f: &Frac) -> bool {
    f.letters().iter().all(|v| v == "n")
        && (1..=LONG as i64).all(|n| {
            let at = |_: &str| Some(crate::exact::num::Rat::from(n));
            f.eval(&at).is_some_and(|v| crate::exact::num::sign(&v) > 0)
        })
}

/// コーシー・シュワルツ: `l = c(Σu)²`・`r = cΣv·Σw`（$u^2=vw$）
fn cauchy(l: &Expr, r: &Expr, positive: &dyn Fn(&str) -> bool) -> Option<bool> {
    let mut all = Vec::new();
    sums(l, &mut all);
    sums(r, &mut all);
    all.push((Expr::Num(1.0), Expr::Var("n".into())));
    let forms: Vec<(Frac, Frac)> = all.iter().map(|(t, s)| form(t).zip(form(s))).collect::<Option<_>>()?;
    let (fl, fr) = (form(l)?, form(r)?);
    let count = all.len();
    for u in 0..count {
        for v in 0..count {
            for w in v..count {
                if u == v || u == w || v == w || !plain(&all[v].0, positive) || !plain(&all[w].0, positive) {
                    continue;
                }
                if forms[u].0.pow(2)?.same(&forms[v].0.mul(&forms[w].0)?) != Some(true) {
                    continue;
                }
                let c = fl.div(&forms[u].1.pow(2)?)?;
                let d = fr.div(&forms[v].1.mul(&forms[w].1)?)?;
                if c.same(&d) == Some(true) && (positive_factor(&c) || positive_factor(&reduced(&c, &forms[u].1)?)) {
                    return Some(true);
                }
            }
        }
    }
    None
}

/// `c` は (Σu)²·k / (Σu)² の形のままのことがある。数の倍 k に直す
fn reduced(c: &Frac, s: &Frac) -> Option<Frac> {
    let names = s.letters();
    let at = |v: &str| names.iter().any(|n| n == v && v != "n").then(|| Poly::num(crate::exact::num::Rat::from(7)));
    let put = |p: &Poly| p.put(&|v| at(v).or_else(|| Some(Poly::var(v))));
    let whole = Frac(put(&c.0)?, put(&c.1)?);
    // 2 つの値で同じなら、和によらない
    let at = |v: &str| names.iter().any(|n| n == v && v != "n").then(|| Poly::num(crate::exact::num::Rat::from(3)));
    let put = |p: &Poly| p.put(&|v| at(v).or_else(|| Some(Poly::var(v))));
    let other = Frac(put(&c.0)?, put(&c.1)?);
    (whole.same(&other) == Some(true)).then_some(whole)
}

/// 三角不等式 $\lvert\sum u\rvert\le\sum\lvert u\rvert$・積 $\lvert\prod u\rvert=\prod\lvert u\rvert$ はほかの道
fn triangle(l: &Expr, r: &Expr) -> bool {
    let Expr::Call(Func::Abs, v) = l else { return false };
    let (Some((a, u)), Some((b, w))) = (ranged(&v[0], "sum"), ranged(r, "sum")) else { return false };
    same(&Expr::Call(Func::Abs, vec![term(a, u)]), &term(b, w))
}

/// ミンコフスキー $\sqrt{\sum(v+w)^2}\le\sqrt{\sum v^2}+\sqrt{\sum w^2}$
fn minkowski(l: &Expr, r: &Expr) -> bool {
    let root = |e: &Expr| -> Option<Expr> {
        let Expr::Call(Func::Sqrt, v) = e else { return None };
        let (k, body) = ranged(&v[0], "sum")?;
        let Expr::Bin(BinOp::Pow, a, two) = body else { return None };
        matches!(**two, Expr::Num(t) if t == 2.0).then(|| term(k, a))
    };
    let Expr::Bin(BinOp::Add, a, b) = r else { return false };
    let (Some(u), Some(v), Some(w)) = (root(l), root(a), root(b)) else { return false };
    [BinOp::Add, BinOp::Sub].iter().any(|op| same(&u, &bin(*op, v.clone(), w.clone())) || same(&u, &bin(*op, w.clone(), v.clone())))
}

/// 相加相乗 $\sqrt[n]{\prod u}\le\frac1n\sum u$。逆数にした $\frac n{\sum\frac1u}\le\sqrt[n]{\prod u}$ も
fn means(l: &Expr, r: &Expr, positive: &dyn Fn(&str) -> bool) -> bool {
    let root = |e: &Expr| -> Option<Expr> {
        let (inside, by) = match e {
            Expr::Call(Func::Surd, v) => (&v[0], &v[1]),
            Expr::Bin(BinOp::Pow, a, b) => match &**b {
                Expr::Bin(BinOp::Div, one, n) if matches!(**one, Expr::Num(v) if v == 1.0) => (&**a, &**n),
                _ => return None,
            },
            _ => return None,
        };
        let (v, body) = ranged(inside, "prod")?;
        (matches!(by, Expr::Var(n) if n == "n") && plain(body, positive)).then(|| term(v, body))
    };
    let n = || Expr::Var("n".into());
    let mean = |u: &Expr, e: &Expr, turned: bool| {
        let mut all = Vec::new();
        sums(e, &mut all);
        all.iter().any(|(t, s)| {
            if turned {
                same(&bin(BinOp::Mul, t.clone(), u.clone()), &Expr::Num(1.0)) && same(e, &bin(BinOp::Div, n(), s.clone()))
            } else {
                same(t, u) && same(e, &bin(BinOp::Div, s.clone(), n()))
            }
        })
    };
    root(l).is_some_and(|u| mean(&u, r, false)) || root(r).is_some_and(|u| mean(&u, l, true))
}

/// $1+\sum u\le\prod(1+u)$（$u\ge0$）
fn product(l: &Expr, r: &Expr, positive: &dyn Fn(&str) -> bool) -> bool {
    let Some((v, body)) = ranged(r, "prod") else { return false };
    let u = bin(BinOp::Sub, term(v, body), Expr::Num(1.0));
    let mut all = Vec::new();
    sums(l, &mut all);
    all.iter().any(|(t, s)| same(t, &u) && plain(t, positive) && (same(l, &bin(BinOp::Add, Expr::Num(1.0), s.clone())) || same(l, s)))
}

fn proved(l: &Expr, r: &Expr, positive: &dyn Fn(&str) -> bool) -> Option<&'static str> {
    if triangle(l, r) {
        return Some("三角不等式");
    }
    if minkowski(l, r) {
        return Some("ミンコフスキーの不等式");
    }
    if means(l, r, positive) {
        return Some("相加平均と相乗平均の大小");
    }
    if product(l, r, positive) {
        return Some("積を展開した項は、どれも 0 以上");
    }
    let whole = || cauchy(l, r, positive) == Some(true);
    let rooted = || plain(r, positive) && cauchy(&squared(l), &squared(r), positive) == Some(true);
    (whole() || rooted()).then_some("コーシー・シュワルツの不等式")
}

/// 条件 `a_(k)>=0`・`a_(n)>0` の数列
fn signed(t: &str) -> Option<String> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let head = [">=0", ">0", "≥0"].iter().find_map(|w| t.strip_suffix(w))?;
    let (name, rest) = head.split_once("_(")?;
    let name = name.strip_prefix('{').and_then(|n| n.strip_suffix('}')).unwrap_or(name);
    (name.chars().count() == 1 && matches!(rest, "k)" | "n)" | "i)" | "j)")).then(|| name.to_string())
}

pub(super) fn told(own: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let own = own.strip_prefix("@forall(n∈ℕ)").unwrap_or(own).trim();
    if !own.contains("_(") || !own.contains(['<', '>', '≤', '≥']) || own.contains(['⇒', '⇔', '∞', '∀', '∃', '⦃']) || sheet.params.contains_key("n") {
        return None;
    }
    let parts = split(own, |c| c == ',');
    let mut above = false;
    let mut positive: Vec<String> = parts[1..].iter().map(|p| signed(bare(p.trim()))).collect::<Option<_>>()?;
    for l in sheet.lines.iter().filter(|l| l.trim() != own) {
        for p in split(l, |c| c == ',') {
            if let Some(n) = signed(p) {
                positive.push(n);
                above = true;
            }
        }
    }
    let claim = multiplied(parts[0]);
    let signs = outside(&claim, |c| "=<>≤≥≠".contains(c));
    let (at, sign, wide) = match signs.as_slice() {
        [(at, c)] if !"=≠".contains(*c) => (*at, *c, 0),
        [(at, c), (next, '=')] if *next == at + 1 && "<>".contains(*c) => (*at, *c, 1),
        _ => return None,
    };
    let (a, b) = (side(&claim[..at])?, side(&claim[at + sign.len_utf8() + wide..])?);
    let up = matches!(sign, '<' | '≤');
    let strict = wide == 0 && matches!(sign, '<' | '>');
    let (l, r) = if up { (a, b) } else { (b, a) };
    let mut names: Vec<String> = sequences(&l);
    names.extend(sequences(&r));
    names.sort();
    names.dedup();
    if names.is_empty() || names.len() > 3 || names.iter().any(|n| crate::expand::is_defined(n) || sheet.params.keys().any(|p| p.starts_with(n.as_str())) || sheet.lines.iter().any(|o| super::drawn(o, n) || o.trim() != own && super::defines(o, n))) {
        return None;
    }
    let mut letters = Vec::new();
    [&l, &r].iter().for_each(|e| e.collect_vars(&mut letters));
    if letters.iter().any(|v| !super::counts(v)) || ![&l, &r].iter().any(|e| e.uses_var("n")) {
        return None;
    }
    // 累乗根の中の数列は、正の数と読む
    let rooted = claim.contains("surd(") || claim.contains("^(((1)/(n)))");
    if rooted && positive.is_empty() {
        positive = names.clone();
        notes.push(format!("{} は正の数と読みました", names.iter().map(|n| format!("{n}_k")).collect::<Vec<_>>().join("・")));
    }
    let rows = |k: usize| -> Vec<(&str, [f64; 7])> {
        let mut code = k;
        names.iter().map(|n| {
            let row = ROWS[code % ROWS.len()];
            code /= ROWS.len();
            (n.as_str(), if positive.contains(n) { row.map(f64::abs) } else { row })
        }).collect()
    };
    // 符号のほかの条件 $\sum_i\lambda_i=1$ のある数列は、ここで入れる数が条件に合わないので、反例を言わない
    let tied = sheet.lines.iter().filter(|l| l.trim() != own).any(|l| names.iter().any(|n| l.contains(&format!("{n}_(")) || l.contains(&format!("{{{n}}}_("))) && !split(l, |c| c == ',').iter().all(|p| signed(p).is_some()));
    for k in 0..if tied { 0 } else { ROWS.len().pow(names.len() as u32) } {
        let rows = rows(k);
        for n in 1..=LONG {
            let at = At { rows: &rows, n };
            let (x, y) = (at.eval(&l, &[])?, at.eval(&r, &[])?);
            if !x.is_finite() || !y.is_finite() {
                continue;
            }
            let gap = y - x;
            let small = 1e-9 * (1.0 + x.abs() + y.abs());
            if gap < -small || strict && gap.abs() <= small {
                let text: Vec<String> = rows.iter().flat_map(|(a, v)| (1..=n).map(move |k| format!("{}_{k} = {}", crate::expand::screen_name(a), crate::critical::num_text(v[k - 1])))).collect();
                let (x, y) = if up { (x, y) } else { (y, x) };
                let kind = format!("成り立たない（偽）。反例: n = {n}、{} のとき、左辺 {}・右辺 {}", text.join("、"), crate::critical::num_text(x), crate::critical::num_text(y));
                return Some(answer(Answer { kind, latex: String::new() }));
            }
        }
    }
    if strict {
        return None;
    }
    let why = proved(&l, &r, &|n| positive.iter().any(|p| p == n))?;
    if above {
        notes.push("上の行を条件にしました".into());
    }
    Some(answer(Answer { kind: format!("成り立つ（真）。どの自然数 n と、どの数の並びでも（{why}）"), latex: String::new() }))
}
