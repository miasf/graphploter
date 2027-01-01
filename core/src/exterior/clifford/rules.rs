//! クリフォード代数の決まりの行（文書 40 の EA6）: 行の形の見つけ方と、計量を解く連立方程式。
//!
//! どの始め方の行も、テンソルの関係 $\sum c_{ij}e_i\otimes e_j=c$ の並び（[`Spec`]）になり、[`System`] が $e_i^2$ と $e_ie_j+e_je_i$ を解く。
//! 値が全部決まれば計量が 1 つに決まり、足りなければ、足りない組を言う。割る関係を行から推測で補わない

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use fieldnum::canonical::Ring;
use fieldnum::exterior::clifford::Form;
use fieldnum::exterior::tensor::Tensor;

use super::super::read::{self, Def, Env, Reader, Sheet};
use super::super::say::{Names, Sign, Style};
use super::super::scalar::C;
use super::super::value::{say, Got, Halt, Kind as Shape, Ten, Value};
use super::calc::{Setting, Unnamed};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 空間の次元の上限（元は $2^n$ 個の係数を持つ）
const MOST: usize = 10;

/// 始め方
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// 生成元の決まり
    Rules,
    /// $v^2=g(v,v)$
    Square,
    /// 商 $T(V)/\langle\dots\rangle$
    Quotient,
    /// $\operatorname{Cl}(V,g)$ と書いただけ
    Bare,
}

/// 関係 1 つ: 0 になる式の文と、動くベクトルの名前
#[derive(Debug, Clone)]
struct Spec {
    text: String,
    moving: Vec<String>,
}

/// 見つけた決まり
#[derive(Debug, Clone)]
pub(super) struct Recipe {
    /// 生成元の名前を $e_1,e_2,\dots$ にそろえた、一覧の行
    pub lines: Vec<String>,
    pub by: Kind,
    pub declared: BTreeSet<usize>,
    specs: Vec<Spec>,
    pub metric: Option<String>,
    unnamed: Unnamed,
    pub n: usize,
    pub names: Names,
    /// 生成元のもとの名前（`vec_e`・`gamma`）
    base: String,
    pub algebras: Vec<String>,
    pub space: Option<String>,
    /// $v^2$ の決まりの、v の名前
    pub moving: Vec<String>,
    pub notes: Vec<String>,
    /// 決まりが読めない理由
    problem: Option<String>,
    /// 決まりの行が無いので、i, j, k を四元数の単位とした
    pub supposed: bool,
}

impl Recipe {
    pub fn setting(&self) -> Setting {
        Setting {
            names: self.names,
            metric: self.metric.clone(),
            unnamed: self.unnamed,
            n: self.n,
            form: RefCell::new(Err("計量がまだ決まっていません".into())),
            algebras: self.algebras.clone(),
            touched: Cell::new(false),
            dotted: Cell::new(false),
            imaginary: Cell::new(false),
            divided: RefCell::default(),
        }
    }

    /// 決まりの行から、計量を解く
    pub fn solve(&self, r: &Reader) -> Result<Form<C>, String> {
        if let Some(p) = &self.problem {
            return Err(p.clone());
        }
        let mut system = System::new(self.n);
        for s in &self.specs {
            for t in relations(r, s, self.n).map_err(|e| e.text())? {
                match system.add(r, &t) {
                    Status::New | Status::Implied => {}
                    Status::Conflict => return Err("決まりの行どうしが食い違っています".into()),
                    Status::Bad(why) => return Err(why),
                }
            }
        }
        if r.s.stopped() {
            return Err(Halt::Big.text());
        }
        system.form(r, self.names)
    }

    /// 並べて書いた決まり $e_ie_j=\pm e_je_i$（番号の文字は、ちがう番号）か
    pub fn soft(&self, text: &str) -> bool {
        soft(text)
    }

    /// 生成元の名前が $e$ でないとき、$e_1$ を使う行は、この代数のものでない
    pub fn foreign(&self, original: &str) -> bool {
        self.base != "vec_e" && Scan::new(&super::super::normal(original)).is_some_and(|s| s.names().iter().any(|n| read::unit(n).is_some() || n == "vec_e"))
    }

    pub fn is_generator(&self, name: &str) -> bool {
        name == "vec_e" || read::unit(name).is_some()
    }

    /// 四元数の決まりか（$i^2=j^2=k^2=ijk=-1$）
    pub fn quaternions(&self, r: &Reader) -> bool {
        self.names.triple.is_some() && self.n == 2 && r.form().is_ok_and(|f| (0..2).all(|i| r.s.rational(&f.rows[i][i]) == Some(-Rat::ONE)))
    }

    /// 生成元の並びの文
    pub fn generators(&self) -> String {
        if let Some(t) = self.names.triple.filter(|_| self.n == 1) {
            return t[0].0.into();
        }
        if let Some(t) = self.names.triple {
            return format!("{}, {}（{} = {}{}{}）", t[0].0, t[1].0, t[2].0, if self.names.minus { "−" } else { "" }, t[0].0, t[1].0);
        }
        let one = |k: usize| Style::Plain.basis(&[k], Sign::Product(self.names));
        match self.n {
            0 => String::new(),
            1 => one(0),
            2 | 3 => (0..self.n).map(one).collect::<Vec<_>>().join(", "),
            n => format!("{}, …, {}", one(0), one(n - 1)),
        }
    }

    /// 決まりの行が決めるものの名前（ほかの行を計算し直す目印）
    pub fn tag(&self) -> &str {
        match (self.by, self.names.triple) {
            (Kind::Rules, Some(t)) => t[0].0,
            (Kind::Rules, None) if self.base == "vec_e" => "e",
            (Kind::Rules, None) => &self.base,
            _ => "Cl",
        }
    }
}

// ---- 計量を解く ----

enum Status {
    New,
    Implied,
    Conflict,
    Bad(String),
}

/// $s_{ii}=e_i^2$・$s_{ij}=e_ie_j+e_je_i$（$i<j$）の連立 1 次方程式。係数は数、右辺は文字の式でもよい
struct System {
    n: usize,
    /// 掃き出した行（係数と右辺。先頭の 1 の位置は行ごとに違う）
    rows: Vec<(usize, Vec<Rat>, C)>,
}

impl System {
    fn new(n: usize) -> System {
        System { n, rows: Vec::new() }
    }

    fn at(&self, i: usize, j: usize) -> usize {
        let (i, j) = (i.min(j), i.max(j));
        i * self.n + j
    }

