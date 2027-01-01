//! どの（積分できる）関数でも成り立つかを聞く、積分の公式: $\int_X(f+g)\,d\mu=\int_Xf\,d\mu+\int_Xg\,d\mu$・$\left|\int f\,d\mu\right|\le\int|f|\,d\mu$・
//! $\left(\int_0^1fg\,dx\right)^2\le\int_0^1f^2dx\int_0^1g^2dx$・$\mu(\{|f|\ge a\})\le\frac1a\int|f|\,d\mu$。
//!
//! 積分は、有限個の点に重み $w_i$ を置いた和 $\sum w_iE(f_i,g_i)$ の極限なので、
//! - 1 次の不等式 $\int E\ge0$ は、各点の不等式 $E(f,g)\ge0$（どの実数 $f,g$ でも）
//! - 2 次の不等式 $\sum_{ij}w_iw_jq(i,j)\ge0$ は、2 点の不等式 $q(i,j)+q(j,i)\ge0$
//!
//! から出る。等式は、差の $E$・$q$ が恒等的に 0 か。「偽」は、重みと値を実際に決めた反例があるときだけ。
//! 範囲の長さ $\ell$ が決まっていれば、次数の低い項に $\frac1\ell\sum w_i=1$ を掛けて次数をそろえる

use super::any_sets::{index, lifted, MEASURES};
use super::inner_products::{premise, judged, relation, told};
use super::{Read, Sheet};
use crate::functions::Func;
use crate::parser::{parse_with, BinOp, Expr};
use crate::views::set_of_sets::{bare, matching, split};

pub(super) const FUNCTIONS: [&str; 3] = ["f", "g", "h"];

/// 積分 1 つ: 範囲の文と、中身（$f,g$ の値の式）
struct Leaf {
    range: String,
    body: Expr,
}

/// 積分を名前に替えた文
pub(super) fn holes(text: &str, out: &mut Vec<(String, String, String)>) -> Option<String> {
    let (mut now, mut at) = (String::new(), 0);
    'next: while at < text.len() {
        let rest = &text[at..];
        for head in ["@intset", "@lebint", "@int"] {
            let Some(after) = rest.strip_prefix(head).filter(|r| r.starts_with('(')) else { continue };
            let a = matching(after)?;
            let gap = after[a + 1..].len() - after[a + 1..].trim_start().len();
            let body = &after[a + 1 + gap..];
            if !body.starts_with('(') {
                return None;
            }
            let b = matching(body)?;
            let range = after[1..a].trim().to_string();
            let inner = body[1..b].trim().to_string();
            // 積分の文字
            let (key, x) = match head {
                "@int" => {
                    let parts = split(&range, |c| c == ',');
                    let [x, from, to] = parts.as_slice() else { return None };
                    (format!("{},{}", from.trim(), to.trim()), x.trim().to_string())
                }
                "@intset" if range.contains("{by_") => (range.split(';').next()?.to_string(), "x".into()),
                "@lebint" => {
                    let parts = split(&range, |c| c == ';');
                    (format!("{};{}", parts.first()?.trim(), parts.get(1)?.trim()), parts.get(2).map_or("x", |x| x.trim()).to_string())
                }
                _ => return None,
            };
            now += &format!(" {{hat_q{}}} ", 9000 + out.len());
            out.push((key, x, inner));
            at += head.len() + a + 1 + gap + b + 1;
            continue 'next;
        }
        let c = rest.chars().next()?;
        now.push(c);
        at += c.len_utf8();
    }
    Some(now)
}

