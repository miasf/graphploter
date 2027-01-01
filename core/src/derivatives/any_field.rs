//! 決めていないスカラー場 $f,g$・ベクトル場 $\mathbf F$ の公式 $\nabla(fg)=f\nabla g+g\nabla f$・$\nabla\times(\nabla f)=0$・$\nabla\cdot(\nabla\times\mathbf F)=0$・
//! $\nabla\times(\nabla\times\mathbf F)=\nabla(\nabla\cdot\mathbf F)-\Delta\mathbf F$。
//!
//! 3 変数の場として、値と偏導関数 $f,f_x,f_{xy},\dots$ を互いに関係の無い文字とみなし（$f_{xy}=f_{yx}$）、両辺を成分で計算して比べる。
//! 差が恒等的に 0 なら、どの（必要な回数だけ微分できる）場でも成り立つ。違えば、具体的な場を入れた反例を書く。
//!
//! $\Delta u=f$・$\nabla\cdot\mathbf F=0$ のような、場についての条件かもしれない等式には「成り立たない」と言わない
//! （言うのは、両辺に同じ 2 つ以上の場があるか、演算が重なっている・積に掛かっている式だけ）。$\nabla\cdot(f\nabla g)=0$ のように片側に場の無い等式は、場への条件と書く。
//!
//! 条件の行 $\nabla\cdot\mathbf B=0$・$\nabla\times\mathbf E=0$・$\Delta f=kf$・$\nabla f=0$ があれば、その条件で書き直した偏導関数で比べる（[`Law`]）

use std::cell::RefCell;

use super::{answer, taken, Answer};
use crate::eval::Params;
use crate::exact::diff::diff;
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::textbook::{Read, Sheet};

/// $(\mathbf F\cdot\nabla)$ の、読み直した名前
const ALONG: &str = "along";
/// 指数の文字 n の、解析器に渡す名前
const EXPONENT: &str = "power_n";
const AXES: [&str; 3] = ["x", "y", "z"];
const SCALARS: [&str; 9] = ["f", "g", "h", "phi", "varphi", "psi", "u", "v", "w"];
/// 太字でなくてもベクトル場と読む文字（発散か回転のある行だけ）
const FIELDS: [&str; 6] = ["F", "G", "A", "B", "E", "H"];

#[derive(Clone)]
enum Val {
    S(Term),
    V([Term; 3]),
}

/// 場の成分の偏導関数: 名前・成分（スカラー場は 0）・x, y, z で微分した回数・文字
type Jet = (String, usize, [u8; 3], String);

/// 場の条件の行
#[derive(Clone)]
enum Law {
    /// $\nabla\cdot\mathbf F=0$: $\partial_zF_3=-\partial_xF_1-\partial_yF_2$
    Solenoidal,
    /// $\nabla\times\mathbf F=0$: $\mathbf F=\nabla\varphi$
    Potential,
    /// $\Delta f=h$: $f_{zz}=h-f_{xx}-f_{yy}$
    Laplace(Expr),
    /// $\nabla f=0$
    Constant,
}

struct World<'a> {
    params: &'a Params,
    scalars: Vec<String>,
    vectors: Vec<String>,
    jets: RefCell<Vec<Jet>>,
    laws: Vec<(String, Law)>,
}

fn dot(a: &[Term; 3], b: &[Term; 3]) -> Term {
    add((0..3).map(|k| mul(vec![a[k].clone(), b[k].clone()])).collect())
}

fn each(v: &[Term; 3], f: impl Fn(&Term) -> Option<Term>) -> Option<[Term; 3]> {
    Some([f(&v[0])?, f(&v[1])?, f(&v[2])?])
}

