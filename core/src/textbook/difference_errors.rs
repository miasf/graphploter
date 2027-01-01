//! 差分・数値積分の公式の誤差 $\frac{f(x+h)-2f(x)+f(x-h)}{h^2}=f''(x)+O(h^2)$・$\int_x^{x+h}f(t)\,dt=\frac h2(f(x)+f(x+h))+O(h^3)$。
//!
//! $f(x+ch)$ を、決めていない導関数の値 $f^{(j)}(x)$ を文字とするテイラー展開にして、左辺 − 右辺を $h$ の低い次数の項から比べる。
//! 誤差の次数より低い項が全部消えれば真（$f$ は必要な回数だけ微分できるものとする）。残れば、その導関数が 0 でない関数が反例。
//! $\sin$・$\cos$・$e^x$ の $\frac{\sin(x+h)-\sin(x-h)}{2h}=\cos x+O(h^2)$ も、値の文字の間の関係を入れて同じように比べる

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::open_letters::{formula, guarded, inlined};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Tok};
use crate::textbook::chance::poly::{Key, Poly};
use crate::views::set_of_sets::{matching, outside};

/// 積分の中の、$h$ の倍の文字
const TAU: &str = "τ";

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 展開する次数
const TERMS: i32 = 16;

/// $h$ の累乗ごとの係数（負の次数も）と、正しい次数の上限（その次数までの係数が正しい）
#[derive(Clone)]
struct Series {
    at: BTreeMap<i32, Poly>,
    upto: i32,
}

impl Series {
    fn of(p: Poly) -> Series {
        Series { at: if p.is_zero() { BTreeMap::new() } else { BTreeMap::from([(0, p)]) }, upto: i32::MAX }
    }

    fn cut(mut self) -> Series {
        let upto = self.upto;
        self.at.retain(|k, p| *k <= upto && !p.is_zero());
        self
    }

    fn add(&self, o: &Series, sign: i32) -> Series {
        let mut at = self.at.clone();
        for (k, p) in &o.at {
            let now = at.entry(*k).or_insert_with(|| Poly::num(Rat::ZERO));
            *now = if sign > 0 { now.add(p) } else { now.sub(p) };
        }
        Series { at, upto: self.upto.min(o.upto) }.cut()
    }

    fn low(&self) -> i32 {
        self.at.keys().next().copied().unwrap_or(0)
    }

    fn mul(&self, o: &Series) -> Option<Series> {
        let reach = |a: &Series, b: &Series| if a.upto == i32::MAX { i32::MAX } else { a.upto + b.low().min(0) };
        let upto = reach(self, o).min(reach(o, self));
        let mut at: BTreeMap<i32, Poly> = BTreeMap::new();
        for (i, p) in &self.at {
            for (j, q) in &o.at {
                if i + j <= upto {
                    let t = p.mul(q)?;
                    let now = at.entry(i + j).or_insert_with(|| Poly::num(Rat::ZERO));
                    *now = now.add(&t);
                }
            }
        }
        Some(Series { at, upto }.cut())
    }
}

struct Page<'a> {
    /// 小さくする文字
    h: String,
    sheet: &'a Sheet<'a>,
    /// 決めていない関数の名前
    free: Vec<String>,
    /// 引数を書いていない $y$・$y''$ の引数
    base: String,
    /// 展開した点の、文ごとの式
    places: std::cell::RefCell<BTreeMap<String, Expr>>,
}

/// 値の文字 $f^{(j)}(x)$ の名前
fn value(f: &str, j: u32, at: &str) -> String {
    format!("{f}|{j}|{at}")
}

/// $\sin a$・$\cos a$・$e^a$ の値の文字。$a=0$ なら数
fn symbol(f: &str, at: &str) -> Poly {
    if at == format!("{:?}", Poly::num(Rat::ZERO)) {
        return Poly::num(if f == "sin" { Rat::ZERO } else { Rat::ONE });
    }
    Poly::var(&value(f, 0, at))
}