/// 中身の式で、$f(x)$ を文字 f に。ほかに積分の文字があれば None
fn values(text: &str, x: &str) -> Option<Expr> {
    let known: Vec<String> = FUNCTIONS.iter().map(|n| n.to_string()).collect();
    let e = parse_with(text, &known).ok()?;
    let e = e.rewrite(&|e| match e {
        Expr::Apply { name, primes: 0, args } if FUNCTIONS.contains(&name.as_str()) && matches!(args.as_slice(), [Expr::Var(v)] if v == x) => Some(Expr::Var(name.clone())),
        _ => None,
    });
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    let plain = std::cell::Cell::new(true);
    e.rewrite(&|e| {
        plain.set(plain.get() && matches!(e, Expr::Num(_) | Expr::Var(_) | Expr::Const(_) | Expr::Neg(_) | Expr::Bin(..) | Expr::Call(Func::Abs | Func::Max | Func::Min | Func::Sqrt | Func::Exp, _)));
        None
    });
    (plain.get() && v.iter().all(|n| FUNCTIONS.contains(&n.as_str()) || matches!(n.as_str(), "a" | "b" | "c" | "alpha" | "beta" | "k" | "lambda"))).then_some(e)
}

/// 積分の積の和: 係数と、積分の番号の並び
type Terms = Vec<(Expr, Vec<usize>)>;

fn bin(op: BinOp, a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()))
}

fn scaled(t: Terms, by: &Expr) -> Terms {
    t.into_iter().map(|(c, k)| (bin(BinOp::Mul, by, &c), k)).collect()
}

fn product(a: &Terms, b: &Terms) -> Terms {
    a.iter().flat_map(|(c, p)| b.iter().map(move |(d, q)| (bin(BinOp::Mul, c, d), p.iter().chain(q).copied().collect()))).collect()
}

fn free(e: &Expr) -> bool {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.iter().all(|n| index(n).is_none())
}

pub(super) fn expanded(e: &Expr) -> Option<Terms> {
    if free(e) {
        return Some(if matches!(e, Expr::Num(v) if *v == 0.0) { Vec::new() } else { vec![(e.clone(), Vec::new())] });
    }
    Some(match e {
        Expr::Var(n) => vec![(Expr::Num(1.0), vec![index(n)?])],
        Expr::Neg(a) => scaled(expanded(a)?, &Expr::Num(-1.0)),
        Expr::Bin(BinOp::Add, a, b) => expanded(a)?.into_iter().chain(expanded(b)?).collect(),
        Expr::Bin(BinOp::Sub, a, b) => expanded(a)?.into_iter().chain(scaled(expanded(b)?, &Expr::Num(-1.0))).collect(),
        Expr::Bin(BinOp::Mul, a, b) => product(&expanded(a)?, &expanded(b)?),
        Expr::Bin(BinOp::Div, a, b) if free(b) => scaled(expanded(a)?, &bin(BinOp::Div, &Expr::Num(1.0), b)),
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k == 2.0) => {
            let a = match &**a {
                Expr::Call(Func::Abs, v) => v.first()?,
                a => a,
            };
            let t = expanded(a)?;
            product(&t, &t)
        }
        _ => return None,
    })
}

fn put(e: &Expr, by: &dyn Fn(&str) -> Option<Expr>) -> Expr {
    e.substitute(by)
}

/// 点の番号 `k`（0, 1）の、関数の値の文字
fn at(e: &Expr, k: usize) -> Expr {
    const NAMES: [[&str; 3]; 2] = [["p", "q", "r"], ["u", "v", "w"]];
    put(e, &|n| FUNCTIONS.iter().position(|f| *f == n).map(|j| Expr::Var(NAMES[k][j].into())))
}

struct Problem<'a> {
    leaves: Vec<Leaf>,
    /// 差 右 − 左 の項
    gap: Terms,
    /// 範囲の長さ（決まっているとき）
    mass: Option<f64>,
    sheet: &'a Sheet<'a>,
    /// 条件 $f\le g$・$f\ge0$（各点で）
    given: Vec<String>,
}

fn text(e: &Expr, sheet: &Sheet) -> Option<String> {
    let _ = sheet;
    super::split_integrals::text(e)
}

