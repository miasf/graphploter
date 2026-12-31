//! 決めていないスカラー場 $f,g$・ベクトル場 $\mathbf F$ の公式 $\nabla(fg)=f\nabla g+g\nabla f$・$\nabla\times(\nabla f)=0$・$\nabla\cdot(\nabla\times\mathbf F)=0$・
//! $\nabla\times(\nabla\times\mathbf F)=\nabla(\nabla\cdot\mathbf F)-\Delta\mathbf F$。
//!
//! 3 変数の場として、値と偏導関数 $f,f_x,f_{xy},\dots$ を互いに関係の無い文字とみなし（$f_{xy}=f_{yx}$）、両辺を成分で計算して比べる。
//! 差が恒等的に 0 なら、どの（必要な回数だけ微分できる）場でも成り立つ。違えば、具体的な場を入れた反例を書く。
//!
//! $\Delta u=f$・$\nabla\cdot\mathbf F=0$ のような、場についての条件かもしれない等式には「成り立たない」と言わない
//! （言うのは、両辺に同じ 2 つ以上の場があるか、演算が重なっている・積に掛かっている式だけ）

use std::cell::RefCell;

use super::{answer, taken, Answer};
use crate::eval::Params;
use crate::exact::diff::diff;
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::parser::{BinOp, Expr};
use crate::textbook::{Read, Sheet};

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

struct World<'a> {
    params: &'a Params,
    scalars: Vec<String>,
    vectors: Vec<String>,
    jets: RefCell<Vec<Jet>>,
}

fn dot(a: &[Term; 3], b: &[Term; 3]) -> Term {
    add((0..3).map(|k| mul(vec![a[k].clone(), b[k].clone()])).collect())
}

fn each(v: &[Term; 3], f: impl Fn(&Term) -> Option<Term>) -> Option<[Term; 3]> {
    Some([f(&v[0])?, f(&v[1])?, f(&v[2])?])
}

impl World<'_> {
    fn jet(&self, name: &str, part: usize, order: [u8; 3]) -> Term {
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
            out.push(mul(vec![diff(t, &s).ok()?, self.jet(&name, part, order)]));
        }
        Some(add(out))
    }

    fn laplacian(&self, t: &Term) -> Option<Term> {
        Some(add((0..3).map(|k| self.slope(&self.slope(t, k)?, k)).collect::<Option<_>>()?))
    }

    fn field(&self, name: &str) -> Option<Val> {
        if self.scalars.iter().any(|n| n == name) {
            return Some(Val::S(self.jet(name, 0, [0; 3])));
        }
        self.vectors.iter().any(|n| n == name).then(|| Val::V([0, 1, 2].map(|k| self.jet(name, k, [0; 3]))))
    }

    fn eval(&self, e: &Expr) -> Option<Val> {
        use Val::{S, V};
        Some(match e {
            Expr::Var(n) if self.field(n).is_some() => self.field(n)?,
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
                format!("{} = {}、", crate::expand::screen_name(n), k + 2)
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
            hit.set(hit.get() || nabla && matches!(args.first(), Some(Expr::Op { .. } | Expr::Bin(BinOp::Mul | BinOp::Div | BinOp::Pow, ..) | Expr::Call(..))));
        }
        None
    });
    hit.get()
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line, sheet))
}

fn told(line: &str, sheet: &Sheet) -> Option<String> {
    let text = line.trim();
    // 汎関数微分 δJ/δu は、別の段
    if text.contains("{delta}") {
        return None;
    }
    let turning = ["@div", "@rot", "@curl"].iter().any(|w| text.contains(w));
    if !turning && !["@grad", "@lap"].iter().any(|w| text.contains(w)) || text.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;,⟦[".contains(c)) && !text.contains("(x,y,z)") {
        return None;
    }
    let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let known = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t, &known).ok();
    let s = crate::generic::Scan::new(text)?;
    let used = s.names();
    let free = |n: &&String| !taken(sheet, n) && !sheet.params.contains_key(*n);
    let vector = |n: &str| n.starts_with("vec_") || turning && FIELDS.contains(&n);
    let mut vectors: Vec<String> = used.iter().filter(|n| vector(n)).filter(free).cloned().collect();
    let mut scalars: Vec<String> = used.iter().filter(|n| SCALARS.contains(&n.as_str()) || !turning && matches!(n.as_str(), "F" | "G")).filter(free).cloned().collect();
    // 決めた場が 1 つでもあれば、ほかの段で
    if used.iter().any(|n| (vector(n) || SCALARS.contains(&n.as_str())) && !vectors.contains(n) && !scalars.contains(n)) || vectors.is_empty() && scalars.is_empty() {
        return None;
    }
    [&mut vectors, &mut scalars].into_iter().for_each(|v| {
        v.sort();
        v.dedup();
    });
    // 差分 Δf(n) は、番号の式
    if used.iter().any(|n| matches!(n.as_str(), "n" | "t" | "r" | "theta" | "rho")) {
        return None;
    }
    let (le, re) = (read(l)?, read(r)?);
    let world = World { params: sheet.params, scalars, vectors, jets: RefCell::default() };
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
        return Some(answer(Answer { kind: format!("成り立つ（真）。必要な回数だけ微分できる 3 変数の場なら、どんな {names} でも等しい（両辺を成分で計算して比べました）"), latex: String::new() }));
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
    // 上に Δf=0・∇·F=0 のような条件の行があれば、「一般には偽」とは言わない
    let condition = |row: &String| {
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
    let why = world.example(&a, &b)?;
    Some(answer(Answer { kind: format!("一般には成り立たない（偽）。{why}"), latex: String::new() }))
}