impl World<'_> {
    /// 偏導関数の文字。条件の行があれば、書き直した式
    fn jet(&self, name: &str, part: usize, order: [u8; 3]) -> Option<Term> {
        let step = |mut order: [u8; 3], down: usize, less: u8, up: usize| {
            order[down] -= less;
            order[up] += less;
            order
        };
        let holds = |name: &str, want: fn(&Law) -> bool| self.laws.iter().any(|l| l.0 == name && want(&l.1));
        // ∇·F=0 と ∇×F=0 が両方あれば、F=∇φ で Δφ=0
        if let Some(of) = name.strip_suffix("ǀφ") {
            if order[2] > 1 && holds(of, |l| matches!(l, Law::Solenoidal)) {
                return Some(neg(add(vec![self.jet(name, 0, step(order, 2, 2, 0))?, self.jet(name, 0, step(order, 2, 2, 1))?])));
            }
        }
        let gradient = holds(name, |l| matches!(l, Law::Potential));
        for (_, law) in self.laws.iter().filter(|l| l.0 == name && (!gradient || matches!(l.1, Law::Potential))) {
            match law {
                Law::Solenoidal if part == 2 && order[2] > 0 => return Some(neg(add(vec![self.jet(name, 0, step(order, 2, 1, 0))?, self.jet(name, 1, step(order, 2, 1, 1))?]))),
                Law::Potential => {
                    let mut order = order;
                    order[part] += 1;
                    return self.jet(&format!("{name}ǀφ"), 0, order);
                }
                Law::Laplace(right) if order[2] > 1 => {
                    let mut left = order;
                    left[2] -= 2;
                    let mut h = match self.eval(right)? {
                        Val::S(t) => t,
                        Val::V(v) => v[part].clone(),
                    };
                    for (axis, times) in left.iter().enumerate() {
                        for _ in 0..*times {
                            h = self.slope(&h, axis)?;
                        }
                    }
                    return Some(sub(h, add(vec![self.jet(name, part, step(order, 2, 2, 0))?, self.jet(name, part, step(order, 2, 2, 1))?])));
                }
                Law::Constant if order != [0; 3] => return Some(Term::int(0)),
                _ => {}
            }
        }
        Some(self.letter(name, part, order))
    }

    fn letter(&self, name: &str, part: usize, order: [u8; 3]) -> Term {
        let mut jets = self.jets.borrow_mut();
        if let Some(j) = jets.iter().find(|j| j.0 == name && j.1 == part && j.2 == order) {
            return Term::Sym(j.3.clone());
        }
        let digits: String = jets.len().to_string().bytes().map(|b| char::from(b - b'0' + b'a')).collect();
        let symbol = format!("fǀv{digits}");
        jets.push((name.into(), part, order, symbol.clone()));
        Term::Sym(symbol)
    }

    fn slope(&self, t: &Term, axis: usize) -> Option<Term> {
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        let mut out = vec![diff(t, AXES[axis]).ok()?];
        for s in names {
            let found = self.jets.borrow().iter().find(|j| j.3 == s).cloned();
            let Some((name, part, mut order, _)) = found else { continue };
            order[axis] += 1;
            out.push(mul(vec![diff(t, &s).ok()?, self.jet(&name, part, order)?]));
        }
        Some(add(out))
    }

    fn laplacian(&self, t: &Term) -> Option<Term> {
        Some(add((0..3).map(|k| self.slope(&self.slope(t, k)?, k)).collect::<Option<_>>()?))
    }

    fn field(&self, name: &str) -> Option<Val> {
        if self.scalars.iter().any(|n| n == name) {
            return self.jet(name, 0, [0; 3]).map(Val::S);
        }
        if !self.vectors.iter().any(|n| n == name) {
            return None;
        }
        let part = |k: usize| self.jet(name, k, [0; 3]);
        Some(Val::V([part(0)?, part(1)?, part(2)?]))
    }

    fn eval(&self, e: &Expr) -> Option<Val> {
        use Val::{S, V};
        Some(match e {
            Expr::Var(n) if self.field(n).is_some() => self.field(n)?,
            // (F·∇)G
            Expr::Apply { name, primes: 0, args } if name == ALONG => {
                let [u, g] = args.as_slice() else { return None };
                let V(u) = self.eval(u)? else { return None };
                let along = |t: &Term| Some(add((0..3).map(|k| Some(mul(vec![u[k].clone(), self.slope(t, k)?]))).collect::<Option<_>>()?));
                match self.eval(g)? {
                    S(t) => S(along(&t)?),
                    V(v) => V(each(&v, along)?),
                }
            }
            // f(x,y,z) は f と同じ
            Expr::Apply { name, primes: 0, args } if self.field(name).is_some() => {
                let plain = args.len() == 3 && args.iter().zip(AXES).all(|(a, x)| matches!(a, Expr::Var(v) if v == x));
                plain.then(|| self.field(name)).flatten()?
            }
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => {
                let mut free = Vec::new();
                e.collect_vars(&mut free);
                S(vanish::expr_with(e, self.params, &free).ok()?.0)
            }
            Expr::Neg(a) => match self.eval(a)? {
                S(t) => S(neg(t)),
                V(v) => V(v.map(neg)),
            },
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.eval(a)?, self.eval(b)?);
                match (op, a, b) {
                    (BinOp::Add, S(a), S(b)) => S(add(vec![a, b])),
                    (BinOp::Sub, S(a), S(b)) => S(sub(a, b)),
                    (BinOp::Add, V(a), V(b)) => V([0, 1, 2].map(|k| add(vec![a[k].clone(), b[k].clone()]))),
                    (BinOp::Sub, V(a), V(b)) => V([0, 1, 2].map(|k| sub(a[k].clone(), b[k].clone()))),
                    (BinOp::Mul, S(a), S(b)) => S(mul(vec![a, b])),
                    (BinOp::Mul, S(a), V(b)) | (BinOp::Mul, V(b), S(a)) => V(b.map(|t| mul(vec![a.clone(), t]))),
                    (BinOp::Mul, V(a), V(b)) => S(dot(&a, &b)),
                    (BinOp::Div, S(a), S(b)) => S(mul(vec![a, pow(b, Term::int(-1))])),
                    (BinOp::Div, V(a), S(b)) => V(a.map(|t| mul(vec![t, pow(b.clone(), Term::int(-1))]))),
                    (BinOp::Pow, S(a), S(b)) => S(pow(a, b)),
                    _ => return None,
                }
            }
            Expr::Call(f, args) => match args.as_slice() {
                [a] => match self.eval(a)? {
                    S(t) => S(crate::exact::term::call(*f, vec![t])),
                    // ベクトルの長さ |F|
                    V(v) if *f == crate::functions::Func::Abs => S(pow(dot(&v, &v), Term::rat(1, 2))),
                    V(_) => return None,
                },
                _ => return None,
            },
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("grad", [a]) => match self.eval(a)? {
                    S(t) => V([self.slope(&t, 0)?, self.slope(&t, 1)?, self.slope(&t, 2)?]),
                    V(_) => return None,
                },
                ("lap", [a]) => match self.eval(a)? {
                    S(t) => S(self.laplacian(&t)?),
                    V(v) => V(each(&v, |t| self.laplacian(t))?),
                },
                ("div", [a]) => match self.eval(a)? {
                    V(v) => S(add((0..3).map(|k| self.slope(&v[k], k)).collect::<Option<_>>()?)),
                    S(_) => return None,
                },
                ("rot" | "curl", [a]) => match self.eval(a)? {
                    V(v) => {
                        let part = |i: usize, j: usize| Some(sub(self.slope(&v[j], i)?, self.slope(&v[i], j)?));
                        V([part(1, 2)?, part(2, 0)?, part(0, 1)?])
                    }
                    S(_) => return None,
                },
                ("dot", [a, b]) => match (self.eval(a)?, self.eval(b)?) {
                    (V(a), V(b)) => S(dot(&a, &b)),
                    _ => return None,
                },
                ("cross", [a, b]) => match (self.eval(a)?, self.eval(b)?) {
                    (V(a), V(b)) => {
                        let part = |i: usize, j: usize| sub(mul(vec![a[i].clone(), b[j].clone()]), mul(vec![a[j].clone(), b[i].clone()]));
                        V([part(1, 2), part(2, 0), part(0, 1)])
                    }
                    _ => return None,
                },
                _ => return None,
            },
            // 太字の 0 など、ほかの書き方
            Expr::Tuple(v) if v.iter().all(|x| matches!(x, Expr::Num(k) if *k == 0.0)) => S(Term::int(0)),
            _ => return None,
        })
    }

    /// 反例: 具体的な場を入れて、両辺の値が違う点
    fn example(&self, l: &Val, r: &Val) -> Option<String> {
        const F: [(&str, &str); 3] = [("x^2*y+z^2", "x²y + z²"), ("x*y*z+x", "xyz + x"), ("y^2+x*z", "y² + xz")];
        const V: [([&str; 3], &str); 3] = [(["y*z^2", "x^2*y", "x+y*z"], "(yz², x²y, x + yz)"), (["x*y", "y*z^2", "x*z"], "(xy, yz², xz)"), (["z^2", "x*y", "y^2*z"], "(z², xy, y²z)")];
        let at_number = |t: &Term, at: &[(String, f64)]| -> Option<f64> {
            let e = crate::judge::closed::expr(t)?.substitute(&|n| at.iter().find(|p| p.0 == n).map(|p| Expr::Num(p.1)));
            let p = crate::eval::Program::compile_with(&e, &[], self.params).ok()?;
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            (out[0].re.is_finite() && out[0].im == 0.0).then_some(out[0].re)
        };
        let jets = self.jets.borrow();
        for point in [[1.0, 2.0, 1.0], [2.0, 1.0, 3.0], [1.0, 1.0, 2.0]] {
            let mut at: Vec<(String, f64)> = AXES.iter().zip(point).map(|(x, v)| (x.to_string(), v)).collect();
            for (name, part, order, symbol) in jets.iter() {
                let text = match self.scalars.iter().position(|n| n == name) {
                    Some(k) => F[k % 3].0,
                    None => V[self.vectors.iter().position(|n| n == name)? % 3].0[*part],
                };
                let mut e = crate::parser::parse(text).ok()?;
                for (axis, times) in AXES.iter().zip(order) {
                    for _ in 0..*times {
                        e = crate::diff::diff(&e, axis).ok()?;
                    }
                }
                let v = e.substitute(&|n| AXES.iter().position(|a| *a == n).map(|k| Expr::Num(point[k])));
                at.push((symbol.clone(), crate::eval::Program::compile_with(&v, &[], self.params).ok().map(|p| {
                    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                    p.eval_batch(&[], &mut out);
                    out[0].re
                })?));
            }
            // 決めていない数の文字
            let mut others = Vec::new();
            for v in [l, r] {
                match v {
                    Val::S(t) => crate::exact::solve::collect_syms(t, &mut others),
                    Val::V(v) => v.iter().for_each(|t| crate::exact::solve::collect_syms(t, &mut others)),
                }
            }
            others.sort();
            others.dedup();
            others.retain(|n| !at.iter().any(|a| a.0 == *n) && !self.params.contains_key(n));
            let constants: Vec<String> = others.iter().enumerate().map(|(k, n)| {
                at.push((n.clone(), (k + 2) as f64));
                format!("{} = {}、", crate::expand::screen_name(if n == EXPONENT { "n" } else { n }), k + 2)
            }).collect();
            let numbers = |v: &Val| -> Option<Vec<f64>> {
                match v {
                    Val::S(t) => Some(vec![at_number(t, &at)?]),
                    Val::V(v) => v.iter().map(|t| at_number(t, &at)).collect(),
                }
            };
            let (Some(a), Some(b)) = (numbers(l), numbers(r)) else { continue };
            let gap = a.iter().enumerate().any(|(k, p)| {
                let q = b.get(k).or(b.first()).copied().unwrap_or(0.0);
                (p - q).abs() > 1e-6 * (1.0 + p.abs().max(q.abs()))
            }) || b.len() > a.len() && b.iter().any(|q| (q - a[0]).abs() > 1e-6);
            if gap {
                let shown = |v: &[f64]| {
                    let t = v.iter().map(|x| crate::critical::num_text(*x)).collect::<Vec<_>>().join(", ");
                    if v.len() > 1 { format!("({t})") } else { t }
                };
                let fields = self.scalars.iter().enumerate().map(|(k, n)| format!("{} = {}", crate::expand::screen_name(n), F[k % 3].1)).chain(self.vectors.iter().enumerate().map(|(k, n)| format!("{} = {}", crate::expand::screen_name(n), V[k % 3].1))).collect::<Vec<_>>().join("、");
                let [x, y, z] = point;
                return Some(format!("反例: {fields} なら、{}(x, y, z) = ({x}, {y}, {z}) で左 {}、右 {}", constants.concat(), shown(&a), shown(&b)));
            }
        }
        None
    }
}