impl Problem<'_> {
    /// 2 点の式 $q(i,j)+q(j,i)$ か、1 点の式 $E$
    fn kernel(&self) -> Option<(Expr, usize)> {
        let top = self.gap.iter().map(|t| t.1.len()).max()?;
        if top == 0 || top > 2 {
            return None;
        }
        let low = self.gap.iter().map(|t| t.1.len()).min()?;
        // 次数をそろえる 1 = (Σw)/長さ
        let one = Expr::Num(1.0);
        let unit = if low < top { bin(BinOp::Div, &one, &Expr::Num(self.mass?)) } else { one };
        let mut out = Expr::Num(0.0);
        for (c, k) in &self.gap {
            let e = match (top, k.as_slice()) {
                (1, [a]) => at(&self.leaves[*a].body, 0),
                (1, []) => unit.clone(),
                (2, [a, b]) => {
                    let (a, b) = (&self.leaves[*a].body, &self.leaves[*b].body);
                    bin(BinOp::Add, &bin(BinOp::Mul, &at(a, 0), &at(b, 1)), &bin(BinOp::Mul, &at(a, 1), &at(b, 0)))
                }
                (2, [a]) => bin(BinOp::Mul, &unit, &bin(BinOp::Add, &at(&self.leaves[*a].body, 0), &at(&self.leaves[*a].body, 1))),
                (2, []) => bin(BinOp::Mul, &Expr::Num(2.0), &bin(BinOp::Mul, &unit, &unit)),
                _ => return None,
            };
            out = bin(BinOp::Add, &out, &bin(BinOp::Mul, c, &e));
        }
        Some((out, top))
    }

    /// 量化した文
    fn statement(&self, sign: char) -> Option<bool> {
        let (e, points) = self.kernel()?;
        let body = text(&e, self.sheet)?;
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        let under = |t: &str| {
            let mut v = Vec::new();
            parse_with(t, &[]).ok()?.collect_vars(&mut v);
            Some(v)
        };
        let mut given = Vec::new();
        for g in &self.given {
            let (l, s, r) = relation(g)?;
            for k in 0..points {
                let side = |t: &str| text(&at(&values(t, "x")?, k), self.sheet);
                let (a, b) = (side(&l)?, side(&r)?);
                given.push(format!("({a}{}{b})", if s == '≤' { "<=".to_string() } else { s.to_string() }));
                names.extend(under(&a)?);
                names.extend(under(&b)?);
            }
        }
        names.sort();
        names.dedup();
        // 割る数の文字は正
        let positive = |n: &String| self.gap.iter().any(|(c, _)| text(c, self.sheet).is_some_and(|t| t.contains(&format!("/({n}")) || t.contains(&format!("/{n}"))));
        let heads: String = names.iter().map(|n| format!("@forall({}∈{}) ", crate::generic::body::written(n), if positive(n) { "(0,∞)" } else { "ℝ" })).collect();
        let claim = if sign == '=' { format!("({body})=0") } else { format!("0<=({body})") };
        let whole = if given.is_empty() { claim } else { format!("{}⇒{claim}", given.join("∧")) };
        judged(&format!("{heads}({whole})"), self.sheet)
    }

    /// 反例: 2 点に重みと値を置く
    fn example(&self, sign: char, used: &[&str]) -> Option<(String, Vec<f64>)> {
        const VALUES: [f64; 5] = [1.0, 2.0, 0.0, -1.0, -2.0];
        let total = VALUES.len().pow(2 * used.len() as u32);
        let mut letters = Vec::new();
        self.gap.iter().map(|t| &t.0).chain(self.leaves.iter().map(|l| &l.body)).for_each(|e| e.collect_vars(&mut letters));
        letters.retain(|n| !FUNCTIONS.contains(&n.as_str()) && !self.sheet.params.contains_key(n));
        let weights: [[f64; 2]; 3] = match self.mass {
            Some(m) => [[m / 2.0, m / 2.0], [m / 4.0, 3.0 * m / 4.0], [3.0 * m / 4.0, m / 4.0]],
            None => [[1.0, 1.0], [1.0, 2.0], [2.0, 1.0]],
        };
        let value = |e: &Expr, f: &[f64], a: f64| -> Option<f64> {
            let e = e.substitute(&|n| used.iter().position(|u| *u == n).map(|j| Expr::Num(f[j])).or_else(|| letters.contains(&n.to_string()).then_some(Expr::Num(a))));
            let p = crate::eval::Program::compile_with(&e, &[], self.sheet.params).ok()?;
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            (out[0].re.is_finite() && out[0].im == 0.0).then_some(out[0].re)
        };
        let holds = |f: &[f64]| self.given.iter().all(|g| relation(g).and_then(|(l, s, r)| {
            let (x, y) = (value(&values(&l, "x")?, f, 2.0)?, value(&values(&r, "x")?, f, 2.0)?);
            Some(match s { '=' => x == y, '<' => x < y, _ => x <= y })
        }) == Some(true));
        for w in weights {
            for k in 0..total {
                let mut rest = k;
                let mut pick = || (0..used.len()).map(|_| { let d = rest % VALUES.len(); rest /= VALUES.len(); VALUES[d] }).collect::<Vec<f64>>();
                let (f0, f1) = (pick(), pick());
                if !holds(&f0) || !holds(&f1) {
                    continue;
                }
                let integrals: Vec<f64> = self.leaves.iter().map(|l| Some(w[0] * value(&l.body, &f0, 2.0)? + w[1] * value(&l.body, &f1, 2.0)?)).collect::<Option<_>>()?;
                let gap: f64 = self.gap.iter().map(|(c, k)| Some(value(c, &f0, 2.0)? * k.iter().map(|j| integrals[*j]).product::<f64>())).sum::<Option<f64>>()?;
                let bad = match sign { '=' => gap.abs() > 1e-9, '<' => gap < 1e-12, _ => gap < -1e-9 };
                if bad {
                    let num = crate::critical::num_text;
                    let said = used.iter().enumerate().map(|(j, n)| format!("{n} = {}, {}", num(f0[j]), num(f1[j]))).collect::<Vec<_>>().join("、");
                    let extra = if letters.is_empty() { String::new() } else { format!("、{} = 2", letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(" = ")) };
                    return Some((format!("長さ {}・{} の 2 つの部分で {said}{extra}", num(w[0]), num(w[1])), vec![gap]));
                }
            }
        }
        None
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !["@intset(", "@lebint(", "@int("].iter().any(|w| t.contains(w)) || t.contains(['∀', '∃', '⟦', '\'', '⊛', '\u{2032}', '≠']) || ["@forall", "@lim", "@sum", "{hat_", "@diff", "@sup", "dirac", "{delta}"].iter().any(|w| t.contains(w)) {
        return Ok(None);
    }
    Ok(decided(t, sheet, notes))
}