impl Page<'_> {
    /// 残った項の係数が、文字に数を入れても 0 でないか（$\sin^2+\cos^2=1$・$e^{2x}=(e^x)^2$ の関係で消えるなら違う）
    fn stands(&self, p: &Poly) -> bool {
        let letter = |n: &str, turn: usize| -> f64 { [0.7, 1.9, 0.4][turn] + 0.37 * (n.bytes().map(usize::from).sum::<usize>() % 7) as f64 };
        (0..3usize).any(|turn| {
            let total: Option<f64> = p.0.iter().map(|(k, c)| {
                let mut v = c.to_f64().value();
                for (n, e) in k {
                    let parts: Vec<&str> = n.splitn(3, '|').collect();
                    let x = match parts.as_slice() {
                        [f @ ("sin" | "cos" | "exp"), _, at] => {
                            let a = self.places.borrow().get(*at)?.substitute(&|n| (!self.sheet.params.contains_key(n)).then(|| Expr::Num(letter(n, turn))));
                            let a = crate::discrete::complex_letters::value(&a, self.sheet.params)?.0.re;
                            match *f {
                                "sin" => a.sin(),
                                "cos" => a.cos(),
                                _ => a.exp(),
                            }
                        }
                        _ => letter(n, turn),
                    };
                    v *= x.powi(*e as i32);
                }
                Some(v)
            }).sum();
            total.is_some_and(|v| v.abs() > 1e-9)
        })
    }

    /// 文字の多項式（$h$ と関数の無い式）
    fn plain(&self, e: &Expr) -> Option<Poly> {
        let f = crate::textbook::chance::poly::read(e, &|n| {
            (n != self.h).then_some(())?;
            Some(match self.sheet.params.get(n) {
                Some(v) if v.im == 0.0 => crate::textbook::chance::poly::Frac::of(Poly::num(rat_of_literal(v.re)?)),
                Some(_) => return None,
                None => crate::textbook::chance::poly::Frac::of(Poly::var(n)),
            })
        })?;
        let d = if f.1.letters().is_empty() { f.1.eval(&|_| None)? } else { return None };
        (d != Rat::ZERO).then(|| f.0.scale(&(Rat::ONE / d)))
    }

    /// $a+ch$ の (a の文, a の式, c)
    fn place(&self, e: &Expr) -> Option<(String, Expr, Poly)> {
        let d = crate::diff::diff(e, &self.h).ok()?;
        (!d.uses_var(&self.h)).then_some(())?;
        let c = self.plain(&d)?;
        let a = e.substitute(&|n| (n == self.h).then_some(Expr::Num(0.0)));
        let key = format!("{:?}", self.plain(&a)?);
        self.places.borrow_mut().insert(key.clone(), a.clone());
        Some((key, a, c))
    }

    /// $F^{(n)}(a+ch)$ を、$F^{(n+j)}(a)$ の文字で
    fn taylor(&self, symbol: &dyn Fn(u32, &str) -> Option<Poly>, n: u32, arg: &Expr) -> Option<Series> {
        let (at, _, c) = self.place(arg)?;
        let (mut out, mut power, mut fact) = (BTreeMap::new(), Poly::num(Rat::ONE), Rat::ONE);
        let top = if c.is_zero() { 0 } else { TERMS };
        for j in 0..=top {
            if j > 0 {
                power = power.mul(&c)?;
                fact = fact / Rat::from(i64::from(j));
            }
            out.insert(j, symbol(n + j as u32, &at)?.mul(&power)?.scale(&fact));
        }
        Some(Series { at: out, upto: if c.is_zero() { i32::MAX } else { TERMS } }.cut())
    }

    /// 知っている関数の、導関数の値の文字（点 0 では数）
    fn known(f: Func) -> Option<fn(u32, &str) -> Option<Poly>> {
        Some(match f {
            Func::Sin => |j, at| Some(symbol(if j % 2 == 0 { "sin" } else { "cos" }, at).scale(&Rat::from([1, 1, -1, -1][j as usize % 4]))),
            Func::Cos => |j, at| Some(symbol(if j % 2 == 0 { "cos" } else { "sin" }, at).scale(&Rat::from([1, -1, -1, 1][j as usize % 4]))),
            Func::Exp => |_, at| Some(symbol("exp", at)),
            _ => return None,
        })
    }

    fn read(&self, e: &Expr) -> Option<Series> {
        if !e.uses_var(&self.h) && !self.free.iter().any(|f| e.uses_var(f)) {
            if let Some(p) = self.plain(e) {
                return Some(Series::of(p));
            }
        }
        Some(match e {
            Expr::Var(n) if *n == self.h => Series { at: BTreeMap::from([(1, Poly::num(Rat::ONE))]), upto: i32::MAX },
            Expr::Var(n) if self.free.contains(n) => self.taylor(&|j, at| Some(Poly::var(&value(n, j, at))), 0, &Expr::Var(self.base.clone()))?,
            Expr::Neg(a) => Series::of(Poly::num(Rat::ZERO)).add(&self.read(a)?, -1),
            Expr::Apply { name, primes, args } if self.free.contains(name) => {
                let [a] = args.as_slice() else { return None };
                self.taylor(&|j, at| Some(Poly::var(&value(name, j, at))), u32::from(*primes), a)?
            }
            Expr::Prime { name, order } if self.free.contains(name) => self.taylor(&|j, at| Some(Poly::var(&value(name, j, at))), u32::from(*order), &Expr::Var(self.base.clone()))?,
            Expr::Call(f, v) => {
                let [a] = v.as_slice() else { return None };
                self.taylor(&Page::known(*f)?, 0, a)?
            }
            Expr::Bin(BinOp::Pow, a, k) if **a == Expr::Const(Constant::E) => self.taylor(&Page::known(Func::Exp)?, 0, k)?,
            // $\int_{x+ah}^{x+bh}g(t)\,dt$: $t=x+h\tau$ と置いて、$\tau$ の累乗を積分する
            Expr::Binder { op, var, args, body } if op == "int" => {
                let [lo, hi] = args.as_slice() else { return None };
                (*var != self.h).then_some(())?;
                let ((at, start, a), (to, _, b)) = (self.place(lo)?, self.place(hi)?);
                (at == to).then_some(())?;
                let inner = bin(BinOp::Add, start, bin(BinOp::Mul, Expr::Var(self.h.clone()), Expr::Var(TAU.into())));
                let s = self.read(&body.substitute(&|n| (n == var).then(|| inner.clone())))?;
                let mut out = BTreeMap::new();
                for (k, p) in &s.at {
                    let mut total = Poly::num(Rat::ZERO);
                    for (key, c) in &p.0 {
                        let mut key = key.clone();
                        let m = key.remove(TAU).unwrap_or(0) + 1;
                        let power = |x: &Poly| (0..m).try_fold(Poly::num(Rat::ONE), |s, _| s.mul(x));
                        let gap = power(&b)?.sub(&power(&a)?).scale(&(c.clone() / Rat::from(i64::from(m))));
                        total = total.add(&gap.mul(&Poly([(key, Rat::ONE)].into()))?);
                    }
                    out.insert(k + 1, total);
                }
                Series { at: out, upto: if s.upto == i32::MAX { i32::MAX } else { s.upto + 1 } }.cut()
            }
            Expr::Bin(op, a, b) => match op {
                BinOp::Add => self.read(a)?.add(&self.read(b)?, 1),
                BinOp::Sub => self.read(a)?.add(&self.read(b)?, -1),
                BinOp::Mul => self.read(a)?.mul(&self.read(b)?)?,
                BinOp::Div => {
                    // 分母 $ch^q(1+u)$ の $\frac1{1+u}$ は等比級数
                    let d = self.read(b)?;
                    let (k, c) = d.at.iter().next()?;
                    let c = if c.letters().is_empty() { c.eval(&|_| None)? } else { return None };
                    let mut a = self.read(a)?;
                    if d.at.len() > 1 || d.upto != i32::MAX {
                        let low = Rat::ONE / c.clone();
                        let u = Series { at: d.at.iter().filter(|(j, _)| *j > k).map(|(j, p)| (j - k, p.scale(&-low.clone()))).collect(), upto: if d.upto == i32::MAX { TERMS } else { d.upto - k } };
                        let one = Series { at: BTreeMap::from([(0, Poly::num(Rat::ONE))]), upto: TERMS };
                        let (mut sum, mut power) = (one.clone(), one);
                        for _ in 0..TERMS {
                            power = power.mul(&u)?;
                            sum = sum.add(&power, 1);
                        }
                        a = a.mul(&sum)?;
                    }
                    let by = Rat::ONE / c;
                    Series { at: a.at.iter().map(|(j, p)| (j - k, p.scale(&by))).collect_tree(), upto: if a.upto == i32::MAX { i32::MAX } else { a.upto - k } }
                }
                BinOp::Pow => {
                    let n = self.plain(b)?;
                    let n: i64 = as_int(&if n.letters().is_empty() { n.eval(&|_| None)? } else { return None })?.try_into().ok()?;
                    (0..=12).contains(&n).then_some(())?;
                    let a = self.read(a)?;
                    (0..n).try_fold(Series::of(Poly::num(Rat::ONE)), |s, _| s.mul(&a))?
                }
            },
            _ => return None,
        })
    }
}