    fn add(&mut self, r: &Reader, t: &Tensor<C>) -> Status {
        let base = &r.s.ring.base;
        let mut row = vec![Rat::ZERO; self.n * self.n];
        let mut right = r.s.ring.zero();
        let quad = |i: usize, j: usize| t.terms.get(&vec![i, j]).cloned().unwrap_or_default();
        for (word, c) in &t.terms {
            match word[..] {
                [] => right = r.s.ring.neg(c),
                [i, j] => {
                    if i >= self.n || j >= self.n {
                        return Status::Bad(format!("{} 次元の空間に無い生成元が、決まりの中にあります", self.n));
                    }
                    if quad(i, j) != quad(j, i) {
                        return Status::Bad("クリフォード代数の決まりは、e_i e_j + e_j e_i と e_i² の値で書いてください".into());
                    }
                    let Some(q) = r.s.rational(c) else { return Status::Bad("決まりの e_i e_j の係数は、数で書いてください".into()) };
                    let k = self.at(i, j);
                    row[k] = q;
                }
                _ => return Status::Bad("クリフォード代数の決まりは、2 つの積の和が数になる形（v² = g(v,v) など）で書いてください".into()),
            }
        }
        for (p, line, c) in &self.rows {
            let f = row[*p].clone();
            if !f.is_zero() {
                let minus = base.neg(&f);
                row.iter_mut().zip(line).for_each(|(x, y)| *x = base.add(x, &base.mul(&minus, y)));
                right = r.s.ring.add(&right, &r.s.ring.mul(&r.s.ring.number(minus), c));
            }
        }
        let Some(p) = row.iter().position(|x| !x.is_zero()) else {
            return if r.s.ring.is_zero(&right) { Status::Implied } else { Status::Conflict };
        };
        let inverse = fieldnum::canonical::Field::inv(base, &row[p]);
        row.iter_mut().for_each(|x| *x = base.mul(&inverse, x));
        right = r.s.ring.mul(&r.s.ring.number(inverse), &right);
        for (_, line, c) in &mut self.rows {
            let f = line[p].clone();
            if !f.is_zero() {
                let minus = base.neg(&f);
                line.iter_mut().zip(&row).for_each(|(x, y)| *x = base.add(x, &base.mul(&minus, y)));
                *c = r.s.ring.add(c, &r.s.ring.mul(&r.s.ring.number(minus), &right));
            }
        }
        self.rows.push((p, row, right));
        Status::New
    }

    /// 全部決まっていれば計量。足りなければ、足りないもの
    fn form(&self, r: &Reader, names: Names) -> Result<Form<C>, String> {
        let one = |k: usize| Style::Plain.basis(&[k], Sign::Product(names));
        let solved = |i: usize, j: usize| {
            let p = self.at(i, j);
            self.rows.iter().find(|x| x.0 == p && x.1.iter().enumerate().all(|(k, q)| k == p || q.is_zero())).map(|x| x.2.clone())
        };
        let mut missing = Vec::new();
        let mut rows = vec![vec![r.s.ring.zero(); self.n]; self.n];
        for i in 0..self.n {
            match solved(i, i) {
                Some(c) => rows[i][i] = c,
                None => missing.push(format!("{0}² の値（{0}²=1 など）", one(i))),
            }
            for j in i + 1..self.n {
                match solved(i, j) {
                    Some(c) if r.s.ring.is_zero(&c) => {}
                    Some(c) => {
                        let half = r.s.number(&(Rat::ONE / Rat::from(crate::exact::num::Int::from(2)))).ok_or("標数 2 の体では、直交していない生成元の決まりはまだ使えません")?;
                        rows[i][j] = r.s.ring.mul(&half, &c);
                        rows[j][i] = rows[i][j].clone();
                    }
                    None => missing.push(format!("{0}{1} と {1}{0} の関係（{0}{1}=−{1}{0} など）", one(i), one(j))),
                }
            }
        }
        if missing.is_empty() {
            return Ok(Form { rows });
        }
        let more = if missing.len() > 4 { format!("、ほか {} 個", missing.len() - 4) } else { String::new() };
        missing.truncate(4);
        Err(format!("クリフォード代数の決まりが足りません。足りないもの: {}{more}", missing.join("、")))
    }
}

/// 関係の文の値（番号の文字は全部の番号、動くベクトルは成分の単項式ごと）
fn relations(r: &Reader, s: &Spec, n: usize) -> Got<Vec<Tensor<C>>> {
    let env: Env = s.moving.iter().map(|v| (v.clone(), Value::Elem(r.moving(v, n)))).collect_tree();
    let distinct = soft(&s.text);
    let old = r.free.replace(true);
    let out = (|| {
        let mut out = Vec::new();
        for (at, inner) in r.every_index(&s.text, &env, Some(n))? {
            if distinct && at.windows(2).any(|w| w[0].1 == w[1].1) {
                continue;
            }
            let v = r.text(&s.text, &inner)?;
            let Some(x) = Ten::of(&v, &r.s) else { return say("決まりの行は、積と数だけの等式で書いてください") };
            let mut parts: BTreeMap<_, Tensor<C>> = BTreeMap::new();
            for (word, c) in &x.x.terms {
                for (m, rest) in c.split(|v| r.s.moves(v)) {
                    parts.entry(m).or_default().put(&r.s.ring, word.clone(), rest);
                }
            }
            out.extend(parts.into_values());
        }
        Ok(out)
    })();
    r.free.set(old);
    out
}

// ---- 行の形 ----

/// 括弧の外のコンマで分けた等式を、`a=b=c` なら隣どうしに
pub(super) fn pieces(line: &str) -> Vec<String> {
    let Some(s) = Scan::new(line) else { return vec![line.into()] };
    let mut out = Vec::new();
    let mut from = 0;
    let mut depth = 0i32;
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
            Some(Tok::Comma) if depth == 0 => {
                out.push(s.chars(from, s.start(k)).trim().to_string());
                from = s.end(k);
            }
            _ => {}
        }
    }
    out.push(s.chars(from, s.len()).trim().to_string());
    out
}

/// 等式の連なり `a=b=c` の辺（括弧の外の `=` で分ける。ほかの関係があれば None）
fn sides(text: &str) -> Option<Vec<String>> {
    let s = Scan::new(text)?;
    let mut out = Vec::new();
    let (mut from, mut depth) = (0, 0i32);
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
            Some(Tok::Rel(Rel::Eq)) if depth == 0 => {
                out.push(s.chars(from, s.start(k)).trim().to_string());
                from = s.end(k);
            }
            Some(Tok::Rel(_) | Tok::Sym('≠' | '∈' | '∉' | '≅' | '⇔' | '⇒' | '∣')) if depth == 0 => return None,
            _ => {}
        }
    }
    out.push(s.chars(from, s.len()).trim().to_string());
    (out.len() > 1 && out.iter().all(|t| !t.is_empty())).then_some(out)
}

const GREEK: [&str; 24] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "omicron", "pi", "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega",
];

/// 番号の付いた名前 1 つ
#[derive(Debug, Clone, PartialEq)]
struct Unit {
    /// 字句の範囲
    at: (usize, usize),
    base: String,
    /// 番号の文（数か文字）
    index: String,
}

impl Unit {
    fn number(&self) -> Option<usize> {
        self.index.parse().ok()
    }
}

/// 字句 `k` から始まる、番号の付いた名前 `e_1`・`{gamma}_(i)`・`{gamma_mu}`
fn unit_at(s: &Scan, k: usize) -> Option<Unit> {
    let Some(Tok::Var(v)) = s.tok(k) else { return None };
    let same = |b: &str| if b == "e" { "vec_e".to_string() } else { b.to_string() };
    if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
        let close = s.close(k + 2)?;
        let index = s.chars(s.start(k + 3), s.start(close)).trim().to_string();
        return (close == k + 4).then(|| Unit { at: (k, close + 1), base: same(v), index });
    }
    if let Some((b, m)) = v.split_once('_') {
        if GREEK.contains(&m) && (GREEK.contains(&b) || b.chars().count() == 1) {
            return Some(Unit { at: (k, k + 1), base: same(b), index: format!("{{{m}}}") });
        }
    }
    let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
    (!base.is_empty() && base.len() < v.len()).then(|| Unit { at: (k, k + 1), base: same(base.trim_end_matches('_')), index: v[base.len()..].into() })
}