fn decided(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let parts = split(t, |c| c == '⇒');
    let (given, last) = match parts.as_slice() {
        [c] => (Vec::new(), *c),
        [p, c] => (split(p, |c| c == ',' || c == '∧').into_iter().map(|g| g.replace(" a.e. ", " ").replace("a.e.", " ").trim().to_string()).collect(), *c),
        _ => return None,
    };
    let (left, sign, right) = relation(bare(last))?;
    let mut raw = Vec::new();
    let whole = holes(&format!("({right})-({left})"), &mut raw)?;
    if raw.is_empty() {
        return None;
    }
    let names = crate::generic::Scan::new(&t.replace(" a.e. ", " ").replace("a.e.", " "))?.names();
    let used: Vec<&str> = FUNCTIONS.iter().copied().filter(|f| names.iter().any(|n| n == f)).collect();
    if used.is_empty() || used.iter().any(|f| sheet.params.contains_key(*f) || sheet.lines.iter().filter(|l| l.trim() != t).any(|l| crate::derivatives::taken(&Sheet::new(sheet.params, std::slice::from_ref(l), &[]), f))) {
        return None;
    }
    // 関数への条件の行 f(x)>0・f(-x)=f(x) があれば、条件の下で読む段に任せる
    let about = |l: &String| crate::generic::Scan::new(l).is_none_or(|s| s.names().iter().any(|n| used.contains(&n.as_str())));
    if sheet.lines.iter().any(|l| l.trim() != t && !l.contains("@int") && about(l)) {
        return None;
    }
    // 積分の値の行 ∫f=2・∫g=3
    let number = |s: &str| crate::generic::Scan::new(s).is_some_and(|x| x.names().iter().all(|n| n == "pi"));
    let valued: Vec<&String> = sheet.lines.iter().filter(|l| l.trim() != t && l.contains("@int") && relation(l).is_some_and(|(a, _, b)| number(&a) || number(&b))).collect();
    // 範囲の違う積分は、区間をつないで
    if sign == '=' && given.is_empty() && !t.contains("@intset") && !t.contains("@lebint") && (raw.iter().any(|r| r.0 != raw[0].0) || !valued.is_empty()) {
        let rows: Vec<(String, String)> = valued.iter().filter_map(|l| relation(l)).filter(|r| r.1 == '=').map(|r| (r.0, r.2)).collect();
        match super::interval_integrals::decided(&left, &right, &rows) {
            Some(holds) if !rows.is_empty() => return by_values(holds, notes),
            Some(true) => return told("成り立つ（真）。積分の線型性と、区間の加法性で決まります".into()),
            _ => {}
        }
    }
    if raw.iter().any(|r| r.0 != raw[0].0) {
        return None;
    }
    // X を決めた行があれば、その範囲で
    if raw[0].0.contains('∈') && names.iter().any(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && crate::derivatives::taken(sheet, n)) {
        return None;
    }
    let abstract_space = !t.contains("@int(");
    let mass = (!abstract_space).then(|| {
        let (a, b) = raw[0].0.split_once(',')?;
        Some(b.parse::<f64>().ok()? - a.parse::<f64>().ok()?)
    }).flatten();
    if mass.is_some_and(|m| m <= 0.0) {
        return None;
    }
    // 測度で測った集合 μ({|f|≥a})
    let mut level = None;
    let mut now = whole;
    for m in MEASURES {
        let (text, inside) = lifted(&now, m, raw.len())?;
        match inside.as_slice() {
            [] => continue,
            [s] if level.is_none() => {
                let inner = s.strip_prefix('⦃')?.strip_suffix('⦄')?;
                let cond = match split(inner, |c| c == '∣').as_slice() {
                    [c] => c.trim().to_string(),
                    [_, c] => split(c, |c| c == '∧').into_iter().filter(|p| !p.contains('∈')).map(bare).collect::<Vec<_>>().join("∧"),
                    _ => return None,
                };
                level = Some((relation(&cond)?, raw.len()));
                now = text;
            }
            _ => return None,
        }
    }
    let count = raw.len();
    let leaves: Vec<Leaf> = raw.into_iter().map(|(range, x, body)| Some(Leaf { range, body: values(&body, &x)? })).collect::<Option<_>>()?;
    let known: Vec<String> = Vec::new();
    let whose = format!("どの（積分できる）関数 {} でも", used.join("・"));
    if let Some(((l, s, r), hole)) = level {
        return chebyshev(&now, &leaves, (l, s, r), hole, sign, sheet, &whose);
    }
    let outer = parse_with(&now, &known).ok()?;
    // |∫f| のある不等式: 2 つの向き
    let found = std::cell::RefCell::new(Vec::<Expr>::new());
    outer.rewrite(&|e| {
        if let Expr::Call(Func::Abs, v) = e {
            if v.first().is_some_and(|a| !free(a)) {
                found.borrow_mut().push(v[0].clone());
            }
        }
        None
    });
    let inner = found.into_inner();
    if inner.len() > 1 || count > 6 {
        return None;
    }
    // 積分の外の文字は、数の文字だけ（f(1)・J(f) のある行は読まない）
    let mut outside = Vec::new();
    outer.collect_vars(&mut outside);
    let called = std::cell::Cell::new(false);
    outer.rewrite(&|e| {
        called.set(called.get() || matches!(e, Expr::Apply { .. } | Expr::Prime { .. } | Expr::Index { .. } | Expr::Op { .. } | Expr::Binder { .. }));
        None
    });
    if called.get() || !outside.iter().all(|n| index(n).is_some() || sheet.params.contains_key(n) || matches!(n.as_str(), "a" | "b" | "c" | "k" | "alpha" | "beta" | "lambda")) {
        return None;
    }
    let cases: Vec<Expr> = if inner.is_empty() {
        vec![outer.clone()]
    } else {
        [1.0, -1.0].iter().map(|s| outer.rewrite(&|e| match e {
            Expr::Call(Func::Abs, v) if v.first().is_some_and(|a| !free(a)) => Some(bin(BinOp::Mul, &Expr::Num(*s), &v[0])),
            _ => None,
        })).collect()
    };
    let mut problems: Vec<Problem> = cases.iter().map(|c| Some(Problem { leaves: leaves.iter().map(|l| Leaf { range: l.range.clone(), body: l.body.clone() }).collect(), gap: expanded(c)?, mass, sheet, given: given.clone() })).collect::<Option<_>>()?;
    // 数の項 0 は除く
    for p in &mut problems {
        p.gap.retain(|(c, _)| !matches!(c, Expr::Num(v) if *v == 0.0));
        // 係数が 0 になる組も、そのまま
    }
    // ∫f=2・∫g=3 の下の ∫(f+g)=5
    if let Some(said) = (!valued.is_empty() && inner.is_empty()).then(|| combined(&problems[0], &leaves[0].range, &valued, sign, notes)).flatten() {
        return Some(said);
    }
    // 片側に関数の無い等式 ∫f=1 は、関数への条件
    let has = |s: &str| used.iter().any(|f| crate::generic::Scan::new(s).is_some_and(|x| x.names().iter().any(|n| n == f)));
    if sign == '=' && given.is_empty() && !(has(&left) && has(&right)) {
        // 値の行があれば、その行だけでは決まらない（∫f=2・∫g=3 の下の ∫fg=6）
        if valued.iter().any(|l| has(l)) {
            return told(OPEN.into());
        }
        // 1 行だけなら、「f への条件です」の答え（今までの道）
        if !valued.is_empty() && (abstract_space || number(&leaves[0].range)) && (number(&left) || number(&right)) {
            return premise();
        }
        return None;
    }
    if !given.is_empty() {
        notes.push("条件は、各点で成り立つと読みました".into());
    }
    // 等式は、差が 0 のときだけ。|∫f| のある等式は、両方の向きでは成り立たない
    let sure = if sign == '=' { inner.is_empty() && problems[0].statement('=') == Some(true) } else { problems.iter().all(|p| p.statement('≤') == Some(true)) };
    if sure && sign != '<' {
        let how = if problems[0].gap.iter().any(|t| t.1.len() == 2) { "2 点ずつの値で比べました" } else { "各点の値で比べました" };
        return told(format!("成り立つ（真）。{whose}（{how}）"));
    }
    if !valued.is_empty() {
        return told(if number(&left) || number(&right) { OPEN } else { "真か偽か、上の行の積分の値だけでは決められません" }.into());
    }
    let hit = if sign == '=' && !inner.is_empty() {
        // 両方の向きで 0 でない
        problems[0].example('=', &used).and_then(|e| problems[1].example('=', &used).map(|_| e)).filter(|_| {
            // 実際に左右の違う例: f が正負の値を取るとき
            true
        })
    } else {
        problems.iter().find_map(|p| p.example(sign, &used))
    };
    match hit {
        Some((said, _)) if inner.is_empty() || sign != '=' => told(format!("一般には成り立たない（偽）。反例: {said}")),
        Some(_) => told(format!("一般には成り立たない（偽）。反例: 長さ 1 の 2 つの部分で {} = 1, −1（積分の中で打ち消し合う）", used[0])),
        None => None,
    }
}