/// 右辺 $M\pm O(h^p)$ の、$O$・$o$ の字・中身・残りの文
fn error_term(r: &str) -> Option<(char, String, String)> {
    let mut found = None;
    for (k, c) in outside(r, |c| matches!(c, 'O' | 'o')) {
        let rest = r[k + 1..].trim_start();
        let lone = !r[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{' || c == '@');
        if lone && rest.starts_with('(') {
            found.is_none().then_some(())?;
            let end = r.len() - rest.len() + matching(rest)?;
            found = Some((k, c, r[r.len() - rest.len() + 1..end].to_string(), end + 1));
        }
    }
    let (k, c, inner, end) = found?;
    r[end..].trim().is_empty().then_some(())?;
    let front = r[..k].trim_end();
    let front = if front.is_empty() { "0" } else { front.strip_suffix(['+', '-'])? };
    Some((c, inner, front.to_string()))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(guarded(told(line.trim(), sheet, notes), line.trim(), sheet, &|l| formula(told(l, sheet, &mut Vec::new()))))
}

/// 2 変数の関数の差分 $\frac{u(x+h,t)-u(x,t)}h=u_x(x,t)+O(h)$ の、動かない引数を落として、1 変数の式 $\frac{u(x+h)-u(x)}h=u'(x)+O(h)$ に。
/// 引数の片方がどこでも同じ文字で、偏微分が動く方の文字だけのとき
fn one_argument(body: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(body)?;
    let usual = |v: &str| matches!(v, "f" | "g" | "u" | "v" | "w" | "phi" | "psi") && !crate::derivatives::taken(sheet, v);
    // 始まり・終わりの字句、名前、偏微分の文字と回数、引数
    let mut calls: Vec<(usize, usize, String, Vec<String>, [String; 2])> = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        let from = k;
        k += 1;
        let (name, by, open, close);
        match s.tok(from)? {
            Tok::Op(o) if o == "argat" => {
                // `@argat(@diff(x,2) u,x,t)`
                close = s.close(from + 1)?;
                let args = s.arguments(from + 1, close);
                let [head, a, b] = args.as_slice() else { return None };
                let rest = head.trim().strip_prefix("@diff")?;
                let end = matching(rest)?;
                let f = rest[end + 1..].trim();
                let (v, times) = rest[1..end].split_once(',').unwrap_or((&rest[1..end], "1"));
                usual(f).then_some(())?;
                let times: usize = times.trim().parse().ok().filter(|k| *k <= 8)?;
                calls.push((from, close, f.into(), vec![v.trim().to_string(); times], [a.trim().into(), b.trim().into()]));
                k = close + 1;
                continue;
            }
            Tok::Var(v) if usual(v) => name = v.clone(),
            _ => continue,
        }
        if s.tok(from + 1) == Some(&Tok::Sub) && s.tok(from + 2) == Some(&Tok::LParen) {
            let e = s.close(from + 2)?;
            by = s.chars(s.start(from + 3), s.start(e)).chars().filter(|c| c.is_alphabetic()).map(String::from).collect();
            open = e + 1;
        } else {
            by = Vec::new();
            open = from + 1;
        }
        (s.tok(open) == Some(&Tok::LParen)).then_some(())?;
        close = s.close(open)?;
        let args = s.arguments(open, close);
        let [a, b] = args.as_slice() else { return None };
        calls.push((from, close, name, by, [a.trim().into(), b.trim().into()]));
        k = close + 1;
    }
    let first = calls.first()?;
    let letter = |t: &str| !t.is_empty() && t.chars().all(char::is_alphabetic);
    // 動かない方
    let still = (0..2).find(|j| letter(&first.4[*j]) && calls.iter().all(|c| c.4[*j] == first.4[*j]) && calls.iter().any(|c| c.4[1 - j] != first.4[1 - j]))?;
    let mut out = String::new();
    let mut last = 0;
    for (from, close, name, by, args) in &calls {
        let at = &args[1 - still];
        // 偏微分は、動く方の文字で
        (by.is_empty() || letter(at) && by.iter().all(|v| v == at)).then_some(())?;
        out += &s.chars(last, s.start(*from));
        out += &format!("{}{}({at})", crate::generic::written(name), "'".repeat(by.len()));
        last = s.end(*close);
    }
    Some(out + &s.chars(last, s.len()))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (toward, body) = match t.strip_prefix("@toward") {
        Some(rest) => {
            let end = matching(rest)?;
            let to: String = rest[1..end].chars().filter(|c| !c.is_whitespace()).collect();
            let (h, zero) = to.split_once(',')?;
            (zero == "0").then_some(())?;
            (Some(h.to_string()), rest[end + 1..].trim())
        }
        None => (None, t),
    };
    if !body.contains("O(") && !body.contains("O (") && !body.contains("o(") && !body.contains("o (") || ["O", "o"].iter().any(|n| crate::derivatives::taken(sheet, n)) {
        return None;
    }
    let single = one_argument(body, sheet);
    let body = single.as_deref().unwrap_or(body);
    let cuts = outside(body, |c| "=<>≤≥≠∈,;⇒⇔".contains(c));
    let [(at, '=')] = cuts.as_slice() else { return None };
    let (left, right) = (body[..*at].trim(), body[at + 1..].trim());
    let (mark, of, main) = error_term(right)?;
    // 左辺にも O・o のある $o(x)+o(x)=o(x)$ は、関数の集まりの計算（`views/landau/classes.rs`）
    if Scan::new(left).is_none_or(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == "o" || v == "O") && s.tok(k + 1) == Some(&Tok::LParen))) {
        return None;
    }
    let s = Scan::new(body)?;
    // $o(x)+o(x)=o(x)$・$O(x)o(x)=o(x^2)$ は誤差の記号どうしの計算で、展開した式ではない
    if (0..s.len_tokens()).filter(|&k| matches!(s.tok(k), Some(Tok::Var(v)) if v == "o" || v == "O") && s.tok(k + 1) == Some(&Tok::LParen)).count() > 1 {
        return None;
    }
    // 誤差の中の文字が、小さくする文字
    let small = Scan::new(&of)?.names();
    let h = match (toward, small.as_slice()) {
        (Some(h), _) => h,
        (None, [h]) if h == "h" && !sheet.params.contains_key(h) => h.clone(),
        _ => return None,
    };
    (small.as_slice() == [h.clone()]).then_some(())?;
    // 括弧かプライムの付いた、決めていない名前
    let functions = sheet.functions();
    let mut free: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let open = s.after_primes(k);
        let called = s.tok(open) == Some(&Tok::LParen) && matches!(v.as_str(), "f" | "g" | "u" | "v" | "y" | "F" | "G" | "phi" | "varphi" | "psi") || open > k + 1;
        if called && *v != h && !functions.contains_key(v) && !crate::derivatives::taken(sheet, v) && !free.contains(v) {
            free.push(v.clone());
        }
    }
    let names: Vec<String> = free.iter().cloned().chain(functions.keys().cloned()).collect();
    let parse = |x: &str| crate::parser::parse_with(x, &names).ok().and_then(|e| {
        // 一覧で決めた関数は開く。決めていない関数は残す
        if free.is_empty() { inlined(&e, sheet, None) } else { Some(e) }
    });
    let (l, m, g) = (parse(left)?, parse(&main)?, parse(&of)?);
    // ほかの文字が無く、関数も無い式は、今までの道（`views/landau.rs`）で
    // 名前を付けた量 $T=\frac h2(f(0)+f(h))$ は、右辺を入れて
    let named = |e: &Expr| {
        e.substitute(&|n| {
            let by = sheet.others.iter().filter(|l| l.trim() != t).find_map(|l| l.split_once('=').filter(|(a, _)| crate::views::set_of_sets::name_of(a).as_deref() == Some(n)))?.1;
            parse(by)
        })
    };
    let (l0, m0) = (named(&l), named(&m));
    let opened = l0 != l || m0 != m;
    let (l, m) = (l0, m0);
    let mut letters = Vec::new();
    l.collect_vars(&mut letters);
    m.collect_vars(&mut letters);
    if free.is_empty() && !opened && !letters.iter().any(|n| *n != h && !sheet.params.contains_key(n)) {
        return None;
    }
    // 関数の引数に書いてある文字
    let base = std::cell::RefCell::new(String::from("x"));
    for e in [&l, &m] {
        let _ = e.rewrite(&|x| {
            if let Expr::Apply { name, args, .. } = x {
                let mut v = Vec::new();
                args.iter().for_each(|a| a.collect_vars(&mut v));
                if let Some(v) = v.into_iter().find(|v| *v != h && free.contains(name)) {
                    *base.borrow_mut() = v;
                }
            }
            None
        });
    }
    let page = Page { h: h.clone(), sheet, free: free.clone(), base: base.into_inner(), places: std::cell::RefCell::default() };
    let size = page.read(&g)?;
    let (p, _) = size.at.iter().next().filter(|(_, c)| size.at.len() == 1 && c.letters().is_empty())?;
    let gap = page.read(&l)?.add(&page.read(&m)?, -1);
    // $O(h^p)$ は p より低い項が、$o(h^p)$ は p 次までの項が消えること
    let need = if mark == 'O' { *p } else { *p + 1 };
    (need <= gap.upto.saturating_add(1)).then_some(())?;
    let left_over = gap.at.iter().find(|(k, _)| **k < need);
    if left_over.is_some_and(|(_, c)| !page.stands(c)) {
        return None;
    }
    // 残る項に、関数の値でも引数でもない文字が 1 次で足してあれば、その文字を決める行（$D(h)=D_0+O(h)$）
    if left_over.is_some_and(|(_, c)| c.0.keys().any(|k| k.len() == 1 && k.iter().all(|(n, e)| !n.contains('|') && *n != page.base && *e == 1))) {
        return None;
    }
    let h_shown = crate::expand::screen_name(&h);
    let power = |k: i32| match k {
        0 => "定数".to_string(),
        1 => h_shown.clone(),
        k => format!("{h_shown}^{k}"),
    };
    if !free.is_empty() {
        notes.push(format!("{} は、必要な回数だけ微分できるどの関数でもと読みました", free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")));
    }
    let kind = match left_over {
        None => {
            let first = gap.at.keys().next().map_or(String::new(), |k| format!("。誤差の最初の項は {} の項", power(*k)));
            format!("成り立つ（真）。テイラー展開すると、{} より低い次数の項が消えます{first}", power(need))
        }
        Some((k, c)) => {
            // その導関数が 0 でない例
            let example = free.first().and_then(|f| {
                let key: &Key = c.0.keys().next().filter(|_| c.0.len() == 1)?;
                let (n, _) = key.iter().find(|(n, e)| n.starts_with(&format!("{f}|")) && **e == 1)?;
                let j = n.split('|').nth(1)?;
                Some(format!("。{}(s) = s^{j} なら残る項が 0 になりません", crate::expand::screen_name(f)))
            });
            format!("{}成り立たない（偽）。テイラー展開すると、左辺 − 右辺に {} の項が残ります{}", if free.is_empty() { "" } else { "一般には" }, power(*k), example.unwrap_or_default())
        }
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