fn units(s: &Scan) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        match unit_at(s, k) {
            Some(u) => {
                k = u.at.1;
                out.push(u);
            }
            None => k += 1,
        }
    }
    out
}

/// 同じ名前の生成元 2 つの積（並べ書きと 2 乗）
fn products(s: &Scan) -> Vec<(Unit, Unit)> {
    let all = units(s);
    let mut out: Vec<(Unit, Unit)> = all.windows(2).filter(|w| w[0].at.1 == w[1].at.0 && w[0].base == w[1].base).map(|w| (w[0].clone(), w[1].clone())).collect();
    out.extend(all.iter().filter(|u| square(s, u.at.1)).map(|u| (u.clone(), u.clone())));
    out
}

/// 字句 `k` から `^(2)` か
fn square(s: &Scan, k: usize) -> bool {
    s.tok(k) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 2) == Some(&Tok::Num(2.0)) && s.tok(k + 3) == Some(&Tok::RParen)
}

/// 生成元の決まりかもしれない行の、生成元の名前。$e$ のほかの名前は、$X_iX_j$ と $X_jX_i$ の両方がある行だけ（数の $a_1^2=1$ と区別する）
fn generator(line: &str) -> Option<String> {
    if !line.contains('=') || line.contains(['⦃', '⟦', '∧', '⊗', '…']) || line.starts_with("@arrow") {
        return None;
    }
    let s = Scan::new(line)?;
    let all = products(&s);
    let swapped = |b: &str| all.iter().any(|(p, q)| p.base == b && p.index != q.index && all.iter().any(|(x, y)| x.base == b && x.index == q.index && y.index == p.index));
    let base = all.iter().map(|p| p.0.base.clone()).find(|b| b == "vec_e" || swapped(b))?;
    // `R=1+e_1e_2` は、値に名前を付ける行
    let named = matches!(read::definition(line), Some((n, _)) if n != base && read::unit(&n).is_none());
    (!named).then_some(base)
}

/// 番号の文字の $X_iX_j=\pm X_jX_i$ だけの等式か
pub(super) fn soft(text: &str) -> bool {
    let Some(s) = Scan::new(text) else { return false };
    let all = products(&s);
    let [(a, b), (c, d)] = all.as_slice() else { return false };
    let covered: usize = all.iter().map(|(p, q)| q.at.1 - p.at.0).sum();
    let rest = (0..s.len_tokens()).filter(|k| !matches!(s.tok(*k), Some(Tok::LParen | Tok::RParen | Tok::Minus | Tok::Plus | Tok::Rel(_)))).count();
    let inside: usize = all.iter().map(|(p, q)| (p.at.0..q.at.1).filter(|k| !matches!(s.tok(*k), Some(Tok::LParen | Tok::RParen))).count()).sum();
    // X_iX_j+X_jX_i=0 の 0 も
    let zeros = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Num(0.0))).count();
    covered > 0 && rest - zeros == inside && a.index == d.index && b.index == c.index && a.index != b.index && a.number().is_none() && b.number().is_none()
}

/// 番号の文字で書いた決まりの行の、生成元の名前と番号の文字
pub(super) fn lettered_rule(line: &str) -> Option<(String, Vec<String>)> {
    let base = generator(line)?;
    let s = Scan::new(line)?;
    let mut letters: Vec<String> = Vec::new();
    for u in units(&s).into_iter().filter(|u| u.base == base) {
        if u.number().is_some() {
            return None;
        }
        let l = u.index.trim_matches(['{', '}']).to_string();
        if !letters.contains(&l) {
            letters.push(l);
        }
    }
    (!letters.is_empty()).then_some((base, letters))
}

/// 番号の文字に数を入れた行。`at` は文字・生成元の番号・計量の行列の番号（1 から）
pub(super) fn numbered(line: &str, head: &str, at: &[(&str, usize, usize)]) -> Option<String> {
    let s = Scan::new(line)?;
    let base = if head == "e" { "vec_e" } else { head };
    let of = |l: &str| at.iter().find(|x| x.0 == l.trim_matches(['{', '}']));
    let name = |n: usize| if head.chars().count() == 1 { format!("{head}_{n}") } else { format!("{{{head}}}_{n}") };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        if let Some(u) = unit_at(&s, k).filter(|u| u.base == base) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!(" {} ", name(of(&u.index)?.1)));
            from = s.end(u.at.1 - 1);
            k = u.at.1;
            continue;
        }
        match s.tok(k) {
            Some(Tok::Op(o)) if o == "pointmass" => {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str("@cdiff");
                from = s.start(k + 1);
            }
            Some(Tok::Var(v)) => {
                if let Some(x) = of(v) {
                    out.push_str(&s.chars(from, s.start(k)));
                    out.push_str(&format!(" {} ", x.2));
                    from = s.end(k);
                }
            }
            _ => {}
        }
        k += 1;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// $v^2=g(v,v)$ の形の行
#[derive(Debug)]
struct Squared {
    vars: Vec<String>,
    metric: Option<String>,
    space: Option<String>,
    text: String,
}

fn squared(line: &str) -> Option<Squared> {
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let (mut a, mut vars, mut space) = (0, Vec::new(), None);
    while s.tok(a) == Some(&Tok::Op("forall".into())) {
        let close = s.close(a + 1)?;
        let (Some(Tok::Var(v)), Some(Tok::Sym('∈'))) = (s.tok(a + 2), s.tok(a + 3)) else { return None };
        vars.push(v.clone());
        space = Some(s.chars(s.start(a + 4), s.start(close)).trim().to_string());
        a = close + 1;
        if s.tok(a) == Some(&Tok::Comma) {
            a += 1;
        }
    }
    let body = if a < n { s.from(a) } else { return None };
    let [left, right] = &sides(&body)?[..] else { return None };
    for (l, r) in [(left, right), (right, left)] {
        let (p, q) = (Scan::new(l)?, Scan::new(r)?);
        let name = |s: &Scan, k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None };
        let Some(v) = name(&p, 0) else { continue };
        let args: Vec<String> = match p.len_tokens() {
            5 if square(&p, 1) => vec![v.clone(), v.clone()],
            2 if name(&p, 1) == Some(v.clone()) => vec![v.clone(), v.clone()],
            // uv+vu=2g(u,v)
            5 if p.tok(2) == Some(&Tok::Plus) && name(&p, 1).is_some_and(|u| u != v) && name(&p, 3) == name(&p, 1) && name(&p, 4) == Some(v.clone()) => vec![v.clone(), name(&p, 1)?],
            _ => continue,
        };
        if args.iter().any(|v| v.chars().count() != 1 || vars.is_empty() && matches!(v.as_str(), "x" | "y" | "z")) || !vars.is_empty() && !args.iter().all(|v| vars.contains(v)) {
            continue;
        }
        let text = format!("({l})-({r})");
        let mut own = args.clone();
        own.dedup();
        // 右辺: 数の倍と g(v,v)・q(v) だけ
        let call = (0..q.len_tokens()).find(|k| name(&q, *k).is_some() && q.tok(k + 1) == Some(&Tok::LParen));
        if let Some(k) = call {
            let close = q.close(k + 1)?;
            let given = q.arguments(k + 1, close);
            let other = |j: usize| j >= k && j <= close || matches!(q.tok(j), Some(Tok::Num(_) | Tok::Minus | Tok::Star | Tok::LParen | Tok::RParen | Tok::Slash));
            let fits = given == args || given.len() == 1 && own.len() == 1 && given[0] == args[0];
            if fits && (0..q.len_tokens()).all(other) && !args.contains(&name(&q, k)?) {
                return Some(Squared { vars: own, metric: name(&q, k), space, text });
            }
            continue;
        }
        // ∀v∈V の |v|^2・v·v
        let standard = |r: &str| [format!("abs({v})^(2)"), format!("{v}*{v}"), format!("@dot({v},{v})")].contains(&r.replace(' ', ""));
        if space.is_some() && own.len() == 1 && standard(r.trim_start().trim_start_matches('-')) {
            return Some(Squared { vars: own, metric: None, space, text });
        }
    }
    None
}