/// 値の行の、上の行だけでは決まらないとき（下の行の前提でもある。画面の条件の行の文は ExpressionItem.svelte の WAITING）
const OPEN: &str = "上の行だけからは決まりません（この積分の値は、関数によって違います）";

/// 値を決めた積分の行の 1 次結合か（等式だけ）
fn combined(p: &Problem, range: &str, rows: &[&String], sign: char, notes: &mut Vec<String>) -> Option<String> {
    use super::chance::poly::Poly;
    use super::interval_integrals::{polynomial, settled, ONE};
    if sign != '=' {
        return None;
    }
    let linear = |gap: &Terms, leaves: &[Leaf]| -> Option<Poly> {
        let mut out = Poly::num(crate::exact::num::Rat::ZERO);
        for (c, k) in gap {
            out = out.add(&match k.as_slice() {
                [] => polynomial(c)?.mul(&Poly::var(ONE))?,
                [j] => polynomial(c)?.mul(&polynomial(&leaves[*j].body)?)?,
                _ => return None,
            });
        }
        Some(out)
    };
    let mut base: Vec<Poly> = Vec::new();
    for l in rows {
        let (a, s, b) = relation(l)?;
        let mut raw = Vec::new();
        let whole = holes(&format!("({b})-({a})"), &mut raw)?;
        if s != '=' || raw.is_empty() || raw.iter().any(|r| r.0 != range) {
            continue;
        }
        let leaves: Vec<Leaf> = raw.into_iter().map(|(range, x, body)| Some(Leaf { range, body: values(&body, &x)? })).collect::<Option<_>>()?;
        base.push(linear(&expanded(&parse_with(&whole, &[]).ok()?)?, &leaves)?);
    }
    by_values(settled(base, linear(&p.gap, &p.leaves)?)?, notes)
}