/// ∇ の演算が、演算か積に掛かっているか
fn deep(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Op { op, args } = x {
            let nabla = matches!(op.as_str(), "grad" | "div" | "rot" | "curl" | "lap");
            hit.set(hit.get() || nabla && args.first().is_some_and(|a| matches!(a, Expr::Op { .. } | Expr::Bin(BinOp::Mul | BinOp::Div | BinOp::Pow, ..) | Expr::Call(..)) || format!("{a:?}").contains("Op {")));
        }
        None
    });
    hit.get()
}

/// $(\mathbf F\cdot\nabla)\mathbf G$ を `{along}(F,G)` に
pub(super) fn carried(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let (Some(Tok::LParen), Some(Tok::Var(u)), Some(Tok::Star), Some(Tok::Op(o)), Some(Tok::RParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) else { continue };
        // 前の (F·∇) の相手の中にあるものは、読まない
        if o != "grad" || s.start(k) < from {
            continue;
        }
        let last = match s.tok(k + 5) {
            Some(Tok::Var(_)) => k + 5,
            Some(Tok::LParen) => s.close(k + 5)?,
            _ => return None,
        };
        out += &s.chars(from, s.start(k));
        out += &format!("{}({},{})", crate::views::written(ALONG), crate::views::written(u), s.chars(s.start(k + 5), s.end(last)));
        from = s.end(last);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 場の条件の行を読む
fn law(row: &str, read: &dyn Fn(&str) -> Option<Expr>) -> Option<(String, Law)> {
    let (l, r) = row.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let (l, r) = (read(l)?, read(r)?);
    let zero = matches!(&r, Expr::Num(v) if *v == 0.0) || matches!(&r, Expr::Tuple(v) if v.iter().all(|x| matches!(x, Expr::Num(k) if *k == 0.0)));
    let Expr::Op { op, args } = l else { return None };
    let [Expr::Var(name)] = args.as_slice() else { return None };
    let law = match op.as_str() {
        "div" if zero => Law::Solenoidal,
        "rot" | "curl" if zero => Law::Potential,
        "grad" if zero => Law::Constant,
        "lap" => {
            let again = std::cell::Cell::new(false);
            r.rewrite(&|x| {
                again.set(again.get() || matches!(x, Expr::Op { .. }));
                None
            });
            Law::Laplace(if again.get() { return None } else { r })
        }
        _ => return None,
    };
    Some((name.clone(), law))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    match missing(line.trim(), sheet) {
        Some(e) => Err(e),
        None => Ok(told(line, sheet)),
    }
}

/// 等式でない $\nabla(fg)$・$\nabla(\mathbf F\cdot\mathbf G)$・$\Delta(fg)$ の場が決まっていなければ、その案内（決めていない文字を定数と読むと、いつも 0 になる）
fn missing(text: &str, sheet: &Sheet) -> Option<String> {
    let op = ["@grad", "@lap", "@div", "@rot", "@curl"].iter().find(|w| text.starts_with(**w))?;
    if text.contains(|c| "=≠<>≤≥∈⦃⇔⇒∧∨¬∣;⟦[,…".contains(c)) || text.contains("{delta}") {
        return None;
    }
    let mut used = Scan::new(text)?.names();
    used.sort();
    used.dedup();
    let field = |n: &String| (n.starts_with("vec_") || SCALARS.contains(&n.as_str())) && !matches!(n.as_str(), "u" | "v") && !taken(sheet, n) && !sheet.params.contains_key(n) && !crate::expand::is_defined(n);
    // 1 つだけの ∇f は、展開の誤りの文がそのことを言う
    if used.len() < 2 || !used.iter().all(field) {
        return None;
    }
    let shown = |n: &String| n.strip_prefix("vec_").map_or_else(|| crate::expand::screen_name(n), |n| format!("ベクトル場 {n}"));
    let sign = match *op {
        "@grad" => "∇",
        "@lap" => "∇²",
        "@div" => "∇·",
        _ => "∇×",
    };
    Some(format!("{sign} の相手の {} が決まっていません。式を決める行を足すか、等式の形で書いてください（等式なら、どの場でも成り立つかを答えます）", used.iter().map(shown).collect::<Vec<_>>().join("・")))
}

fn told(line: &str, sheet: &Sheet) -> Option<String> {
    let opened = carried(line.trim());
    let text = opened.as_deref().unwrap_or(line.trim());
    // 汎関数微分 δJ/δu は、別の段
    if text.contains("{delta}") {
        return None;
    }
    let turning = opened.is_some() || ["@div", "@rot", "@curl"].iter().any(|w| text.contains(w));
    if !turning && !["@grad", "@lap"].iter().any(|w| text.contains(w)) || text.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦[".contains(c)) || opened.is_none() && text.contains(',') && !text.contains("(x,y,z)") {
        return None;
    }
    let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let mut known = crate::expand::names();
    known.push(ALONG.into());
    let read = |t: &str| crate::parser::parse_with(t, &known).ok();
    let s = Scan::new(text)?;
    let used = s.names();
    let free = |n: &&String| !taken(sheet, n) && !sheet.params.contains_key(*n);
    let vector = |n: &str| n.starts_with("vec_") || turning && FIELDS.contains(&n);
    let mut vectors: Vec<String> = used.iter().filter(|n| vector(n)).filter(free).cloned().collect();
    // ∇χ・Δη のように、∇ のすぐ後ろに書いた文字も場（定数と読むと、∇χ=0 になる）
    let under = |n: &String| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "grad" || o == "lap") && matches!(s.tok(k + 1), Some(Tok::Var(v)) if v == n)) && !AXES.contains(&n.as_str()) && !vector(n) && !matches!(n.as_str(), "r" | "t" | "theta" | "rho" | "a" | "b" | "c" | "k" | "n" | "m");
    let mut scalars: Vec<String> = used.iter().filter(|n| SCALARS.contains(&n.as_str()) || under(n) || !turning && matches!(n.as_str(), "F" | "G")).filter(free).cloned().collect();
    // 決めた場が 1 つでもあれば、ほかの段で
    if used.iter().any(|n| (vector(n) || SCALARS.contains(&n.as_str())) && !vectors.contains(n) && !scalars.contains(n)) || vectors.is_empty() && scalars.is_empty() {
        return None;
    }
    [&mut vectors, &mut scalars].into_iter().for_each(|v| {
        v.sort();
        v.dedup();
    });
    // 差分 Δf(n) は、番号の式（指数の n は数）
    let counted = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(f)) if scalars.contains(f)) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| (k..e).any(|j| matches!(s.tok(j), Some(Tok::Var(n)) if n == "n"))));
    // 決めていない $\vec r$ は位置ベクトル（textbook/motions.rs）
    if counted || used.iter().any(|n| matches!(n.as_str(), "t" | "r" | "theta" | "rho" | "vec_r")) {
        return None;
    }
    // 解析器は、番号 n のある ∇(f^n) を差分と読む。指数の n は、ほかの名前にして渡す
    let power = |t: &str| if used.iter().any(|n| n == "n") { crate::basis::replaced(t, "n", &crate::views::written(EXPONENT)) } else { Some(t.to_string()) };
    let (le, re) = (read(&power(l)?)?, read(&power(r)?)?);
    let mine = |n: &String| scalars.contains(n) || vectors.contains(n);
    let laws: Vec<(String, Law)> = sheet.lines.iter().filter(|l| l.trim() != line.trim()).filter_map(|l| law(l.trim(), &read)).filter(|l| mine(&l.0)).collect();
    // Δf=g の g も、場
    for (_, law) in &laws {
        let mut right = Vec::new();
        if let Law::Laplace(e) = law {
            e.collect_vars(&mut right);
        }
        right.retain(|n| SCALARS.contains(&n.as_str()) && free(&n) && !scalars.contains(n));
        right.sort();
        right.dedup();
        scalars.extend(right);
    }
    let world = World { params: sheet.params, scalars, vectors, jets: RefCell::default(), laws };
    let (a, b) = (world.eval(&le)?, world.eval(&re)?);
    let zero = |t: &Term| t.is_zero() || crate::exact::commands::expand(t).is_zero() || matches!(vanish::decide(t, &Default::default(), &[], sheet.params), Zero::Always(_));
    let same = match (&a, &b) {
        (Val::S(a), Val::S(b)) => zero(&sub(a.clone(), b.clone())),
        (Val::V(a), Val::V(b)) => (0..3).all(|k| zero(&sub(a[k].clone(), b[k].clone()))),
        // ∇×∇f=0 の 0 は、零ベクトル
        (Val::V(v), Val::S(t)) | (Val::S(t), Val::V(v)) if zero(t) => v.iter().all(zero),
        _ => return Some(answer(Answer { kind: "ベクトルとスカラーは等しくなりません（片方の辺だけがベクトルです）".into(), latex: String::new() })),
    };
    let names = world.scalars.iter().chain(&world.vectors).map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
    if same {
        return Some(answer(Answer { kind: format!("成り立つ（真）。{}必要な回数だけ微分できる 3 変数の場なら、どんな {names} でも等しい（両辺を成分で計算して比べました）", if world.laws.is_empty() { "" } else { "条件の行を満たし、" }), latex: String::new() }));
    }
    let both = {
        let on = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v.retain(|n| world.scalars.contains(n) || world.vectors.contains(n));
            v.sort();
            v.dedup();
            v
        };
        let (p, q) = (on(&le), on(&re));
        p.len() > 1 && p == q
    };
    if !both && !deep(&le) && !deep(&re) {
        return None;
    }
    // 片側に場の無い ∇·(f∇g)=0 は、場への条件。∇·(∇×F)=1 は、どの場でも成り立たない
    let fieldless = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        !v.iter().any(|n| world.scalars.contains(n) || world.vectors.contains(n))
    };
    let never = matches!((&a, &b), (Val::S(a), Val::S(b)) if crate::exact::commands::expand(&sub(a.clone(), b.clone())).is_number());
    if (fieldless(&le) || fieldless(&re)) && !never && world.laws.is_empty() {
        return Some(answer(Answer { kind: format!("{names} への条件です。どんな {names} でも成り立つ等式ではなく、この等式を満たす {names} だけで成り立ちます"), latex: String::new() }));
    }
    // 読めない条件の行（∇·F=ρ など）があれば、「一般には偽」とは言わない
    let condition = |row: &String| {
        if law(row.trim(), &read).is_some() {
            return false;
        }
        let Some((head, _)) = row.split_once('=').filter(|_| row.trim() != text) else { return false };
        let head = head.trim();
        ["@lap", "@grad", "@div", "@rot"].iter().find_map(|w| head.strip_prefix(w)).is_some_and(|rest| {
            let name = crate::views::unwritten(rest.trim().trim_start_matches('(').trim_end_matches(')').trim());
            world.scalars.contains(&name) || world.vectors.contains(&name)
        })
    };
    if sheet.lines.iter().any(condition) {
        return None;
    }
    if !world.laws.is_empty() {
        return Some(answer(Answer { kind: format!("一般には成り立たない（偽）。条件の行を満たす {names} でも、1 つの点での値と偏導関数を選ぶと左右が違う"), latex: String::new() }));
    }
    let why = world.example(&a, &b)?;
    Some(answer(Answer { kind: format!("一般には成り立たない（偽）。{why}"), latex: String::new() }))
}