/// 3 文字の決まり $i^2=j^2=k^2=ijk=-1$
#[derive(Debug)]
struct Triple {
    letters: [String; 3],
    minus: bool,
    /// $a^2$・$b^2$ の値の文
    squares: [String; 2],
}

fn triple(line: &str) -> Option<Triple> {
    if !line.contains("^(2)") || line.contains(['_', '@', '⦃']) {
        return None;
    }
    let mut values: BTreeMap<Vec<String>, Rat> = BTreeMap::new();
    for p in pieces(line) {
        let all = sides(&p)?;
        let (mut words, mut number) = (Vec::new(), None);
        for t in &all {
            let s = Scan::new(t)?;
            let name = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()).filter(|v| v.chars().count() == 1) } else { None };
            match (s.len_tokens(), s.tok(0)?) {
                (1, Tok::Num(q)) => number = Some(crate::exact::num::rat_of_literal(*q)?),
                (2, Tok::Minus) => number = Some(-if let Some(Tok::Num(q)) = s.tok(1) { crate::exact::num::rat_of_literal(*q)? } else { return None }),
                (5, _) if square(&s, 1) => words.push(vec![name(0)?; 2]),
                (3, _) => words.push(vec![name(0)?, name(1)?, name(2)?]),
                _ => return None,
            }
        }
        words.into_iter().try_for_each(|w| values.insert(w, number.clone()?).map_or(Some(()), |_| None))?;
    }
    let letters: Vec<String> = values.keys().find(|w| w.len() == 3)?.clone();
    if values.len() != 4 || letters.iter().collect::<BTreeSet<_>>().len() != 3 {
        return None;
    }
    let of = |l: &String| values.get(&vec![l.clone(); 2]).cloned();
    let (a, b, c, d) = (of(&letters[0])?, of(&letters[1])?, of(&letters[2])?, values.get(&letters)?.clone());
    // abc = d から c = (c²/d) ab。ab·ab = d²/c² なので、ba = −ab となるのは d² = −a²b²c² のとき
    if [&a, &b, &c, &d].iter().any(|q| q.is_zero()) || d.clone() * d.clone() != -(a.clone() * b.clone() * c.clone()) {
        return None;
    }
    let scale = c / d;
    let minus = scale == -Rat::ONE;
    if !minus && scale != Rat::ONE {
        return None;
    }
    Some(Triple { letters: letters.try_into().ok()?, minus, squares: [Style::Engine.rat(&a), Style::Engine.rat(&b)] })
}

/// 生成元 1 つの決まり $j^2=1$（分解型複素数）・$\varepsilon^2=0$（双対数）: 文字と、2 乗の値の文
fn single(line: &str) -> Option<(String, String)> {
    let s = Scan::new(line).filter(|s| s.tok(5) == Some(&Tok::Rel(Rel::Eq)) && square(s, 1))?;
    let Some(Tok::Var(v)) = s.tok(0) else { return None };
    let value = match (s.len_tokens(), s.tok(6)?) {
        (7, Tok::Num(q)) => crate::exact::num::rat_of_literal(*q)?,
        (8, Tok::Minus) => match s.tok(7)? {
            Tok::Num(q) => -crate::exact::num::rat_of_literal(*q)?,
            _ => return None,
        },
        _ => return None,
    };
    let letter = v.chars().count() == 1 || GREEK.contains(&v.as_str()) || v == "varepsilon";
    (letter && !matches!(v.as_str(), "x" | "y" | "z" | "w" | "i" | "e" | "t")).then(|| (v.clone(), Style::Engine.rat(&value)))
}

/// $j^2=1$ の $j$ を、数でなく生成元と読むか。$j\ne\pm1$・$\varepsilon\ne0$ と書いてあるか、そう書く習わしの文字（数の $a^2=1$ と区別する）
fn beyond_numbers(lines: &[String], letter: &str) -> bool {
    matches!(letter, "j" | "epsilon" | "varepsilon")
        || lines.iter().filter_map(|l| Scan::new(l)).any(|s| matches!(s.tok(0), Some(Tok::Var(v)) if v == letter) && matches!(s.tok(1), Some(Tok::Sym('≠'))))
}

/// 決まりの行を書かずに $i,j,k$ を四元数の単位として使った一覧か（$pjp^{-1}=k$・$ij=k$）。$j,k$ を数の文字と読むと、どれも偽になる。
/// $p=1+2i+3j$ のように、数と単位の和で決めた行も、そう読む印（数の無い $2i+3j$ はベクトルの書き方でもあるので、印にしない）。
/// 添字・$\sum$ の番号・関数の引数の $j,k$ のある一覧と、外積・内積の印のある一覧（$i\times j=k$ はベクトル）は違う
pub(super) fn units_only(lines: &[String]) -> bool {
    const UNITS: [&str; 3] = ["i", "j", "k"];
    // $p,q\in\mathbb H$ の行は、宣言
    let lines: Vec<&String> = lines.iter().filter(|l| !l.split_once('∈').is_some_and(|(_, s)| s.trim() == "{vec_H}")).collect();
    if !lines.iter().any(|l| l.contains(['j', 'k']) && l.contains('=')) || lines.iter().any(|l| l.contains(['×', '·', '⟦', '∈', '…']) || l.contains("vec_")) {
        return false;
    }
    let (mut seen, mut evidence, mut summed) = (BTreeSet::new(), false, false);
    let mut pairs: BTreeSet<(String, String)> = BTreeSet::new();
    for s in lines.iter().filter_map(|l| Scan::new(l)) {
        let unit = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { UNITS.contains(&v.as_str()).then(|| v.clone()) } else { None };
        let places: Vec<usize> = (0..s.len_tokens()).filter(|k| unit(*k).is_some()).collect();
        if places.is_empty() {
            continue;
        }
        let bound = s.bound(&|_| false);
        let argument = |k: usize| s.around(k).iter().any(|o| *o > 0 && (s.tok(o - 1) == Some(&Tok::Sub) || s.arguments(*o, s.close(*o).unwrap_or(k)).len() > 1)) || k > 0 && s.tok(k - 1) == Some(&Tok::Sub);
        if places.iter().any(|k| argument(*k) && unit(*k).as_deref() != Some("i")) || UNITS.iter().any(|u| bound.contains(*u)) {
            return false;
        }
        // k = 3・f(k) = …・K_j は、数の文字
        if places.iter().any(|k| *k == 0 && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) || s.tok(k + 1) == Some(&Tok::Sub)) {
            return false;
        }
        let definition = matches!((s.tok(0), s.tok(1)), (Some(Tok::Var(_)), Some(Tok::Rel(Rel::Eq))));
        seen.extend(places.iter().filter_map(|k| unit(*k)));
        summed |= definition && scalar_and_units(&s, &unit);
        for k in &places {
            if let (Some(a), Some(b)) = (unit(*k), unit(k + 1)) {
                pairs.insert((a, b));
            }
            // q i q^{-1}
            let conjugated = *k > 0 && matches!((s.tok(k - 1), s.tok(k + 1)), (Some(Tok::Var(a)), Some(Tok::Var(b))) if a == b && s.tok(k + 2) == Some(&Tok::Caret) && s.tok(k + 4) == Some(&Tok::Minus));
            evidence |= !definition && conjugated;
        }
        evidence |= !definition && (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::RParen) && s.tok(k + 1) == Some(&Tok::LParen)) && UNITS.iter().all(|u| places.iter().any(|k| unit(*k).as_deref() == Some(u)));
        evidence |= !definition && s.find_outside(|t| *t == Tok::Rel(Rel::Eq)).is_some() && places.windows(2).any(|w| w[1] == w[0] + 1 && unit(w[0]) != unit(w[1]));
    }
    let both = pairs.iter().any(|(a, b)| a != b && pairs.contains(&(b.clone(), a.clone())));
    summed || evidence && (seen.len() == 3 || both)
}