/// 上の行の積分の値で決まった答え
fn by_values(holds: bool, notes: &mut Vec<String>) -> Option<String> {
    notes.push("上の行を条件にしました".into());
    told(if holds { "成り立つ（真）。積分の線型性から、上の行の値で決まります" } else { "成り立たない（偽）。積分の線型性から決まる値と違います" }.into())
}

/// $\mu(\{|f|\ge a\})\le\frac1a\int|f|\,d\mu$: 集合の上では中身が 1 以上、外では 0 以上か
fn chebyshev(now: &str, leaves: &[Leaf], (l, s, r): (String, char, String), hole: usize, sign: char, sheet: &Sheet, whose: &str) -> Option<String> {
    let outer = parse_with(now, &[]).ok()?;
    let terms = expanded(&outer)?;
    let mut e = Expr::Num(0.0);
    let mut size = None;
    for (c, k) in &terms {
        match k.as_slice() {
            [j] if *j == hole && size.is_none() => size = Some(c.clone()),
            [j] if *j < leaves.len() => e = bin(BinOp::Add, &e, &bin(BinOp::Mul, c, &at(&leaves[*j].body, 0))),
            [] if matches!(c, Expr::Num(v) if *v == 0.0) => {}
            _ => return None,
        }
    }
    let size = size?;
    let of = |t: &str| text(&at(&values(t, "x")?, 0), sheet);
    let cond = format!("({}{}{})", of(&l)?, if s == '≤' { "<=".to_string() } else { s.to_string() }, of(&r)?);
    let (e, size) = (text(&e, sheet)?, text(&size, sheet)?);
    let mut names = Vec::new();
    for t in [&e, &size, &of(&l)?, &of(&r)?] {
        parse_with(t, &[]).ok()?.collect_vars(&mut names);
    }
    names.sort();
    names.dedup();
    let heads: String = names.iter().map(|n| format!("@forall({}∈{}) ", crate::generic::body::written(n), if matches!(n.as_str(), "p" | "q" | "r") { "ℝ" } else { "(0,∞)" })).collect();
    let inside = judged(&format!("{heads}({cond}⇒0<=({e})+({size}))"), sheet);
    let outside = judged(&format!("{heads}(0<=({e}))"), sheet);
    if sign == '≤' && inside == Some(true) && outside == Some(true) {
        return told(format!("成り立つ（真）。{whose}、どの正の数 a でも（マルコフ・チェビシェフの不等式。集合の上と外の、各点の値で比べました）"));
    }
    (sign == '≤' && inside == Some(false)).then(|| told("一般には成り立たない（偽）。集合の上で 1 つの値だけを取る関数が反例です".into())).flatten()
}