/// 決める行の右辺が、数の項 1 つ以上と、単位の項の和か（$1+2i+3j$・$a+bi+cj+dk$）。係数に文字があれば、単位は 3 つとも要る
fn scalar_and_units(s: &Scan, unit: &dyn Fn(usize) -> Option<String>) -> bool {
    let (mut found, mut scalar, mut lettered) = (BTreeSet::new(), false, false);
    let mut term: Vec<usize> = Vec::new();
    for k in 2..=s.len_tokens() {
        match s.tok(k) {
            None | Some(Tok::Plus | Tok::Minus) => {
                if let Some((last, rest)) = term.split_last() {
                    if rest.iter().any(|j| unit(*j).is_some()) {
                        return false;
                    }
                    lettered |= term.iter().any(|j| matches!(s.tok(*j), Some(Tok::Var(_))) && unit(*j).is_none());
                    match unit(*last) {
                        Some(u) => drop(found.insert(u)),
                        None => scalar = true,
                    }
                } else if k > 2 {
                    return false;
                }
                term.clear();
            }
            Some(Tok::Num(_) | Tok::Var(_) | Tok::Star | Tok::Slash) => term.push(k),
            _ => return false,
        }
    }
    scalar && found.len() >= if lettered { 3 } else { 2 }
}

/// 商の行 `T(V)/{ideal}(関係∣v∈V)`
#[derive(Debug)]
struct Divided {
    /// `T(V)` の V か、自由な代数の生成元の数
    space: Result<String, usize>,
    relations: Vec<String>,
    vars: Vec<String>,
    metric: Option<String>,
}

fn divided(line: &str) -> Option<Divided> {
    if !line.contains("{ideal}") {
        return None;
    }
    let s = Scan::new(line)?;
    let k = s.uses(read::IDEAL).next().filter(|k| *k > 3 && s.tok(k - 1) == Some(&Tok::Slash) && s.tok(k - 2) == Some(&Tok::RParen))?;
    let open = (0..k - 2).rev().find(|j| s.close(*j) == Some(k - 2))?;
    let space = match s.tok(open.checked_sub(1)?)? {
        Tok::Var(t) if t == "T" => Ok(s.chars(s.start(open + 1), s.start(k - 2)).trim().to_string()),
        Tok::Var(t) if t == "freealgebra" => Err(s.arguments(open, k - 2).len()),
        _ => return None,
    };
    let close = s.close(k + 1)?;
    let bar = (k + 2..close).find(|j| s.tok(*j) == Some(&Tok::Sym('∣')));
    let end = bar.unwrap_or(close);
    let relations = Scan::new(&format!("({})", s.chars(s.start(k + 2), s.start(end))))?;
    let relations = relations.arguments(0, relations.len_tokens() - 1);
    let mut vars: Vec<String> = Vec::new();
    let mut metric = None;
    let mut put = |v: &String| if !vars.contains(v) && read::unit(v).is_none() && v != "vec_e" { vars.push(v.clone()) };
    for j in k + 2..close {
        let Some(Tok::Var(v)) = s.tok(j) else { continue };
        if bar.is_some_and(|b| j > b) {
            if (j + 1..close).any(|m| s.tok(m) == Some(&Tok::Sym('∈'))) {
                put(v);
            }
        } else if s.tok(j + 1) == Some(&Tok::Sym('⊗')) || s.tok(j - 1) == Some(&Tok::Sym('⊗')) {
            put(v);
        }
    }
    for j in k + 2..end {
        if let (Some(Tok::Var(g)), Some(Tok::LParen)) = (s.tok(j), s.tok(j + 1)) {
            let inner = s.close(j + 1).map(|e| s.arguments(j + 1, e)).unwrap_or_default();
            if !inner.is_empty() && inner.iter().all(|a| vars.iter().any(|v| crate::views::written(v) == *a)) && !vars.contains(g) {
                metric = Some(g.clone());
            }
        }
    }
    // 定数の項も計量も無い関係は、外積代数などの商（今までの読み）
    let constant = relations.iter().any(|t| {
        let Some(s) = Scan::new(t) else { return false };
        let mut depth = 0i32;
        let mut group = vec![false];
        // 括弧の外の + − で分けた項のうち、生成元もベクトルも無いもの
        for j in 0..s.len_tokens() {
            match s.tok(j) {
                Some(Tok::LParen) => depth += 1,
                Some(Tok::RParen) => depth -= 1,
                Some(Tok::Plus | Tok::Minus) if depth == 0 && j > 0 => group.push(false),
                Some(Tok::Var(v)) if read::unit(v).is_some() || v == "vec_e" || vars.contains(v) => *group.last_mut().unwrap_or(&mut false) = true,
                _ => {}
            }
        }
        group.contains(&false)
    });
    (metric.is_some() || constant).then_some(Divided { space, relations, vars, metric })
}

/// `@cl (V,g)` の引数
fn algebra(line: &str) -> Option<Vec<String>> {
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| s.tok(*k) == Some(&Tok::Op("cl".into())) && s.tok(k + 1) == Some(&Tok::LParen))?;
    let args = s.arguments(k + 1, s.close(k + 1)?);
    let asked = k > 0 && s.tok(k - 1) == Some(&Tok::Op("dim".into()));
    // 1 つの引数の Cl(A) は集合の閉包。dim Cl(V) だけは代数
    (args.len() == 2 || asked && args.len() == 1).then_some(args)
}

/// 決まりの行の形をしているか（一覧を見ない、字句だけの見分け）
pub(super) fn shaped(line: &str) -> bool {
    let line = super::super::normal(line);
    generator(&line).is_some() || squared(&line).is_some() || triple(&line).is_some() || single(&line).is_some()
}

// ---- 一覧から決まりを見つける ----

fn fixed(text: &str) -> &'static str {
    thread_local! {
        static KEPT: RefCell<BTreeSet<&'static str>> = const { RefCell::new(BTreeSet::new()) };
    }
    KEPT.with(|k| {
        if let Some(t) = k.borrow().get(text) {
            return *t;
        }
        let t: &'static str = Box::leak(text.to_string().into_boxed_str());
        k.borrow_mut().insert(t);
        t
    })
}

/// 生成元 `base` を $e$ に、番号を 1 からにした行。`first` は、もとの初めの番号
fn renamed(line: &str, base: &str, first: usize, sheet: &Sheet) -> String {
    let Some(s) = Scan::new(line) else { return line.into() };
    let (mut out, mut from) = (String::new(), 0);
    let mut put = |out: &mut String, a: usize, b: usize, text: String| {
        out.push_str(&s.chars(from, a));
        out.push_str(&text);
        from = b;
    };
    let relation = products(&s).iter().any(|p| p.0.base == base);
    let mut k = 0;
    while k < s.len_tokens() {
        if let Some(u) = unit_at(&s, k).filter(|u| u.base == base) {
            let index = u.number().map_or(u.index.clone(), |d| (d + 1 - first).to_string());
            put(&mut out, s.start(k), s.end(u.at.1 - 1), format!("{{vec_e}}_({index})"));
            k = u.at.1;
            continue;
        }
        match s.tok(k) {
            // δ_{μν}
            Some(Tok::Op(o)) if o == "pointmass" && relation && s.close(k + 1) == Some(k + 4) => {
                let names = [s.tok(k + 2), s.tok(k + 3)].map(|t| if let Some(Tok::Var(v)) = t { format!("{{{v}}}") } else { String::new() });
                put(&mut out, s.start(k), s.end(k + 4), format!("@cdiff({}{})", names[0], names[1]));
                k += 4;
            }
            // 単位行列 I は、代数では 1
            Some(Tok::Var(v)) if relation && v == "I" && !sheet.defs.contains_key("I") && !sheet.params.contains_key("I") => put(&mut out, s.start(k), s.end(k), "1".into()),
            _ => {}
        }
        k += 1;
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 3 文字の決まりの i・j・k を、$e_1$・$e_2$・$\pm e_1e_2$ に
fn lettered(line: &str, t: &Triple) -> String {
    let Some(s) = Scan::new(line) else { return line.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        // 添字の中の i は番号
        let index = s.around(k).iter().any(|o| *o > 0 && s.tok(o - 1) == Some(&Tok::Sub));
        let Some(at) = t.letters.iter().position(|l| l == v).filter(|_| !index) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(match (at, t.minus) {
            (0, _) => "{vec_e}_(1)",
            (1, _) => "{vec_e}_(2)",
            (_, false) => "({vec_e}_(1){vec_e}_(2))",
            _ => "(-{vec_e}_(1){vec_e}_(2))",
        });
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 空間の文の次元
fn dimension(sheet: &Sheet, text: &str) -> Option<usize> {
    match Reader::new(sheet, super::super::Field::R, None).text(text, &Env::new()) {
        Ok(Value::Space(s)) if s.kind == Shape::Base => Some(s.n),
        _ => None,
    }
}

/// 一覧のほかの行から分かる次元: 計量の大きさ・決めた空間・決めたベクトル・計量の式の成分の番号
fn elsewhere(sheet: &Sheet, metric: Option<&str>) -> Option<usize> {
    let r = Reader::new(sheet, super::super::Field::R, None);
    if let Some(Def::Value(body)) = metric.and_then(|m| sheet.defs.get(m)) {
        let s = Scan::new(body)?;
        if matches!(s.tok(0), Some(Tok::Var(d)) if d == "diag") {
            return s.close(1).map(|e| s.arguments(1, e).len());
        }
        if let Ok(Value::Map(m)) = r.text(body, &Env::new()) {
            return m.matrix().map(|m| m.cols);
        }
    }
    if let [only] = sheet.spaces.as_slice() {
        if let Some(n) = dimension(sheet, only) {
            return Some(n);
        }
    }
    let sizes: BTreeSet<usize> = sheet
        .defs
        .values()
        .filter_map(|d| if let Def::Value(b) = d { Some(b) } else { None })
        .filter(|b| !b.contains("e_") && b.trim_start().starts_with(['(', '⟦']))
        .filter_map(|b| if let Ok(Value::Elem(e)) = r.text(b, &Env::new()) { e.dim.filter(|_| e.is_degree(1)) } else { None })
        .collect();
    if sizes.len() == 1 {
        return sizes.into_iter().next();
    }
    let Some(Def::Function(p, body)) = metric.and_then(|m| sheet.defs.get(m)) else { return None };
    let s = Scan::new(body)?;
    let top = s.names().iter().filter_map(|n| p.iter().find_map(|v| n.strip_prefix(v.as_str())?.trim_start_matches('_').parse::<usize>().ok())).max();
    top.filter(|n| *n > 0)
}

/// 一覧の決まり。1 行を描くたびに一覧の全部を読むので、同じ一覧・同じスライダーの値の答えは覚えておく
pub(super) fn find(lines: &[String], params: &Params) -> Option<Recipe> {
    thread_local! {
        static KNOWN: RefCell<Vec<(String, Option<Recipe>)>> = const { RefCell::new(Vec::new()) };
    }
    let values: BTreeSet<_> = params.iter().map(|(n, v)| (n, v.re.to_bits(), v.im.to_bits())).collect();
    let key = crate::timing::digest(&[&lines, &values]);
    if let Some(r) = KNOWN.with(|k| k.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return r;
    }
    let r = found(lines, params);
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= 16 {
            k.remove(0);
        }
        k.push((key, r.clone()));
    });
    r
}

fn found(lines: &[String], params: &Params) -> Option<Recipe> {
    let sheet = Sheet::new(lines.to_vec(), params);
    let free = |n: &str| !sheet.defs.contains_key(n) && !params.contains_key(n);
    let empty = Recipe {
        lines: lines.to_vec(),
        by: Kind::Bare,
        declared: BTreeSet::new(),
        specs: Vec::new(),
        metric: None,
        unnamed: Unnamed::Standard,
        n: 0,
        names: Names::E,
        base: "vec_e".into(),
        algebras: Vec::new(),
        space: None,
        moving: Vec::new(),
        notes: Vec::new(),
        problem: None,
        supposed: false,
    };
    let top = |lines: &[String]| lines.iter().filter_map(|l| Scan::new(l)).flat_map(|s| s.names()).filter_map(|n| read::unit(&n)).max();
    let bounded = |mut r: Recipe| {
        if r.n > MOST {
            r.problem = Some(format!("{} 次元の空間のクリフォード代数は大きすぎます（{MOST} 次元まで計算します）", r.n));
            r.n = MOST;
        }
        r
    };
    // 商の行
    if let Some((k, d)) = lines.iter().enumerate().find_map(|(k, l)| divided(l).map(|d| (k, d))) {
        let n = match &d.space {
            Err(n) => Some(*n),
            Ok(v) => dimension(&sheet, v),
        };
        let mut algebras: Vec<String> = read::definition(&lines[k]).map(|x| x.0).into_iter().collect();
        algebras.retain(|a| a != read::LAMBDA);
        let problem = n.is_none().then(|| format!("空間 {0} の次元が決まっていません。{0}=ℝ^2 のような行を足してください", d.space.clone().unwrap_or("V".into())));
        let specs = d.relations.iter().map(|t| Spec { text: format!("({t})-0"), moving: d.vars.clone() }).collect();
        return Some(bounded(Recipe { by: Kind::Quotient, declared: BTreeSet::from([k]), specs, metric: d.metric, n: n.unwrap_or(2), algebras, space: d.space.ok(), problem, ..empty }));
    }
    let rules = rules(lines, &sheet);
    // v² の決まり。計量が決めてあるか、ベクトル・空間の行があるときだけ（数の v² = … と区別する）
    let square = lines.iter().enumerate().filter_map(|(k, l)| squared(l).map(|s| (k, s))).find(|(_, s)| {
        let vectors = s.vars.iter().all(|v| !params.contains_key(v) && match sheet.defs.get(v) {
            None => true,
            Some(Def::Value(b)) => matches!(Reader::new(&sheet, super::super::Field::R, None).text(b, &Env::new()), Ok(Value::Elem(e)) if e.is_degree(1)),
            _ => false,
        });
        let metric = s.metric.as_ref().is_none_or(|m| free(m) || params.get(m).is_some_and(|v| v.re == 0.0) || matches!(sheet.defs.get(m), Some(Def::Value(_) | Def::Function(..))));
        // ∀z∈ℂ, z²=|z|² は数の文。2 次元以上の空間を動くときだけ
        let space = s.space.as_ref().is_none_or(|v| dimension(&sheet, v).is_some_and(|n| n >= 2) && !v.trim().starts_with('ℂ'));
        vectors && metric && space
    });
    if let Some((k, s)) = square {
        let unnamed = s.metric.as_ref().is_some_and(|m| free(m));
        let n = s.space.as_ref().and_then(|v| dimension(&sheet, v)).or_else(|| elsewhere(&sheet, s.metric.as_deref())).or_else(|| top(lines));
        // 計量を決めていないのに、上の行で生成元の決まりがそろっていれば、g はその決まりから読む
        let settled = unnamed && rules.as_ref().is_some_and(|r| r.problem.is_none() && r.n >= n.unwrap_or(0) && r.declared.first().is_some_and(|j| *j < k));
        if let (Some(n), false) = (n, settled) {
            let recipe = bounded(Recipe { by: Kind::Square, declared: BTreeSet::from([k]), specs: vec![Spec { text: s.text, moving: s.vars.clone() }], metric: s.metric, n, space: s.space, moving: s.vars, ..empty.clone() });
            // g(u,v) が双線型でなければ（g(x,y)=x+y など）、クリフォードの決まりではない
            let sheet = Sheet::new(recipe.lines.clone(), params);
            let r = super::reader(&recipe, &sheet);
            let known = r.form().is_ok() || recipe.space.is_some() || recipe.problem.is_some();
            drop(r);
            if known {
                return Some(recipe);
            }
        }
    }
    if rules.is_some() {
        return rules.map(bounded);
    }
    // i²=j²=k²=ijk=−1
    if let Some((k, t)) = lines.iter().enumerate().find_map(|(k, l)| triple(l).map(|t| (k, t))).filter(|(_, t)| t.letters.iter().all(|l| free(l))) {
        let shown = |l: &String| (fixed(&screen_name(l)), fixed(&crate::axioms::latex_name(l)));
        let names = Names { triple: Some([shown(&t.letters[0]), shown(&t.letters[1]), shown(&t.letters[2])]), minus: t.minus, ..Names::E };
        let spec = |text: String| Spec { text, moving: Vec::new() };
        let specs = vec![
            spec(format!("{{vec_e}}_(1)^(2)-({})", t.squares[0])),
            spec(format!("{{vec_e}}_(2)^(2)-({})", t.squares[1])),
            spec("{vec_e}_(1){vec_e}_(2)+{vec_e}_(2){vec_e}_(1)".into()),
        ];
        let l = &t.letters.clone().map(|l| screen_name(&l));
        let notes = vec![format!("{2}² と {0}{1}{2} の値から {2} = {3}{0}{1}、{1}{0} = −{0}{1} が出ます", l[0], l[1], l[2], if t.minus { "−" } else { "" })];
        return Some(Recipe { lines: lines.iter().map(|l| lettered(l, &t)).collect(), by: Kind::Rules, declared: BTreeSet::from([k]), specs, n: 2, names, base: t.letters[0].clone(), unnamed: Unnamed::Rules, notes, ..empty });
    }
    // j²=1・ε²=0
    let alone = lines.iter().enumerate().find_map(|(k, l)| single(l).map(|s| (k, s))).filter(|(_, (l, _))| free(l) && beyond_numbers(lines, l));
    if let Some((k, (letter, value))) = alone {
        let shown = (fixed(&screen_name(&letter)), fixed(&crate::axioms::latex_name(&letter)));
        let t = Triple { letters: [letter.clone(), String::new(), String::new()], minus: false, squares: Default::default() };
        let names = Names { triple: Some([shown; 3]), ..Names::E };
        let specs = vec![Spec { text: format!("{{vec_e}}_(1)^(2)-({value})"), moving: Vec::new() }];
        return Some(Recipe { lines: lines.iter().map(|l| lettered(l, &t)).collect(), by: Kind::Rules, declared: BTreeSet::from([k]), specs, n: 1, names, base: letter, unnamed: Unnamed::Rules, ..empty });
    }
    // 決まりを書かずに使った i, j, k
    if free("j") && free("k") && units_only(lines) {
        let letters = ["i", "j", "k"].map(String::from);
        let names = Names { triple: Some([("i", "i"), ("j", "j"), ("k", "k")]), minus: false, ..Names::E };
        let specs = ["{vec_e}_(1)^(2)+1", "{vec_e}_(2)^(2)+1", "{vec_e}_(1){vec_e}_(2)+{vec_e}_(2){vec_e}_(1)"].map(|t| Spec { text: t.into(), moving: Vec::new() }).into();
        let t = Triple { letters, minus: false, squares: Default::default() };
        return Some(Recipe { lines: lines.iter().map(|l| lettered(l, &t)).collect(), by: Kind::Rules, specs, n: 2, names, base: "i".into(), unnamed: Unnamed::Rules, supposed: true, ..empty });
    }
    // Cl(V,g) と書いただけの行
    let args = lines.iter().find_map(|l| algebra(l))?;
    let n = dimension(&sheet, &args[0]);
    let metric = args.get(1).and_then(|g| Scan::new(g)).filter(|s| s.len_tokens() == 1).and_then(|s| s.names().pop());
    let general = n.is_none() && sheet.spaces.iter().any(|s| *s == args[0]) || args[0].contains(['ℝ', 'ℂ', 'ℚ']);
    let problem = if args.len() == 1 {
        Some("計量 g が決まっていません。v^2=g(v,v) の行か、e_1^2=1 のような決まりの行を足してください".into())
    } else if n.is_none() && !general {
        Some(format!("空間 {0} の次元が決まっていません。{0}=ℝ^2 のような行を足してください", args[0]))
    } else {
        None
    };
    let specs = metric.iter().map(|g| Spec { text: format!("v⊗v-{}(v,v)", crate::views::written(g)), moving: vec!["v".into()] }).collect();
    Some(bounded(Recipe { specs, metric, n: n.unwrap_or(2), space: Some(args[0].clone()), problem, ..empty }))
}

/// 生成元の決まりの行を集める
fn rules(lines: &[String], sheet: &Sheet) -> Option<Recipe> {
    let own = |b: &str, line: &str| -> bool {
        // 自分で決めた e_1=(1,0)・γ_0=[…] は、生成元ではない
        let s = Scan::new(line);
        let taken = |n: &str| sheet.defs.contains_key(n) || sheet.params.contains_key(n);
        s.is_some_and(|s| units(&s).iter().filter(|u| u.base == b).all(|u| !taken(&format!("{}{}", if b == "vec_e" { "e" } else { b }, u.index)) && !taken(b)))
            && !sheet.defs.keys().any(|n| n.strip_prefix(b).is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())))
    };
    let base = lines.iter().find_map(|l| generator(l).filter(|b| own(b, l)))?;
    let scans: Vec<Scan> = lines.iter().filter_map(|l| Scan::new(l)).collect();
    let numbers: Vec<usize> = scans.iter().flat_map(units).filter(|u| u.base == base).filter_map(|u| u.number()).collect();
    let plain = if base == "vec_e" { "e".to_string() } else { screen_name(&base) };
    // 右辺の g_{μν}
    let metric = scans.iter().filter(|s| products(s).iter().any(|p| p.0.base == base)).find_map(|s| {
        (0..s.len_tokens()).find_map(|k| match (s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
            (Some(Tok::Var(g)), Some(Tok::Sub), Some(Tok::LParen)) if *g != base && s.close(k + 2) == Some(k + 5) => Some(g.clone()),
            _ => None,
        })
    });
    // 番号 0 があるか、4 次以上の計量と μ・ν の番号で書いてあれば（時空の書き方）、番号は 0 から
    let known = elsewhere(sheet, metric.as_deref());
    let greek = scans.iter().flat_map(units).any(|u| u.base == base && u.index.starts_with('{') && GREEK.contains(&u.index.trim_matches(['{', '}'])));
    let first = usize::from(!(numbers.contains(&0) || greek && base != "vec_e" && metric.is_some() && known.is_some_and(|n| n >= 4 && !numbers.contains(&n))));
    let names = Names { plain: fixed(&plain), latex: fixed(&if base == "vec_e" { "e".into() } else { crate::axioms::latex_name(&base) }), first, triple: None, minus: false };
    let lines: Vec<String> = lines.iter().map(|l| renamed(l, &base, first, sheet)).collect();
    let sheet = &Sheet::new(lines.clone(), sheet.params);
    // 決まりの候補の行の、等式ごとの関係
    let rows: Vec<(usize, Vec<Spec>)> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| generator(l).is_some_and(|b| b == "vec_e") || Scan::new(l).is_some_and(|s| !products(&s).is_empty()) && l.contains('=') && read::definition(l).is_none_or(|d| read::unit(&d.0).is_some()))
        .filter_map(|(k, l)| {
            let mut specs = Vec::new();
            for p in pieces(l) {
                let all = sides(&p)?;
                specs.extend(all.windows(2).map(|w| Spec { text: format!("({})-({})", w[0], w[1]), moving: Vec::new() }));
            }
            Some((k, specs))
        })
        .collect();
    let index = |text: &str| Scan::new(text).map(|s| units(&s)).unwrap_or_default();
    let written = |l: &str| l.contains("@cdiff") || metric.is_some();
    let letters = rows.iter().any(|(_, s)| s.iter().any(|s| index(&s.text).iter().any(|u| u.number().is_none())));
    let make = |n: usize, declared: BTreeSet<usize>, specs: Vec<Spec>, notes: Vec<String>| Recipe {
        lines: lines.clone(),
        by: Kind::Rules,
        declared,
        specs,
        metric: metric.clone(),
        unnamed: if metric.is_some() { Unnamed::Missing } else { Unnamed::Rules },
        n,
        names,
        base: base.clone(),
        algebras: Vec::new(),
        space: None,
        moving: Vec::new(),
        notes,
        supposed: false,
        problem: None,
    };
    // 番号ごとに順に足し、新しい値を決める行だけを決まりとする。後の行は、確かめる等式
    let gather = |n: usize| -> Option<(BTreeSet<usize>, Vec<Spec>, bool)> {
        let start = make(n, BTreeSet::new(), Vec::new(), Vec::new());
        let r = super::reader(&start, sheet);
        let mut system = System::new(n);
        let (mut declared, mut specs, mut constant) = (BTreeSet::new(), Vec::new(), false);
        for (k, row) in &rows {
            let before = system.rows.clone();
            let mut fresh = false;
            let good = row.iter().all(|s| match relations(&r, s, n) {
                Ok(all) => all.iter().all(|t| {
                    let status = system.add(&r, t);
                    fresh |= matches!(status, Status::New);
                    matches!(status, Status::New | Status::Implied)
                }),
                // 計量が決まっていないことは、決まりの行で言う
                Err(Halt::Say(_)) if metric.is_some() && lines[*k].contains("_(") => {
                    fresh = true;
                    true
                }
                Err(_) => false,
            });
            if good && fresh {
                declared.insert(*k);
                constant |= row.iter().any(|s| written(&s.text) || relations(&r, s, n).is_ok_and(|all| all.iter().any(|t| t.terms.contains_key(&Vec::new()))));
                specs.extend(row.iter().cloned());
            } else {
                system.rows = before;
            }
        }
        (!declared.is_empty()).then_some((declared, specs, constant))
    };
    let highest = |only: Option<&BTreeSet<usize>>| rows.iter().filter(|(k, _)| only.is_none_or(|o| o.contains(k))).flat_map(|(_, s)| s).flat_map(|s| index(&s.text)).filter_map(|u| u.number()).max();
    let n = if letters {
        // 次元を決める行が無ければ、書いてある番号の最大 + 番号の文字の数（文字が全部ちがう番号になる場合まで調べる）
        let wide = |l: &String| {
            let all: Vec<Unit> = Scan::new(l).map(|s| units(&s)).unwrap_or_default().into_iter().filter(|u| u.base == "vec_e").collect();
            let letters: BTreeSet<&String> = all.iter().filter(|u| u.number().is_none()).map(|u| &u.index).collect();
            all.iter().filter_map(Unit::number).max().unwrap_or(0) + if known.is_none() { letters.len() } else { 0 }
        };
        known.unwrap_or(2).max(lines.iter().map(wide).max().unwrap_or(0))
    } else {
        let wide = highest(None)?;
        // 決まりにならない等式の番号は数えない
        let (declared, ..) = gather(wide.min(MOST))?;
        let space = sheet.spaces.iter().find_map(|s| dimension(sheet, s));
        highest(Some(&declared))?.max(space.unwrap_or(0))
    };
    let (declared, specs, constant) = gather(n.min(MOST))?;
    // e_i²=0・e_je_i=−e_ie_j だけなら外積代数（今までの読み）
    if !constant && base == "vec_e" && first == 1 {
        return None;
    }
    let swap = specs.iter().any(|s| soft(&s.text));
    let mut notes = if swap { vec!["番号の文字の入れ替えの決まりは、ちがう番号どうしの決まりとして読みました".into()] } else { Vec::new() };
    if first == 0 && !numbers.contains(&0) {
        notes.push(format!("番号は 0 から {} までとしました（{p}₀, …, {p}{}）", n - 1, super::super::say::below(n - 1), p = names.plain));
    }
    let mut out = make(n, declared, specs, notes);
    // 足りないときも、行ごとに理由を言えるように残す
    let r = super::reader(&out, sheet);
    let complete = r.form().is_ok();
    drop(r);
    if !complete && metric.is_none() {
        let r = super::reader(&out, sheet);
        out.problem = r.form().err().map(|e| e.text());
    }
    Some(out)
}
