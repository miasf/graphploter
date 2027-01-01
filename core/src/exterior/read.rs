//! 外積の式を読んで、そのまま計算する（文書 40 の EA1・EA2）。
//!
//! 字句の並びを左から読み、[`Value`] を返す。∧ をどう読むかは、両側の**値の型**で決める（文書 40 の D3）: 片側でも $\Lambda V$ の元・ベクトルなら
//! 外積。命題・数・集合どうしなら [`Halt::Not`] を返し、行は今までの道に渡る。文字の並びだけでは決めない。
//!
//! 名前は、式の一覧の定義（[`Sheet`]）→ 数列の定義 → ベクトルの成分 $u_1$ → 標準基底 $e_i$ → スライダー → 決めていない文字、の順に引く

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use fieldnum::canonical::Ring;
use fieldnum::exterior::tensor::{Quotient, Tensor};
use fieldnum::exterior::{self as core, Ext, Matrix};

use super::general::{self, General, Sort};
use super::scalar::{Letter, Scalars, C};
use super::value::{product, say, Elem, Field, Got, Grade, Halt, How, Kind, Map, Space, Ten, Value, MANY};
use crate::eval::Params;
use crate::exact::num::{self, Rat};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// $\Lambda$ の字（`\Lambda` は `{Lambda}` で届く）
pub(super) const LAMBDA: &str = "Lambda";
/// 両側イデアル `{ideal}(v⊗v∣v∈V)`・自由な代数 `{freealgebra}(e_1,e_2)`（`latex.ts` が作る）
pub(super) const IDEAL: &str = "ideal";
const FREE: &str = "freealgebra";
/// 双対の基底 $e^i$ の名前（`exterior::normal` が、`e^(i)` を書き直す）
pub(super) const DUAL: &str = "co_e";
const DEEP: usize = 24;

/// 次元か次数: 数か、文字の式
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Count {
    Number(usize),
    Letters(C),
}

impl Count {
    fn expr(&self, s: &Scalars) -> C {
        match self {
            Count::Number(k) => s.int(*k as i64),
            Count::Letters(c) => c.clone(),
        }
    }
}

/// 束縛された文字の値
pub(super) type Env = BTreeMap<String, Value>;

/// 式の一覧が決めた名前
#[derive(Debug, Clone)]
pub(super) enum Def {
    /// `u=(3,1)`
    Value(String),
    /// `f(u,v)=…`・写像の矢印 `T: V→V, v↦Av`
    Function(Vec<String>, String),
    /// `v_(n)=(n,1,0)`
    Sequence(String, String),
    /// `T(e_1)=…` の並び（番号 → 右辺）
    Images(BTreeMap<usize, String>),
    /// $\bar f(u\wedge v)=f(u,v)$ の形で決めた写像（文字と右辺）
    Induced(Vec<String>, String),
    /// $T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2$ の形で決めた、写像の倍率 D（写像の文字と、行の文）
    Multiplier(String, String),
    /// 名前はあるが、ここでは読めない定義
    Other,
}

/// 式の一覧
pub(super) struct Sheet<'a> {
    pub params: &'a Params,
    pub lines: Vec<String>,
    /// 書き直す前の行（[`Sheet::lines`] と同じ並び。図のつまみが、行の中の数を探す）
    pub originals: Vec<String>,
    pub defs: BTreeMap<String, Def>,
    /// 空間を決めた名前（書いた順）
    pub spaces: Vec<String>,
}

/// 名前が標準基底 $e_1$ の形なら、その番号
pub(super) fn unit(name: &str) -> Option<usize> {
    let d = name.strip_prefix('e')?;
    d.parse::<usize>().ok().filter(|k| *k >= 1 && !d.starts_with('0'))
}

fn is_sym(t: Option<&Tok>, c: char) -> bool {
    t == Some(&Tok::Sym(c))
}

/// 写像の矢印の行 `@arrow T= ⦃(v,y)∣((v,y)∈V×V)∧(y=Av)⦄` の、名前・もとの文字・右辺
pub(super) fn arrow(line: &str) -> Option<(String, String, String)> {
    let s = Scan::new(line.trim().strip_prefix("@arrow")?)?;
    let (Some(Tok::Var(name)), Some(Tok::Rel(Rel::Eq)), true, Some(Tok::LParen)) = (s.tok(0), s.tok(1), is_sym(s.tok(2), '⦃'), s.tok(3)) else { return None };
    let (Some(Tok::Var(v)), Some(Tok::Comma), Some(Tok::Var(y)), Some(Tok::RParen)) = (s.tok(4), s.tok(5), s.tok(6), s.tok(7)) else { return None };
    // いちばん後ろの条件 `(y=…)`
    let last = s.len_tokens().checked_sub(1).filter(|k| is_sym(s.tok(*k), '⦄'))?;
    let open = (8..last).rev().find(|k| s.tok(*k) == Some(&Tok::LParen) && s.close(*k) == Some(last - 1))?;
    (s.tok(open + 1) == Some(&Tok::Var(y.clone())) && s.tok(open + 2) == Some(&Tok::Rel(Rel::Eq))).then(|| (name.clone(), v.clone(), s.chars(s.start(open + 3), s.start(last - 1))))
}

impl<'a> Sheet<'a> {
    pub fn new(lines: Vec<String>, params: &'a Params) -> Sheet<'a> {
        let mut defs: BTreeMap<String, Def> = BTreeMap::new();
        // 倍率を決めるのは、初めの 1 行。同じ D を使う 2 行目からは、確かめる等式
        for (name, def) in lines.iter().filter_map(|l| multiplier(l, &lines, params)) {
            defs.entry(name).or_insert(def);
        }
        for l in &lines {
            let Some((name, def)) = definition(l) else { continue };
            match (defs.get_mut(&name), def) {
                (Some(Def::Images(old)), Def::Images(new)) => old.extend(new),
                (None, def) => {
                    defs.insert(name, def);
                }
                _ => {}
            }
        }
        // \bar f(a∧b)=f(a,b) の a・b がもう決めてあれば、f̄ の決まりではなく、値の等式
        let known: Vec<String> = defs.iter().filter(|(_, d)| matches!(d, Def::Induced(l, _) if l.iter().any(|v| defs.contains_key(v) || params.contains_key(v)))).map(|d| d.0.clone()).collect();
        known.iter().for_each(|n| {
            defs.remove(n);
        });
        // Pf(A)=ag−bf+cd の A がもう決めてあれば、自分で決める Pf ではなく、値の等式
        for n in ["Pf", "pf"] {
            if matches!(defs.get(n), Some(Def::Function(l, _)) if l.iter().any(|v| defs.contains_key(v))) {
                defs.remove(n);
            }
        }
        let space = |t: &str| t.trim_start().starts_with(['ℝ', 'ℚ', 'ℂ']) || t.contains("{vec_F}_") || t.contains("(ℤ/");
        let spaces = lines.iter().filter_map(|l| definition(l)).filter(|(_, d)| matches!(d, Def::Value(t) if space(t))).map(|d| d.0).collect();
        Sheet { params, lines, originals: Vec::new(), defs, spaces }
    }
}

/// 倍率を決める行 $T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2$ の、D と T。D はほかで決めていない名前で、行に 1 度だけ出る
fn multiplier(line: &str, lines: &[String], params: &Params) -> Option<(String, Def)> {
    if !line.contains('=') || !(line.contains('∧') || line.contains("{Lambda}")) || line.contains(['⦃', '@']) {
        return None;
    }
    let s = Scan::new(line)?;
    s.find_outside(|t| *t == Tok::Rel(Rel::Eq))?;
    // `f(x)=x∧x` は、いつもの関数の定義
    if matches!(definition(line), Some((_, Def::Function(..)))) {
        return None;
    }
    let valued = |n: &str| params.contains_key(n) || lines.iter().any(|l| matches!(definition(l), Some((m, d)) if m == n && !matches!(&d, Def::Function(p, _) if p.len() == 1)));
    (0..s.len_tokens()).find_map(|k| {
        let (Some(Tok::Var(d)), Some(Tok::LParen), Some(Tok::Var(t)), Some(Tok::RParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) else { return None };
        let free = !matches!(d.as_str(), LAMBDA | "Pf" | "pf" | "T" | "id" | "vec_F" | "x" | "y" | "z") && d != t && unit(t).is_none() && unit(d).is_none();
        (free && s.uses(d).count() == 1 && s.uses(t).count() >= 2 && !valued(d) && !own_function(lines, d, t)).then(|| (d.clone(), Def::Multiplier(t.clone(), line.to_string())))
    })
}

/// D が、写像 T と関係の無い文字の関数 `D(a)=2a` として決めてあるか（`D(T)=5` は、値を確かめる等式）
fn own_function(lines: &[String], d: &str, t: &str) -> bool {
    lines.iter().any(|l| matches!(definition(l), Some((m, Def::Function(p, b))) if m == d && !(p.len() == 1 && (p[0] == t || lines.iter().any(|l| matches!(definition(l), Some((n, _)) if n == p[0])))) && !b.is_empty()))
}

/// 行が決める名前と、決め方
pub(super) fn definition(line: &str) -> Option<(String, Def)> {
    if let Some((name, v, body)) = arrow(line) {
        return Some((name, Def::Function(vec![v], body)));
    }
    if line.starts_with("@arrow") || !line.contains('=') {
        return None;
    }
    let s = Scan::new(line)?;
    let rest = |k: usize| Some(s.from(k)).filter(|t| !t.trim().is_empty());
    // \bar f(u∧v)=…
    let bar = barred(&s, 0);
    let (name, at) = match (&bar, s.tok(0)?) {
        (Some((n, end)), _) => (format!("bar_{n}"), *end),
        (None, Tok::Var(n)) => (n.clone(), 1),
        _ => return None,
    };
    match s.tok(at)? {
        Tok::Rel(Rel::Eq) if bar.is_none() => {
            let body = rest(at + 1)?;
            // 右にもう 1 つ関係がある行は、等式の連なり
            let more = Scan::new(&body).is_some_and(|b| b.outside(|t| matches!(t, Tok::Rel(_))));
            Some((name, if more { Def::Other } else { Def::Value(body) }))
        }
        Tok::Sub => {
            let end = s.close(at + 1)?;
            let Some(Tok::Var(n)) = s.tok(at + 2) else { return None };
            (end == at + 3 && s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| rest(end + 2).map(|b| (name.clone(), Def::Sequence(n.clone(), b))))?
        }
        Tok::LParen => {
            let end = s.close(at)?;
            if s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) {
                return None;
            }
            let body = rest(end + 2)?;
            let args = s.arguments(at, end);
            let letter = |t: &str| Scan::new(t).and_then(|a| if let (Some(Tok::Var(v)), 1) = (a.tok(0), a.len_tokens()) { Some(v.clone()) } else { None });
            let letters: Option<Vec<String>> = args.iter().map(|a| letter(a)).collect();
            if let Some(letters) = letters {
                // T(e_1)=…
                if let ([one], true) = (letters.as_slice(), bar.is_none()) {
                    if let Some(k) = unit(one) {
                        return Some((name, Def::Images(BTreeMap::from([(k, body)]))));
                    }
                }
                let once = letters.iter().collect::<BTreeSet<_>>().len() == letters.len() && letters.iter().all(|l| unit(l).is_none());
                return once.then_some((name, Def::Function(letters, body)));
            }
            // g(u∧v)=…
            let [one] = args.as_slice() else { return None };
            let parts: Vec<String> = Scan::new(one).map(|a| (0..a.len_tokens()).filter_map(|k| match a.tok(k) {
                Some(Tok::Var(v)) if k % 2 == 0 => Some(v.clone()),
                Some(Tok::Sym('∧')) if k % 2 == 1 => None,
                _ => Some(String::new()),
            }).collect())?;
            let fine = one.contains('∧') && !parts.contains(&String::new()) && parts.iter().collect::<BTreeSet<_>>().len() == parts.len() && parts.iter().all(|p| unit(p).is_none());
            fine.then_some((name, Def::Induced(parts, body)))
        }
        _ => None,
    }
}

/// 字句 `k` が $\bar f$・$\tilde f$・$\hat f$ なら、f の名前と、その次の字句
pub(super) fn barred(s: &Scan, k: usize) -> Option<(String, usize)> {
    match s.tok(k)? {
        Tok::Func(Func::Conj) if s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::RParen) => {
            if let Some(Tok::Var(f)) = s.tok(k + 2) { Some((f.clone(), k + 4)) } else { None }
        }
        Tok::Var(v) => ["bar_", "tilde_", "hat_", "overline_"].iter().find_map(|h| v.strip_prefix(h)).filter(|f| !f.is_empty()).map(|f| (f.to_string(), k + 1)),
        _ => None,
    }
}

/// 商 $T(V)/I$
pub(super) struct Divided {
    pub by: Quotient<Rat>,
    pub exterior: bool,
}

/// 値の表: 値の成分（数なら空の組）ごとの、$f(e_{i_1},\dots,e_{i_k})$
pub(super) struct Multilinear {
    pub parts: BTreeMap<Vec<usize>, Tensor<C>>,
    pub scalar: bool,
    pub dim: Option<usize>,
}

/// 1 行を読む間の決めごと
pub(super) struct Reader<'a> {
    pub sheet: &'a Sheet<'a>,
    pub s: Scalars,
    pub field: Field,
    /// $e_i$ の空間の次元（決めた行があれば）
    pub dim: Option<usize>,
    /// 外積の仲間の式だと分かった（ここから後の誤りは、今までの道に渡さずに答える）
    pub sure: Cell<bool>,
    /// 標準基底 $e_i$ を使った
    pub basis: Cell<bool>,
    /// 今の値で読んだスライダーと、使った定義
    pub used: RefCell<BTreeSet<String>>,
    pub divided: RefCell<Option<std::rc::Rc<Divided>>>,
    /// 前に比べた等式の両辺（偽の答えに書く）
    pub sides: RefCell<Option<(Value, Value)>>,
    /// 右辺が基底 $e_1\wedge e_2$ の倍で書いてあるか（正しい倍率を言うため）
    pub scaled: Cell<bool>,
    /// 行の下に足す説明（大きさ 0 の行列・$A^{[k]}$ の読み）
    pub said: RefCell<Vec<String>>,
    /// 決めていない I・E を、単位行列と読む行か
    pub identity: Cell<bool>,
    /// 並べて書いた積 $e_1e_2$ を、テンソルの積と読む（関係式を読む間）
    pub free: Cell<bool>,
    /// クリフォード代数の行（[`super::clifford`]）を読むときの決めごと。外積の行では None
    pub cliff: Option<super::clifford::Setting>,
    /// 和の中で動かしている番号の組 S（$A_S$ の読み。[`super::subsets`]）
    pub sets: RefCell<Vec<(String, Vec<usize>)>>,
    /// 中身を開いている途中の、決めた写像の名前
    pub opening: RefCell<Vec<String>>,
    depth: Cell<usize>,
}

impl<'a> Reader<'a> {
    pub fn new(sheet: &'a Sheet<'a>, field: Field, dim: Option<usize>) -> Reader<'a> {
        Reader {
            sheet,
            s: Scalars::new(field.p()),
            field,
            dim,
            sure: Cell::new(false),
            basis: Cell::new(false),
            used: RefCell::default(),
            divided: RefCell::default(),
            sides: RefCell::default(),
            scaled: Cell::new(false),
            said: RefCell::default(),
            identity: Cell::new(false),
            free: Cell::new(false),
            cliff: None,
            sets: RefCell::default(),
            opening: RefCell::default(),
            depth: Cell::new(0),
        }
    }

    fn surely(&self, v: Value) -> Got<Value> {
        self.sure.set(true);
        Ok(v)
    }

    pub fn note(&self, name: &str) {
        self.used.borrow_mut().insert(name.to_string());
    }

    pub fn deeper<T>(&self, f: impl FnOnce() -> Got<T>) -> Got<T> {
        let d = self.depth.get();
        if d > DEEP {
            return say("定義の入れ子が深すぎるか、自分自身を使っています");
        }
        self.depth.set(d + 1);
        let out = f();
        self.depth.set(d);
        out
    }

    /// 式の文の値
    pub fn text(&self, text: &str, env: &Env) -> Got<Value> {
        let t = Scan::new(text).ok_or(Halt::Not)?;
        self.deeper(|| self.range(&t, 0, t.len_tokens(), env))
    }

    /// 字句 a..b の全部を、1 つの式として
    pub fn range(&self, t: &Scan, a: usize, b: usize, env: &Env) -> Got<Value> {
        let mut at = a;
        let v = self.sum(t, &mut at, b, env)?;
        if at < b {
            return Err(Halt::Not);
        }
        if self.s.stopped() { Err(Halt::Big) } else { Ok(v) }
    }

    /// 整数の値（次数・次元・番号）
    pub fn whole(&self, v: &Value, what: &str) -> Got<i64> {
        let Value::Num(c) = v else { return say(format!("{what}は、数で書いてください")) };
        let letters = self.s.named(&[c]);
        letters.iter().for_each(|n| self.note(n));
        if let Some(n) = letters.iter().find(|n| !self.sheet.params.contains_key(*n)) {
            return say(format!("{} の値を決めてください（{what}に使っています）", crate::expand::screen_name(n)));
        }
        self.s.whole(c, self.sheet.params).map_or_else(|| say(format!("{what}は、整数にしてください")), Ok)
    }

    /// 字句 a..b の整数の値。$\mathbb F_p$ の上でも、番号・次数は割った余りにしない
    pub fn whole_at(&self, t: &Scan, (a, b): (usize, usize), env: &Env, what: &str) -> Got<i64> {
        // 添字がベクトルの D_(e_1) f は、方向微分
        if what == "番号" && (a..b).any(|k| matches!(t.tok(k), Some(Tok::Var(n)) if unit(n).is_some())) {
            return Err(Halt::Not);
        }
        if self.field.p().is_none() {
            return self.whole(&self.range(t, a, b, env)?, what);
        }
        let r = Reader::new(self.sheet, Field::Q, None);
        let env: Env = env.iter().filter(|(_, v)| matches!(v, Value::Num(c) if c.letters().is_empty())).map(|(n, v)| (n.clone(), v.clone())).collect_tree();
        let k = r.whole(&r.range(t, a, b, &env)?, what);
        self.used.borrow_mut().extend(r.used.take());
        k
    }

    pub fn size_at(&self, t: &Scan, at: (usize, usize), env: &Env, what: &str) -> Got<usize> {
        let k = self.whole_at(t, at, env, what)?;
        usize::try_from(k).map_or_else(|_| say(format!("{what}は、0 以上の整数にしてください")), Ok)
    }

    /// 次元・次数。決めていない文字があれば、式のまま
    fn count(&self, t: &Scan, at: (usize, usize), env: &Env, what: &str) -> Got<Count> {
        if self.field.p().is_none() {
            if let Value::Num(c) = self.range(t, at.0, at.1, env)? {
                if c.letters().iter().any(|v| self.s.moves(*v)) {
                    return Ok(Count::Letters(c));
                }
                let names = self.s.named(&[&c]);
                if names.iter().any(|n| !self.sheet.params.contains_key(n)) {
                    names.iter().for_each(|n| self.note(n));
                    return Ok(Count::Letters(c));
                }
            }
        }
        self.size_at(t, at, env, what).map(Count::Number)
    }

    fn whole_text_at(&self, text: &str, env: &Env, what: &str) -> Got<i64> {
        let t = Scan::new(text).ok_or(Halt::Not)?;
        self.whole_at(&t, (0, t.len_tokens()), env, what)
    }

    fn sum(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let mut out: Option<Value> = None;
        loop {
            let minus = match t.tok(*at).filter(|_| *at < end) {
                Some(Tok::Minus) => true,
                Some(Tok::Plus) => false,
                _ if out.is_none() => {
                    out = Some(self.chain(t, at, end, env)?);
                    continue;
                }
                _ => break,
            };
            *at += 1;
            let v = self.chain(t, at, end, env)?;
            out = Some(match out {
                None if minus => v.scaled(&self.s, &self.s.int(-1))?,
                None => v,
                Some(o) => o.plus(&self.s, &v, minus)?,
            });
        }
        out.ok_or(Halt::Not)
    }

    /// ∧・⊗・∘・× でつないだ式
    fn chain(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let from = *at;
        let mut out = self.product(t, at, end, env)?;
        // 直前の因子の字句の範囲（v_1∧…∧v_n の番号を読む）
        let mut last = (from, *at);
        while let Some(op) = t.tok(*at).filter(|_| *at < end).cloned() {
            if !matches!(op, Tok::Sym('∧' | '⊗') | Tok::Compose | Tok::Cross) {
                break;
            }
            *at += 1;
            if op == Tok::Sym('∧') && t.tok(*at) == Some(&Tok::Ellipsis) && is_sym(t.tok(*at + 1), '∧') {
                *at += 2;
                let from = *at;
                // 終わりの因子は、値でなく番号を読むために通る
                self.skip(t, at, end);
                out = self.listed(t, last, (from, *at), out, env)?;
                last = (from, *at);
                continue;
            }
            let from = *at;
            // ∧ の直後の − は、その因子の符号
            let minus = t.tok(*at) == Some(&Tok::Minus);
            *at += usize::from(minus);
            let v = self.product(t, at, end, env)?;
            let v = if minus { v.scaled(&self.s, &self.s.int(-1))? } else { v };
            out = self.joined(&op, out, v, t, (last, (from, *at)))?;
            last = (from, *at);
        }
        Ok(out)
    }

    fn joined(&self, op: &Tok, a: Value, b: Value, t: &Scan, at: ((usize, usize), (usize, usize))) -> Got<Value> {
        match op {
            Tok::Sym('∧') => {
                let outer = |v: &Value| matches!(v, Value::Elem(_));
                if !outer(&a) && !outer(&b) {
                    // 空間どうし・テンソルなどの ∧ は無い。数・命題どうしは今までの読み
                    return Err(Halt::Not);
                }
                self.sure.set(true);
                // 決めていない名前 1 つを、数と思って掛けない
                for ((from, to), v) in [(at.0, &a), (at.1, &b)] {
                    if let (Value::Num(_), Some(Tok::Var(n)), 1) = (v, t.tok(from), to - from) {
                        if !self.sheet.params.contains_key(n) && !self.sheet.defs.contains_key(n) {
                            let n = crate::expand::screen_name(n);
                            return say(format!("{n} が決まっていません。ベクトルなら {n}=(1,2) のように決めてください"));
                        }
                    }
                }
                a.wedge(&self.s, &b)
            }
            Tok::Sym('⊗') => match (&a, &b) {
                (Value::Space(p), Value::Space(q)) => {
                    let part = |s: &Space| match s.kind {
                        Kind::Base => Some(1),
                        Kind::Tensors(r) => Some(r),
                        _ => None,
                    };
                    match (part(p), part(q)) {
                        (Some(r), Some(s)) if p.n == q.n && p.field == q.field && p.dual == q.dual => self.surely(Value::Space(Space { kind: Kind::Tensors(r + s), ..p.clone() })),
                        _ => say("⊗ は、同じ空間どうし（V⊗V）で使えます"),
                    }
                }
                (Value::Map(_), _) | (_, Value::Map(_)) => Err(Halt::Not),
                _ if [&a, &b].iter().all(|v| matches!(v, Value::Num(_))) => Err(Halt::Not),
                _ => a.tensor(&self.s, &b),
            },
            Tok::Compose => match (&a, &b) {
                (Value::Map(p), Value::Map(q)) => p.after(&self.s, q).map(Value::Map),
                _ => Err(Halt::Not),
            },
            _ => match (&a, &b) {
                (Value::Space(p), Value::Space(q)) if p.kind == Kind::Base && q.kind == Kind::Base && p.field == q.field => Ok(Value::Space(Space { n: p.n + q.n, ..p.clone() })),
                (Value::Elem(p), Value::Elem(q)) if p.is_degree(1) && q.is_degree(1) && p.join(q)? == Some(3) => {
                    let (u, v) = (p.components(&self.s, 3), q.components(&self.s, 3));
                    let part = |i: usize, j: usize| self.s.ring.sub(&self.s.ring.mul(&u[i], &v[j]), &self.s.ring.mul(&u[j], &v[i]));
                    Ok(Value::Elem(Elem::vector(&self.s, &[part(1, 2), part(2, 0), part(0, 1)])))
                }
                _ => Err(Halt::Not),
            },
        }
    }

    /// 1 つの因子（積のまとまり）の終わりまで進む
    pub fn skip(&self, t: &Scan, at: &mut usize, end: usize) {
        while *at < end {
            match t.tok(*at) {
                Some(Tok::LParen | Tok::LBracket | Tok::LMat) => match t.close(*at) {
                    Some(e) => *at = e + 1,
                    None => return,
                },
                Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::Compose | Tok::Cross) => return,
                Some(Tok::Sym('∧' | '⊗' | '∈' | '∉' | '≠' | '⦄' | '∣')) => return,
                _ => *at += 1,
            }
        }
    }

    /// $v_1\wedge v_2\wedge\cdots\wedge v_n$: `last` の因子と `goal` の因子は番号だけが違う。間を全部掛ける（`out` は `last` まで掛けたもの）
    fn listed(&self, t: &Scan, last: (usize, usize), goal: (usize, usize), out: Value, env: &Env) -> Got<Value> {
        let (Some(a), Some(b)) = (indexed(t, last), indexed(t, goal)) else { return Err(Halt::Not) };
        if !matches!(out, Value::Elem(_)) {
            return Err(Halt::Not);
        }
        self.sure.set(true);
        let same = a.0 == b.0 && a.1.len() == b.1.len();
        let differ: Vec<usize> = (0..a.1.len().min(b.1.len())).filter(|k| a.1[*k] != b.1[*k]).collect();
        let [k] = differ[..] else { return say("… の前と後ろの因子は、番号だけを変えて v_1∧…∧v_n のように書いてください") };
        if !same {
            return say("… の前と後ろの因子は、番号だけを変えて v_1∧…∧v_n のように書いてください");
        }
        let at = |s: &str| self.whole_text_at(s, env, "因子の番号");
        let (from, to) = (at(&a.1[k])?, at(&b.1[k])?);
        if to < from {
            return say(format!("終わりの番号 {to} が、… の前の番号 {from} より小さくなっています"));
        }
        let mut out = out;
        for j in from + 1..=to {
            let mut slots = a.1.clone();
            slots[k] = j.to_string();
            let text: String = a.0.iter().zip(slots.iter().map(String::as_str).chain([""])).map(|(s, n)| if n.is_empty() { s.clone() } else { format!("{s}_({n})") }).collect();
            out = out.wedge(&self.s, &self.text(&text, env)?)?;
            if self.s.stopped() {
                return Err(Halt::Big);
            }
        }
        Ok(out)
    }

    /// 並べて書いた積・`*`・`/`
    fn product(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let mut out = self.factor(t, at, end, env)?;
        while *at < end {
            let (dotted, divide) = match t.tok(*at) {
                Some(Tok::Star) => (true, false),
                Some(Tok::Slash) => (false, true),
                Some(Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::Func(_) | Tok::LParen | Tok::LMat | Tok::Op(_)) => (false, false),
                _ => break,
            };
            if dotted || divide {
                *at += 1;
            }
            let from = *at;
            let v = self.factor(t, at, end, env)?;
            out = if divide { self.over(out, v, &t.chars(t.start(from), t.end(*at - 1)))? } else { self.times(out, v, dotted)? };
        }
        Ok(out)
    }

    fn over(&self, a: Value, b: Value, below: &str) -> Got<Value> {
        match (&a, &b) {
            (Value::Space(v), Value::Ideal(i)) => self.quotient(v, i),
            (_, Value::Num(c)) => {
                let by = match self.s.rational(c) {
                    _ if self.cliff.is_some() => self.reciprocal(c)?,
                    Some(q) if q.is_zero() => return say("0 では割れません"),
                    Some(q) => self.s.number(&(Rat::ONE / q)).ok_or(Halt::Big)?,
                    None if self.field.p().is_some() => return say("𝔽_p の上では、文字で割る式はまだ使えません"),
                    // 行列式で割る式と、逆行列のある行では、割る式を掛けて消してから比べる
                    None if !self.s.opaque(c) && (below.contains("@det") || !self.s.divisors().is_empty()) => self.s.letter(Letter::Inverse(Box::new(c.clone()))),
                    None => self.s.letter(Letter::Text(format!("(1/({below}))"))),
                };
                a.scaled(&self.s, &by)
            }
            _ => Err(Halt::Not),
        }
    }

    fn times(&self, a: Value, b: Value, dotted: bool) -> Got<Value> {
        match (&a, &b) {
            // 決めていない T を、数と思ってベクトルに掛けない（T(e_1)・Te_1 は写像か行列の値）
            (Value::Num(c), Value::Elem(_)) if !dotted && self.unknown_map(c).is_some() => {
                let n = self.unknown_map(c).unwrap_or_default();
                say(format!("{n} が決まっていません。写像なら {n}(x)=Ax、行列なら {n} の成分を行で決めてください"))
            }
            (Value::Num(c), _) => b.scaled(&self.s, c),
            (_, Value::Num(c)) => a.scaled(&self.s, c),
            // クリフォードの積
            (Value::Elem(p), Value::Elem(q)) if self.cliff.is_some() && !dotted && !self.free.get() => self.clifford(p, q),
            // 平面の 2 本の外積 u∧v は、式の中では e₁∧e₂ の係数の数（文書 40 の D5）
            (Value::Elem(e), _) if !self.free.get() && self.cliff.is_none() && self.plane_number(e).is_some() => b.scaled(&self.s, &self.plane_number(e).unwrap_or_default()),
            (_, Value::Elem(e)) if !self.free.get() && self.cliff.is_none() && self.plane_number(e).is_some() && matches!(a, Value::Elem(_)) => a.scaled(&self.s, &self.plane_number(e).unwrap_or_default()),
            (Value::Map(m), Value::Elem(v)) => {
                if m.grade != Grade::K(1) {
                    self.sure.set(true);
                }
                m.apply(&self.s, v).map(Value::Elem)
            }
            (Value::Map(p), Value::Map(q)) => p.after(&self.s, q).map(Value::Map),
            // 関係式の中の e_1 e_2
            (Value::Elem(_) | Value::Ten(_), Value::Elem(_) | Value::Ten(_)) if self.free.get() => a.tensor(&self.s, &b),
            // 内積 u·v
            (Value::Elem(u), Value::Elem(v)) if dotted => self.dot(u, v),
            (Value::Elem(_), Value::Elem(_)) => {
                let quotient = self.presented()?;
                let t = a.tensor(&self.s, &b)?;
                let Some(q) = quotient else {
                    self.sure.set(self.sure.get() || self.basis.get());
                    return say("並べて書いた積 e₁e₂ の決まりがありません。外積なら e₁∧e₂、代数の積なら e_i²=0 と e_j e_i=−e_i e_j の行を足してください");
                };
                self.sure.set(true);
                let Value::Ten(t) = t else { return Err(Halt::Not) };
                self.class(&q, t)
            }
            (Value::Class(p), Value::Class(q)) => {
                let d = self.divided()?;
                let (Value::Ten(t), dim) = (Value::Ten(p.clone()).tensor(&self.s, &Value::Ten(q.clone()))?, p.dim) else { return Err(Halt::Not) };
                self.class(&d, Ten { dim, x: t.x })
            }
            _ => Err(Halt::Not),
        }
    }

    /// 平面の 2 次の元の、係数
    fn plane_number(&self, e: &Elem) -> Option<C> {
        (e.dim == Some(2) && e.x.degree() == Some(Some(2))).then(|| e.x.at(&self.s.ring, &[0, 1]))
    }

    /// 決めていない大文字 1 つだけの係数なら、その名前
    fn unknown_map(&self, c: &C) -> Option<String> {
        match self.s.named(&[c]).as_slice() {
            [n] if n.starts_with(|c: char| c.is_ascii_uppercase()) && *c == self.s.letter(Letter::Named(n.clone())) && !self.sheet.params.contains_key(n) => Some(crate::expand::screen_name(n)),
            _ => None,
        }
    }

    pub fn dot(&self, u: &Elem, v: &Elem) -> Got<Value> {
        if !u.is_degree(1) || !v.is_degree(1) {
            return Err(Halt::Not);
        }
        u.join(v)?;
        if let Some(c) = &self.cliff {
            c.dotted.set(true);
        }
        let mut out = self.s.ring.zero();
        for (k, a) in &u.x.terms {
            if let Some(b) = v.x.terms.get(k) {
                out = self.s.ring.add(&out, &self.s.ring.mul(a, b));
            }
        }
        Ok(Value::Num(out))
    }

    /// 1 つの因子と、後ろに付いたべき・転置
    pub fn factor(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let from = *at;
        let mut v = self.atom(t, at, end, env)?;
        while *at < end {
            // 写像の後の括弧は、値を取る
            if t.tok(*at) == Some(&Tok::LParen) && matches!(v, Value::Map(_)) {
                let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                let args = t.arguments(*at, close);
                let x = if args.len() == 1 { self.range(t, *at + 1, close, env)? } else { self.tuple(&args, env)? };
                // 行列の積 B(A)^T の右肩は、括弧の行列だけに付く（(BA)^T ではない）
                if matches!(x, Value::Map(_)) && close + 1 < end && t.tok(close + 1) == Some(&Tok::Caret) {
                    break;
                }
                *at = close + 1;
                // (Λ⁰T)(1)・(ΛT)(1) の 1 は、0 次の元
                let whole = matches!(&v, Value::Map(m) if matches!(m.grade, Grade::K(0) | Grade::All));
                let x = x.element(&self.s).filter(|_| whole).map_or(x, Value::Elem);
                v = self.times(v, x, false)?;
                continue;
            }
            // 双対の側の元にベクトルを入れた値 (e^1∧e^2)(u,v)
            if t.tok(*at) == Some(&Tok::LParen) && matches!(&v, Value::Elem(e) if e.dual) {
                let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                let args = t.arguments(*at, close);
                *at = close + 1;
                v = self.measured(&v, &args, env)?;
                continue;
            }
            if t.tok(*at) == Some(&Tok::Bang) {
                *at += 1;
                v = self.factorial(&v)?;
                continue;
            }
            if t.tok(*at) != Some(&Tok::Caret) {
                break;
            }
            let (inner, next) = match t.tok(*at + 1) {
                Some(Tok::LParen) => {
                    let close = t.close(*at + 1).filter(|e| *e < end).ok_or(Halt::Not)?;
                    ((*at + 2, close), close + 1)
                }
                Some(Tok::Num(_) | Tok::Var(_)) => ((*at + 1, *at + 2), *at + 2),
                _ => return Err(Halt::Not),
            };
            *at = next;
            v = self.raised(v, t, inner, env, from)?;
        }
        Ok(v)
    }

    /// `v` の右肩に、字句 a..b を付けた値
    fn raised(&self, v: Value, t: &Scan, (a, b): (usize, usize), env: &Env, from: usize) -> Got<Value> {
        if let Value::Elem(e) = &v {
            if let Some(x) = self.clifford_power(e, t, (a, b), env)? {
                return Ok(x);
            }
        }
        let written = matches!((t.tok(a), b - a), (Some(Tok::Var(n)), 1) if n == "T" || n == "⊤") || is_sym(t.tok(a), '⊤') && b - a == 1;
        if written {
            return match v {
                // 横に書いた並びの転置 (3,1)^T は、縦のベクトル。縦のベクトルの転置は、1 行の行列
                Value::Elem(e) if e.is_degree(1) && t.tok(from) == Some(&Tok::LParen) => Ok(Value::Elem(e)),
                Value::Elem(Elem { dim: Some(n), x, dual: false }) if x.degree().is_some_and(|d| d.is_none_or(|d| d == 1)) => {
                    let e = Elem::new(Some(n), x);
                    Ok(Value::Map(Map::plain(Matrix::new(vec![e.components(&self.s, n)], n))))
                }
                Value::Map(m) => match m.matrix() {
                    Some(x) if x.rows.len() == 1 => Ok(Value::Elem(Elem::vector(&self.s, &x.rows[0]))),
                    Some(x) => Ok(Value::Map(Map::plain(x.transposed()))),
                    None => match m.table(&self.s)? {
                        Some(x) => Ok(Value::Map(Map { grade: m.grade, how: How::Table(x.transposed()) })),
                        None => say("転置は、行列に使えます"),
                    },
                },
                _ => Err(Halt::Not),
            };
        }
        if let Some(k) = super::grades::bracketed(t, a, b) {
            return self.derived(v, self.size_at(t, k, env, "[k] の次数"));
        }
        // 双対 V^*。数・行列の A^* は、今までの読み（随伴・共役）
        if (a..b).all(|k| matches!(t.tok(k), Some(Tok::Star)) || matches!(t.tok(k), Some(Tok::Var(v)) if v == "∗")) && b > a {
            let odd = (b - a) % 2 == 1;
            return match v {
                Value::Space(s) if s.kind == Kind::Base => self.surely(Value::Space(Space { dual: s.dual != odd, ..s })),
                Value::General(g) if g.sort == Sort::Base => self.surely(Value::General(General { dual: g.dual != odd, ..g })),
                Value::Space(_) | Value::General(_) => say("双対 * は、もとの空間に付けてください（Λ^k V^* の形）"),
                _ => Err(Halt::Not),
            };
        }
        for (sign, wedge) in [('∧', true), ('⊗', false)] {
            if !is_sym(t.tok(a), sign) {
                continue;
            }
            let m = self.size_at(t, (a + 1, b), env, "べきの数")?;
            if m > 64 {
                return Err(Halt::Big);
            }
            return match &v {
                Value::Elem(e) if wedge => {
                    self.sure.set(true);
                    let x = e.x.power(&self.s.ring, m).ok_or(Halt::Big)?;
                    Ok(Value::Elem(Elem { dim: e.dim, x, dual: e.dual }))
                }
                Value::Elem(_) => (0..m).try_fold(Value::Num(self.s.ring.one()), |out, _| out.tensor(&self.s, &v)),
                Value::Space(s) if s.kind == Kind::Base => self.surely(Value::Space(Space { kind: if wedge { Kind::Power(m) } else { Kind::Tensors(m) }, ..s.clone() })),
                _ => Err(Halt::Not),
            };
        }
        match &v {
            Value::Space(s) if s.kind == Kind::Base => {
                Ok(match self.count(t, (a, b), env, "空間の次元")? {
                    Count::Number(k) => Value::Space(Space { n: s.n.checked_mul(k).ok_or(Halt::Big)?, ..s.clone() }),
                    Count::Letters(c) => Value::General(General { field: s.field, n: self.s.ring.mul(&self.s.int(s.n as i64), &c), sort: Sort::Base, dual: s.dual }),
                })
            }
            Value::Num(c) => {
                let fixed = if self.field.p().is_some() {
                    Some(self.whole_at(t, (a, b), env, "べきの数")?)
                } else {
                    let Value::Num(k) = self.range(t, a, b, env)? else { return Err(Halt::Not) };
                    self.s.rational(&k).and_then(|q| num::as_int(&q)).and_then(|n| i64::try_from(n).ok())
                };
                if fixed.is_none() && self.s.rational(c) == Some(Rat::from(num::Int::from(2))) {
                    if let Ok(Count::Letters(k)) = self.count(t, (a, b), env, "べきの数") {
                        if !self.s.opaque(&k) && !self.s.named(&[&k]).iter().any(|n| self.sheet.params.contains_key(n)) {
                            return Ok(Value::Num(general::two(&self.s, &k)));
                        }
                    }
                }
                match fixed.filter(|n| n.abs() <= 200) {
                    Some(k) if k >= 0 => Ok(Value::Num((0..k).fold(self.s.ring.one(), |p, _| self.s.ring.mul(&p, c)))),
                    Some(k) => {
                        let below = (0..-k).fold(self.s.ring.one(), |p, _| self.s.ring.mul(&p, c));
                        self.over(Value::Num(self.s.ring.one()), Value::Num(below), &t.chars(t.start(from), t.start(a - 2)))
                    }
                    None => self.whole_text(t, from, b + 1, env),
                }
            }
            Value::Map(m) => {
                let k = self.whole_at(t, (a, b), env, "行列のべき")?;
                let inverted;
                let m = if k < 0 {
                    inverted = self.inverse(m)?;
                    &inverted
                } else {
                    m
                };
                let k = k.unsigned_abs() as usize;
                let Some(x) = m.table(&self.s)?.filter(|x| x.cols == x.rows.len() && k <= 200) else { return Err(Halt::Not) };
                let one = Matrix::new((0..x.cols).map(|i| (0..x.cols).map(|j| if i == j { self.s.ring.one() } else { self.s.ring.zero() }).collect()).collect(), x.cols);
                let p = (0..k).try_fold(one, |p, _| product(&self.s, &p, &x))?;
                Ok(Value::Map(Map { grade: m.grade, how: if m.grade == Grade::K(1) { How::Induced(p) } else { How::Table(p) } }))
            }
            // 代数の積のべき e_i^2
            Value::Elem(_) => {
                let k = self.size_at(t, (a, b), env, "べきの数")?;
                if !self.free.get() && k >= 2 && matches!(&v, Value::Elem(e) if !e.is_degree(1)) && self.presented()?.is_none() {
                    let n = t.chars(t.start(from), t.start(a - 2));
                    let n = Scan::new(&n).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(crate::expand::screen_name(v)) } else { None }).unwrap_or("ξ".into());
                    self.sure.set(true);
                    return say(format!("外積のべきは {n}∧{n} か {n}^{{∧{k}}} と書いてください（{n}{} だけでは、∧ のべきか、ほかの積か決まりません）", super::say::raised(k)));
                }
                if !(1..=16).contains(&k) {
                    return Err(Halt::Not);
                }
                (1..k).try_fold(v.clone(), |p, _| self.times(p, v.clone(), false))
            }
            _ => Err(Halt::Not),
        }
    }

    /// 逆行列（成分が数のとき。$\mathbb F_p$ でも）
    fn inverse(&self, m: &Map) -> Got<Map> {
        let Some(x) = m.table(&self.s)?.filter(|x| x.cols == x.rows.len()) else { return Err(Halt::Not) };
        let n = x.cols;
        let base = &self.s.ring.base;
        let cells: Option<Vec<Rat>> = x.rows.iter().flat_map(|r| r.iter().map(|c| self.s.rational(c)).chain((0..n).map(|_| None::<Rat>).map(|_| Some(Rat::ZERO)))).collect();
        let Some(mut cells) = cells else { return self.letters_inverse(m) };
        (0..n).for_each(|i| cells[i * 2 * n + n + i] = Rat::ONE);
        let (r, pivots) = fieldnum::canonical::rref(base, &fieldnum::canonical::Mat { rows: n, cols: 2 * n, a: cells });
        if pivots.iter().filter(|p| **p < n).count() < n {
            return say("行列式が 0 なので、逆行列はありません");
        }
        let rows = (0..n).map(|i| (0..n).map(|j| self.s.ring.number(r.at(i, n + j).clone())).collect()).collect();
        let inverse = Matrix::new(rows, n);
        Ok(Map { grade: m.grade, how: if m.grade == Grade::K(1) { How::Induced(inverse) } else { How::Table(inverse) } })
    }

    /// 字句 a..b を、式のままの数の塊に。関数の引数の文字（$\gamma(t)=(\cos t,\sin t)$ の t）は渡した数に替え、ほかの動く文字があれば読めない
    fn whole_text(&self, t: &Scan, a: usize, b: usize, env: &Env) -> Got<Value> {
        if self.cliff.is_some() {
            if let Some(text) = super::clifford::filled(self, t, a, b, env) {
                return Ok(Value::Num(self.s.letter(Letter::Text(text))));
            }
        }
        let mut given: Vec<(usize, String)> = Vec::new();
        for k in a..b {
            if let Some(Tok::Var(v)) = t.tok(k) {
                if let Some(Value::Num(c)) = env.get(v).filter(|x| matches!(x, Value::Num(c) if c.letters().iter().all(|l| matches!(self.s.name(*l), Letter::Named(_) | Letter::Text(_))))) {
                    given.push((k, format!("({})", super::say::Style::Engine.coef(&self.s, c))));
                    continue;
                }
                let bound = env.contains_key(v) || env.keys().any(|n| component(v, n).is_some());
                if bound || matches!(self.sheet.defs.get(v), Some(d) if !matches!(d, Def::Value(_) | Def::Function(..))) {
                    return say("足し算・掛け算でない式の中では、ベクトルや動く文字をまだ使えません");
                }
                if self.sheet.params.contains_key(v) || self.sheet.defs.contains_key(v) {
                    self.note(v);
                }
            }
        }
        if let Some(p) = self.field.p() {
            return say(format!("𝔽{} の元は、整数と分数・文字の足し算と掛け算で書いてください", super::say::below(p as usize)));
        }
        let end = if b < t.len_tokens() { t.start(b) } else { t.len() };
        let (mut text, mut from) = (String::new(), t.start(a));
        for (k, by) in given {
            text.push_str(&t.chars(from, t.start(k)));
            text.push_str(&by);
            from = t.end(k);
        }
        text.push_str(&t.chars(from, end));
        Ok(Value::Num(self.s.letter(Letter::Text(format!("({})", text.trim())))))
    }

    /// 組 $(a,b,\dots)$ のベクトル
    fn tuple(&self, items: &[String], env: &Env) -> Got<Value> {
        let items: Vec<C> = items.iter().map(|i| match self.text(i, env)? {
            Value::Num(c) => Ok(c),
            _ => Err(Halt::Not),
        }).collect::<Got<_>>()?;
        Ok(Value::Elem(Elem::vector(&self.s, &items)))
    }

    fn atom(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        if *at >= end {
            return Err(Halt::Not);
        }
        if let Some(v) = self.clifford_atom(t, at, end, env)? {
            return Ok(v);
        }
        // \bar f(ξ)
        if let Some((f, next)) = barred(t, *at).filter(|(_, n)| t.tok(*n) == Some(&Tok::LParen)) {
            let close = t.close(next).filter(|e| *e < end).ok_or(Halt::Not)?;
            if self.function_like(&f) || self.sheet.defs.contains_key(&format!("bar_{f}")) {
                let x = self.range(t, next + 1, close, env)?;
                *at = close + 1;
                return self.lifted(&f, &x);
            }
            if !self.sheet.params.contains_key(&f) && matches!(self.range(t, next + 1, close, env), Ok(Value::Elem(_))) {
                self.sure.set(true);
                let f = crate::expand::screen_name(&f);
                return say(format!("{f} が決まっていません。{f}(u,v)=u_1v_2−u_2v_1 のように、交代な写像を行で決めてください"));
            }
        }
        let k = *at;
        *at += 1;
        match t.tok(k).cloned().ok_or(Halt::Not)? {
            Tok::Num(v) => {
                let q = num::rat_of_literal(v).ok_or(Halt::Not)?;
                self.s.number(&q).map_or_else(|| say(format!("分母が {} で割り切れる数は使えません", self.field.p().unwrap_or(0))), |c| Ok(Value::Num(c)))
            }
            Tok::Const(_) => self.whole_text(t, k, k + 1, env),
            Tok::Func(Func::NCr) if t.tok(*at) == Some(&Tok::LParen) => {
                let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                let args = t.arguments(*at, close);
                *at = close + 1;
                let [n, k] = args.as_slice() else { return Err(Halt::Not) };
                let (n, k) = (Scan::new(n).ok_or(Halt::Not)?, Scan::new(k).ok_or(Halt::Not)?);
                let (n, k) = (self.count(&n, (0, n.len_tokens()), env, "二項係数の番号")?, self.count(&k, (0, k.len_tokens()), env, "二項係数の番号")?);
                Ok(Value::Num(match (&n, &k) {
                    (Count::Number(n), Count::Number(k)) if (*k).min(n.saturating_sub(*k)) <= 5000 => self.s.ring.number(self.s.ring.base.of(&Rat::from(super::scalar::binomial(*n as u64, *k as u64))).unwrap_or(Rat::ZERO)),
                    (Count::Number(_), Count::Number(_)) => return Err(Halt::Big),
                    _ => general::choose(&self.s, &n.expr(&self.s), &k.expr(&self.s)),
                }))
            }
            Tok::Func(_) | Tok::Recip(..) => {
                if t.tok(*at) == Some(&Tok::Caret) && t.tok(*at + 1) == Some(&Tok::LParen) {
                    *at = t.close(*at + 1).filter(|e| *e < end).ok_or(Halt::Not)? + 1;
                }
                if t.tok(*at) == Some(&Tok::LParen) {
                    *at = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)? + 1;
                } else if matches!(t.tok(*at), Some(Tok::Num(_) | Tok::Var(_) | Tok::Const(_))) && *at < end {
                    *at += 1;
                } else {
                    return Err(Halt::Not);
                }
                self.whole_text(t, k, *at, env)
            }
            Tok::LParen => {
                let close = t.close(k).filter(|e| *e < end && t.tok(*e) == Some(&Tok::RParen)).ok_or(Halt::Not)?;
                *at = close + 1;
                let args = t.arguments(k, close);
                if args.len() > 1 {
                    return self.tuple(&args, env);
                }
                // 剰余の体 (ℤ/5ℤ)
                if is_sym(t.tok(k + 1), 'ℤ') && t.tok(k + 2) == Some(&Tok::Slash) {
                    let to = if is_sym(t.tok(close - 1), 'ℤ') { close - 1 } else { close };
                    let p = self.size_at(t, (k + 3, to), env, "剰余の体の p")?;
                    return Ok(Value::Space(Space { field: prime(p)?, n: 1, kind: Kind::Base, dual: false }));
                }
                self.range(t, k + 1, close, env)
            }
            Tok::LBracket => {
                let close = t.close(k).filter(|e| *e < end && t.tok(*e) == Some(&Tok::RBracket)).ok_or(Halt::Not)?;
                *at = close + 1;
                if let [a, b] = t.arguments(k, close).as_slice() {
                    // 実数の全体 [-∞,∞]
                    return if a.replace(' ', "") == "-∞" && b.trim() == "∞" { Ok(Value::Space(Space { field: Field::R, n: 1, kind: Kind::Base, dual: false })) } else { Err(Halt::Not) };
                }
                self.bracket(self.range(t, k + 1, close, env)?)
            }
            Tok::LMat => {
                let close = t.close(k).filter(|e| *e < end).ok_or(Halt::Not)?;
                *at = close + 1;
                self.matrix(t, k, close, env)
            }
            Tok::Sym(c @ ('ℝ' | 'ℚ' | 'ℂ')) => {
                let field = match c {
                    'ℝ' => Field::R,
                    'ℚ' => Field::Q,
                    _ => Field::C,
                };
                Ok(Value::Space(Space { field, n: 1, kind: Kind::Base, dual: false }))
            }
            Tok::Op(op) => self.op(&op, t, at, end, env),
            Tok::Var(v) => self.var(&v, t, at, end, env),
            _ => Err(Halt::Not),
        }
    }

    fn matrix(&self, t: &Scan, open: usize, close: usize, env: &Env) -> Got<Value> {
        let mut rows: Vec<Vec<C>> = vec![Vec::new()];
        let mut from = open + 1;
        let mut depth = 0i32;
        for k in open + 1..=close {
            let edge = k == close || depth == 0 && matches!(t.tok(k), Some(Tok::Comma | Tok::Semi));
            if edge {
                let Value::Num(c) = self.range(t, from, k, env)? else { return Err(Halt::Not) };
                if let Some(r) = rows.last_mut() {
                    r.push(c);
                }
                if t.tok(k) == Some(&Tok::Semi) {
                    rows.push(Vec::new());
                }
                from = k + 1;
            } else {
                depth += match t.tok(k) {
                    Some(Tok::LParen | Tok::LBracket | Tok::LMat) => 1,
                    Some(Tok::RParen | Tok::RBracket | Tok::RMat) => -1,
                    _ => 0,
                };
            }
        }
        let cols = rows[0].len();
        if rows.iter().any(|r| r.len() != cols) {
            return Err(Halt::Not);
        }
        if cols == 1 {
            let items: Vec<C> = rows.into_iter().flatten().collect();
            return Ok(Value::Elem(Elem::vector(&self.s, &items)));
        }
        Ok(Value::Map(Map::plain(Matrix::new(rows, cols))))
    }

    fn function_like(&self, name: &str) -> bool {
        matches!(self.sheet.defs.get(name), Some(Def::Function(..)))
    }

    fn var(&self, v: &str, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        if matches!(v, "Pf" | "pf") && !self.sheet.defs.contains_key(v) && !self.sheet.params.contains_key(v) {
            return self.pfaffian(t, at, end, env);
        }
        if v == LAMBDA && !matches!(self.sheet.defs.get(v), Some(Def::Value(_) | Def::Sequence(..) | Def::Other)) && !self.sheet.params.contains_key(v) && !env.contains_key(v) {
            return self.lambda(t, at, end, env);
        }
        if v == IDEAL && t.tok(*at) == Some(&Tok::LParen) {
            let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
            let (open, _) = (*at, *at = close + 1);
            return self.ideal(t, open, close, env);
        }
        // 対角行列 diag(2, 3, 5)
        if v == "diag" && t.tok(*at) == Some(&Tok::LParen) && !self.sheet.defs.contains_key(v) {
            let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
            let items: Vec<C> = t.arguments(*at, close).iter().map(|a| match self.text(a, env)? {
                Value::Num(c) => Ok(c),
                _ => Err(Halt::Not),
            }).collect::<Got<_>>()?;
            *at = close + 1;
            let n = items.len();
            if n < 2 {
                return Err(Halt::Not);
            }
            let rows = items.into_iter().enumerate().map(|(i, c)| (0..n).map(|j| if i == j { c.clone() } else { C::default() }).collect()).collect();
            return Ok(Value::Map(Map::plain(Matrix::new(rows, n))));
        }
        if v == FREE && t.tok(*at) == Some(&Tok::LParen) {
            let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
            let n = t.arguments(*at, close).len();
            *at = close + 1;
            self.sure.set(true);
            return Ok(Value::Space(Space { field: self.field, n, kind: Kind::Free, dual: false }));
        }
        // 𝔽_p
        if (v == "vec_F" || v == "𝔽") && !self.sheet.defs.contains_key(v) {
            if t.tok(*at) != Some(&Tok::Sub) {
                return Err(Halt::Not);
            }
            let close = t.close(*at + 1).filter(|e| *e < end).ok_or(Halt::Not)?;
            let p = self.size_at(t, (*at + 2, close), env, "体 𝔽_p の p")?;
            *at = close + 1;
            return Ok(Value::Space(Space { field: prime(p)?, n: 1, kind: Kind::Base, dual: false }));
        }
        if t.tok(*at) == Some(&Tok::Sub) {
            return self.numbered(v, t, at, end, env);
        }
        if t.tok(*at) == Some(&Tok::LParen) && !env.contains_key(v) {
            // テンソル代数 T(V)。T という名前の写像があっても、空間を渡せば代数（T(V)=⨁V^{⊗r} の行があれば、その式）
            if let (true, Some(close)) = (v == "T", t.close(*at).filter(|e| *e < end)) {
                let graded = matches!(self.sheet.defs.get(v), Some(Def::Function(_, b)) if b.contains("@bigoplus"));
                if let (false, Ok(Value::Space(s))) = (graded, self.range(t, *at + 1, close, env)) {
                    if s.kind == Kind::Base {
                        *at = close + 1;
                        return self.surely(Value::Space(Space { kind: Kind::Free, ..s }));
                    }
                }
            }
            // 倍率を決める行を読む間の D(T)
            if let Some(x) = env.get(&format!("{v}()")) {
                *at = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)? + 1;
                return Ok(x.clone());
            }
            if let Some(d) = self.sheet.defs.get(v).filter(|d| matches!(d, Def::Function(..) | Def::Images(_) | Def::Induced(..) | Def::Multiplier(..))) {
                let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                let args = t.arguments(*at, close);
                let given: Vec<Value> = args.iter().map(|a| self.text(a, env)).collect::<Got<_>>()?;
                *at = close + 1;
                self.note(v);
                return self.call(v, d, given);
            }
        }
        self.name(v, env)
    }

    /// 名前 1 つの値
    pub fn name(&self, v: &str, env: &Env) -> Got<Value> {
        if !self.sets.borrow().is_empty() {
            if let Some(x) = self.picked(v, env)? {
                return Ok(x);
            }
        }
        if let Some(x) = env.get(v) {
            // 番号の文字を係数に使えば、体の元
            return Ok(match x {
                Value::Num(c) if c.letters().is_empty() => Value::Num(self.s.number(&self.s.rational(c).unwrap_or(Rat::ZERO)).unwrap_or_default()),
                x => x.clone(),
            });
        }
        // 束縛された文字の成分 u_1
        if let Some((n, k)) = env.keys().find_map(|n| component(v, n).map(|k| (n, k))) {
            return self.part(&env[n], k, n);
        }
        if let Some(d) = self.sheet.defs.get(v) {
            self.note(v);
            return match d {
                Def::Value(text) => self.deeper(|| self.text(text, &Env::new())),
                Def::Function(..) | Def::Images(_) => self.linear(v, self.dim).map(Value::Map),
                // D(u∧v)=Au∧v+u∧Av で決めた写像
                Def::Induced(letters, body) => self.induced_map(v, letters, body).map(Value::Map),
                _ => Err(Halt::Not),
            };
        }
        if self.sheet.params.contains_key(v) {
            return Ok(Value::Num(self.s.letter(Letter::Named(v.into()))));
        }
        let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
        if base.len() < v.len() {
            let k: usize = v[base.len()..].parse().map_err(|_| Halt::Not)?;
            let base = base.trim_end_matches('_');
            if let Some(x) = self.indexed_name(base, k, env)? {
                return Ok(x);
            }
        }
        match v {
            // 恒等写像
            "id" => Ok(Value::Map(Map { grade: Grade::K(1), how: How::Scalar(self.s.ring.one()) })),
            // 単位行列 tI−A。I_3 は大きさの決まったもの
            "I" | "E" if self.identity.get() => Ok(Value::Map(Map { grade: Grade::K(1), how: How::Scalar(self.s.ring.one()) })),
            _ => {
                // 虚数単位の i（`exterior::normal` が名前にする）
                if let Some(c) = self.cliff.as_ref().filter(|_| v == "i") {
                    c.imaginary.set(true);
                }
                Ok(Value::Num(self.s.letter(Letter::Named(v.into()))))
            }
        }
    }

    /// 番号の付いた名前 $v_k$: 数列の項・ベクトルの成分・標準基底
    fn indexed_name(&self, base: &str, k: usize, env: &Env) -> Got<Option<Value>> {
        if let Some(x) = env.get(base) {
            return self.part(x, k, base).map(Some);
        }
        let own = [format!("{base}{k}"), format!("{base}_{k}")];
        if let Some(n) = own.iter().find(|n| self.sheet.defs.contains_key(*n)) {
            return self.name(n, &Env::new()).map(Some);
        }
        if own.iter().any(|n| self.sheet.params.contains_key(n)) {
            return Ok(Some(Value::Num(self.s.letter(Letter::Named(own[0].clone())))));
        }
        match self.sheet.defs.get(base) {
            Some(Def::Sequence(n, body)) => {
                self.note(base);
                let inner = Env::from([(n.clone(), Value::Num(super::scalar::plain(k as i64)))]);
                return self.deeper(|| self.text(body, &inner)).map(Some);
            }
            Some(Def::Value(text)) => {
                self.note(base);
                let x = self.deeper(|| self.text(text, &Env::new()))?;
                return self.part(&x, k, base).map(Some);
            }
            Some(_) => return Err(Halt::Not),
            None => {}
        }
        if matches!(base, "e" | "vec_e" | DUAL) && !self.sheet.params.contains_key(base) {
            self.basis.set(true);
            if k == 0 {
                return say("基本のベクトル e_i の番号は 1 からです");
            }
            if let Some(n) = self.dim.filter(|n| k > *n) {
                if self.cliff.is_some() {
                    return self.outside(k - 1);
                }
                return say(format!("e{} は、{n} 次元の空間にありません", super::say::below(k)));
            }
            let mut x = Ext::zero();
            x.put(&self.s.ring, vec![k - 1], self.s.ring.one());
            return Ok(Some(Value::Elem(Elem { dim: self.dim, x, dual: base == DUAL })));
        }
        Ok(None)
    }

    /// ベクトルの成分
    fn part(&self, x: &Value, k: usize, name: &str) -> Got<Value> {
        // 行列の成分 A_{12}（番号が 2 つとも 1 桁）
        if let (Value::Map(_), 11..=99, true) = (x, k, k % 10 != 0) {
            return self.cell(x, k / 10, k % 10, name).map(Value::Num);
        }
        let Value::Elem(e) = x else { return Err(Halt::Not) };
        if !e.is_degree(1) || k == 0 || e.dim.is_some_and(|n| k > n) {
            return say(format!("{}{} という成分はありません", crate::expand::screen_name(name), super::say::below(k)));
        }
        Ok(Value::Num(e.x.at(&self.s.ring, &[k - 1])))
    }

    /// 字句 `*at` の `_(番号)` の付いた名前
    fn numbered(&self, v: &str, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let close = t.close(*at + 1).filter(|e| *e < end).ok_or(Halt::Not)?;
        if let Some(c) = self.entry(v, t, (*at + 2, close), env)? {
            *at = close + 1;
            return Ok(Value::Num(c));
        }
        let k = self.size_at(t, (*at + 2, close), env, "番号")?;
        *at = close + 1;
        match self.indexed_name(v, k, env)? {
            Some(x) => Ok(x),
            None => Err(Halt::Not),
        }
    }

    /// `Λ^(k)` の後ろ: 空間か写像
    fn lambda(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let mut grade = None;
        if t.tok(*at) == Some(&Tok::Caret) {
            let close = t.close(*at + 1).filter(|e| *e < end).ok_or(Halt::Not)?;
            if !matches!((t.tok(*at + 2), close - *at), (Some(Tok::Var(v)), 3) if v == "∗") {
                grade = Some(self.count(t, (*at + 2, close), env, "Λ の次数")?);
            }
            *at = close + 1;
        }
        self.over_space(grade, t, at, end, env)
    }

    fn over_space(&self, grade: Option<Count>, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        if *at >= end || !matches!(t.tok(*at), Some(Tok::Var(_) | Tok::LParen | Tok::LMat | Tok::Sym('ℝ' | 'ℚ' | 'ℂ') | Tok::LBracket)) {
            return Err(Halt::Not);
        }
        // Λ²T(ξ) は (Λ²T)(ξ)。T(ξ) を先に計算しない
        let named = if let Some(Tok::Var(v)) = t.tok(*at) { (t.tok(*at + 1) == Some(&Tok::LParen) || *at + 1 == end || t.tok(*at + 1) != Some(&Tok::Caret)).then(|| v.clone()) } else { None };
        let x = match named.filter(|v| !matches!(v.as_str(), "vec_F" | "𝔽")) {
            Some(v) => {
                *at += 1;
                self.name(&v, env)?
            }
            None => {
                let mut v = self.atom(t, at, end, env)?;
                while t.tok(*at) == Some(&Tok::Caret) && *at < end && t.tok(*at + 1) == Some(&Tok::LParen) {
                    let close = t.close(*at + 1).filter(|e| *e < end).ok_or(Halt::Not)?;
                    v = self.raised(v, t, (*at + 2, close), env, *at)?;
                    *at = close + 1;
                }
                v
            }
        };
        match x {
            Value::Space(s) if s.kind == Kind::Base => {
                self.sure.set(true);
                Ok(match grade {
                    None => Value::Space(Space { kind: Kind::Whole, ..s }),
                    Some(Count::Number(k)) => Value::Space(Space { kind: Kind::Power(k), ..s }),
                    Some(Count::Letters(k)) => Value::General(General { field: s.field, n: self.s.int(s.n as i64), sort: Sort::Power(k), dual: s.dual }),
                })
            }
            Value::General(g) if g.sort == Sort::Base => {
                self.sure.set(true);
                Ok(Value::General(General { sort: grade.map_or(Sort::Whole, |k| Sort::Power(k.expr(&self.s))), ..g }))
            }
            // 1×1 の行列は、1 成分のベクトルと同じ形で届く
            Value::Elem(e) if e.dim == Some(1) && e.is_degree(1) => {
                self.sure.set(true);
                let m = Map::plain(Matrix::new(vec![e.components(&self.s, 1)], 1));
                match grade {
                    None => m.raised(Grade::All).map(Value::Map),
                    Some(Count::Number(k)) => m.raised(Grade::K(k)).map(Value::Map),
                    Some(Count::Letters(_)) => Err(Halt::Not),
                }
            }
            Value::Map(m) => {
                self.sure.set(true);
                let grade = match grade {
                    None => Grade::All,
                    Some(Count::Number(k)) => Grade::K(k),
                    Some(Count::Letters(c)) => {
                        let n = self.s.named(&[&c]).into_iter().find(|n| !self.sheet.params.contains_key(n)).unwrap_or_default();
                        return say(format!("{} の値を決めてください（Λ の次数に使っています）", crate::expand::screen_name(&n)));
                    }
                };
                m.raised(grade).map(Value::Map)
            }
            _ => Err(Halt::Not),
        }
    }

    fn op(&self, op: &str, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        match op {
            "wedgepow" => {
                let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                let k = self.count(t, (*at + 1, close), env, "Λ の次数")?;
                *at = close + 1;
                self.over_space(Some(k), t, at, end, env)
            }
            "dim" => {
                let mut x = self.factor(t, at, end, env)?;
                // dim V⊗V は dim(V⊗V)
                while is_sym(t.tok(*at), '⊗') && *at < end && matches!(x, Value::Space(_)) {
                    *at += 1;
                    let y = self.factor(t, at, end, env)?;
                    x = self.joined(&Tok::Sym('⊗'), x, y, t, ((0, 0), (0, 0)))?;
                }
                if let Value::General(g) = &x {
                    self.sure.set(true);
                    return g.dimension(&self.s).map(Value::Num);
                }
                let Value::Space(s) = x else { return Err(Halt::Not) };
                match s.dimension()? {
                    Some(n) => Ok(Value::Num(self.s.ring.number(Rat::from(n)))),
                    None => say("テンソル代数は無限次元です。次数ごとの次元 dim V^{⊗r} なら数になります"),
                }
            }
            "det" => {
                // 番号の組の小行列 det A_{ij}
                if let Some(Value::Map(m)) = self.minor(t, at, end, env)? {
                    return self.det(&self.cells(&Value::Map(m))?);
                }
                // det T(…) の括弧は、行列の括弧か、列ベクトルの並び
                if t.tok(*at) == Some(&Tok::LParen) {
                    let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                    let args = t.arguments(*at, close);
                    if args.len() > 1 {
                        *at = close + 1;
                        let v: Vec<Elem> = args.iter().map(|a| if let Value::Elem(e) = self.text(a, env)? { Ok(e) } else { Err(Halt::Not) }).collect::<Got<_>>()?;
                        let cols: Vec<Vec<C>> = v.iter().map(|e| e.components(&self.s, args.len())).collect();
                        if v.iter().any(|e| e.dim.is_some_and(|n| n != args.len()) || !e.is_degree(1)) {
                            return say("det(v₁, …, v_n) には、n 成分のベクトルを n 本渡してください");
                        }
                        return self.det(&Matrix::new(cols, args.len()));
                    }
                }
                let Value::Map(m) = self.factor(t, at, end, env)? else { return Err(Halt::Not) };
                self.det(&self.cells(&Value::Map(m))?)
            }
            "dot" => {
                let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                let args = t.arguments(*at, close);
                *at = close + 1;
                let v: Vec<Value> = args.iter().map(|a| self.text(a, env)).collect::<Got<_>>()?;
                match v.as_slice() {
                    [Value::Elem(u), Value::Elem(v)] => self.dot(u, v),
                    _ => Err(Halt::Not),
                }
            }
            "tr" | "rank" => self.measure(op, t, at, end, env),
            // 成分の微分・点での値は、式のままの塊（描く所が計算する）。`(@diff(s) (cos(s)))` の形だけ
            "diff" | "at" if t.around(*at).first().is_none_or(|o| t.close(*o).is_none_or(|c| c >= end)) => {
                let from = *at - 1;
                let mut to = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)? + 1;
                while op == "diff" && to < end {
                    to = match t.tok(to) {
                        Some(Tok::Op(o)) if o == "diff" => t.close(to + 1).filter(|e| *e < end).ok_or(Halt::Not)? + 1,
                        Some(Tok::LParen) => {
                            to = t.close(to).filter(|e| *e < end).ok_or(Halt::Not)? + 1;
                            break;
                        }
                        _ => return Err(Halt::Not),
                    };
                }
                *at = to;
                self.whole_text(t, from, to, env)
            }
            "eig" | "inv" | "diagonalize" | "jordan" | "ker" => self.beyond(op, t, at, end, env),
            "cdiff" => self.kronecker(t, at, end, env),
            "sumset" => match self.over_sets(t, at, end, env)? {
                Some(v) => Ok(v),
                None => self.pairs(t, at, end, env),
            },
            "bigcap" | "sum" => self.repeated(op == "bigcap", t, at, end, env),
            "bigoplus" => self.graded(t, at, end, env),
            "gauss" => {
                let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
                let v = self.range(t, *at + 1, close, env)?;
                *at = close + 1;
                self.bracket(v)
            }
            _ => Err(Halt::Not),
        }
    }

    /// 行列式: 最高次の誘導写像の倍率
    fn det(&self, m: &Matrix<C>) -> Got<Value> {
        if m.rows.len() > 14 {
            // 数の行列は、今までの行列の道（割り算のある掃き出し）が計算する
            return Err(if m.rows.iter().flatten().all(|c| self.s.rational(c).is_some()) { Halt::Not } else { Halt::Big });
        }
        match core::determinant(&self.s.ring, m) {
            Ok(Some(c)) => Ok(Value::Num(c)),
            Ok(None) => Err(Halt::Big),
            Err(e) => say(e),
        }
    }

    /// 重ねた $\bigwedge_{i=1}^mv_i$・$\sum$
    fn repeated(&self, wedge: bool, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
        let Some(Tok::Var(i)) = t.tok(*at + 1).cloned() else { return Err(Halt::Not) };
        let whole = |a: usize, b: usize| self.whole_at(t, (a, b), env, "番号の範囲");
        let head = (*at + 2, close);
        let body = close + 1;
        *at = body;
        self.skip(t, at, end);
        if !wedge {
            self.skip_wedges(&i, t, at, end);
        }
        let value = |k: i64| -> Got<Value> {
            let mut inner = env.clone();
            inner.insert(i.clone(), Value::Num(super::scalar::plain(k)));
            self.range(t, body, *at, &inner)
        };
        // 中身がベクトルかを、範囲を数える前に見る（集合の ⋂ なら今までの道へ）
        let first = |k: i64| -> Got<()> {
            match value(k) {
                Ok(Value::Elem(_)) => Ok(()),
                Err(Halt::Say(e)) if self.sure.get() || self.basis.get() => Err(Halt::Say(e)),
                _ => Err(Halt::Not),
            }
        };
        let items: Vec<i64> = if t.tok(head.0) == Some(&Tok::Comma) {
            let c = (head.0 + 1..head.1).find(|k| t.tok(*k) == Some(&Tok::Comma)).ok_or(Halt::Not)?;
            if let Count::Letters(top) = self.count(t, (c + 1, head.1), env, "番号の範囲")? {
                return self.binomial_sum(&i, whole(head.0 + 1, c)?, &top, &|env| self.range(t, body, *at, env), env);
            }
            listed(whole(head.0 + 1, c)?, whole(c + 1, head.1)?)?
        } else if t.tok(head.0) == Some(&Tok::Semi) {
            let mid = (head.0 + 1..head.1).find(|k| t.tok(*k) == Some(&Tok::Var(i.clone()))).ok_or(Halt::Not)?;
            if t.tok(mid - 1) == Some(&Tok::Rel(Rel::Le)) && t.tok(mid + 1) == Some(&Tok::Rel(Rel::Le)) {
                if wedge {
                    first(1).or_else(|e| whole(head.0 + 1, mid - 1).and_then(|k| first(k).map_err(|_| e)))?;
                    self.sure.set(true);
                }
                listed(whole(head.0 + 1, mid - 1)?, whole(mid + 2, head.1)?)?
            } else if is_sym(t.tok(mid + 1), '∈') && is_sym(t.tok(mid + 2), '⦃') && t.close(mid + 2) == Some(head.1 - 1) {
                // 書いた順に掛ける
                t.arguments(mid + 2, head.1 - 1).iter().map(|a| self.whole_text_at(a, env, "番号")).collect::<Got<_>>()?
            } else {
                return Err(Halt::Not);
            }
        } else {
            return Err(Halt::Not);
        };
        if items.len() > 100_000 {
            return Err(Halt::Big);
        }
        let mut out = Value::Num(if wedge { self.s.ring.one() } else { self.s.ring.zero() });
        if wedge {
            // 0 個の外積は 1
            let one = out.element(&self.s).ok_or(Halt::Not)?;
            out = Value::Elem(one);
        }
        for k in items {
            let v = value(k)?;
            if wedge && !matches!(v, Value::Elem(_)) {
                return Err(Halt::Not);
            }
            out = if wedge { out.wedge(&self.s, &v)? } else { out.plus(&self.s, &v, false)? };
            self.sure.set(self.sure.get() || wedge);
            if self.s.stopped() {
                return Err(Halt::Big);
            }
        }
        Ok(out)
    }

    /// 上の端が文字の和: $\sum_{k=0}^n c\binom nk=c\,2^n$ だけ
    fn binomial_sum(&self, i: &str, low: i64, top: &C, body: &dyn Fn(&Env) -> Got<Value>, env: &Env) -> Got<Value> {
        let k = self.s.letter(Letter::Moving(format!("·{i}")));
        let mut inner = env.clone();
        inner.insert(i.to_string(), Value::Num(k.clone()));
        let Value::Num(c) = body(&inner)? else { return Err(Halt::Not) };
        let own = general::choose(&self.s, top, &k);
        let id = own.letters();
        let parts = c.split(|v| id.contains(&v));
        let one: Vec<_> = parts.iter().collect();
        match one.as_slice() {
            [(m, rest)] if low == 0 && id.len() == 1 && matches!(m.as_slice(), [(_, 1)]) && !rest.letters().iter().any(|v| k.letters().contains(v)) => Ok(Value::Num(self.s.ring.mul(rest, &general::two(&self.s, top)))),
            _ if self.sure.get() => say("上の端が文字の和は、∑_{k=0}^{n} dim Λ^k V（二項係数のすべての和）だけ計算できます"),
            _ => Err(Halt::Not),
        }
    }

    /// 次数で分けた直和 $\bigoplus_{r\ge0}V^{\otimes r}$・$\bigoplus_{k=0}^n\Lambda^kV$
    fn graded(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
        let args = t.arguments(*at, close);
        let [r, low, high] = args.as_slice() else { return Err(Halt::Not) };
        let Some(Tok::Var(r)) = Scan::new(r).and_then(|s| s.tok(0).cloned()) else { return Err(Halt::Not) };
        let from = close + 1;
        *at = from;
        self.skip(t, at, end);
        let low = self.whole_text_at(low, env, "直和の始まり")?;
        let mut inner = env.clone();
        inner.insert(r.clone(), Value::Num(super::scalar::plain(low.max(0))));
        let first = self.range(t, from, *at, &inner)?;
        if !matches!(first, Value::Space(_) | Value::General(_)) {
            return Err(Halt::Not);
        }
        // 次数は、書いた文字そのもの（V^{⊗2r} などは、次数の全部ではない）
        let plain = (from..*at).any(|k| t.tok(k) == Some(&Tok::Var(r.clone())) && matches!(t.tok(k - 1), Some(Tok::LParen | Tok::Sym('⊗'))) && t.tok(k + 1) == Some(&Tok::RParen));
        if !plain || low < 0 {
            return say("直和は、次数を 1 つずつ動かす形（⨁_{r≥0} V^{⊗r}・⨁_{k=0}^{n} Λ^k V）で書いてください");
        }
        self.sure.set(true);
        let endless = high.trim() == "∞";
        let top = || Scan::new(high).ok_or(Halt::Not).and_then(|h| self.count(&h, (0, h.len_tokens()), env, "直和の終わり"));
        match first {
            Value::Space(Space { kind: Kind::Tensors(_), n, field, dual }) if endless && low == 0 => Ok(Value::Space(Space { kind: Kind::Free, n, field, dual })),
            Value::Space(s) if matches!(s.kind, Kind::Power(_)) => Ok(match if endless { Count::Number(s.n) } else { top()? } {
                Count::Number(h) if low == 0 && h >= s.n => Value::Space(Space { kind: Kind::Whole, ..s }),
                Count::Number(h) => Value::Space(Space { kind: Kind::Graded(low as usize, h), ..s }),
                Count::Letters(h) if low == 0 => Value::General(General { field: s.field, n: self.s.int(s.n as i64), sort: Sort::UpTo(h), dual: s.dual }),
                Count::Letters(_) => return say("上の端が文字の直和は、次数 0 から始めてください"),
            }),
            Value::General(g) if matches!(g.sort, Sort::Power(_)) && low == 0 => {
                let sort = if endless { Sort::Whole } else { Sort::UpTo(top()?.expr(&self.s)) };
                Ok(Value::General(General { sort, ..g }))
            }
            Value::General(_) => say("次元が文字の空間の直和は、⨁_{k=0}^{n} Λ^k V だけ使えます"),
            _ => say("テンソル代数は、次数 0 から ∞ までの直和 ⨁_{r≥0} V^{⊗r} です"),
        }
    }

    // ---- 商 ----

    /// 両側イデアル `{ideal}(v⊗v∣v∈V)`・`{ideal}(e_(i)^(2),e_(i)e_(j)+e_(j)e_(i))`
    pub fn ideal(&self, t: &Scan, open: usize, close: usize, env: &Env) -> Got<Value> {
        self.sure.set(true);
        let mut inner = env.clone();
        let mut dim = None;
        let bar = (open + 1..close).find(|k| is_sym(t.tok(*k), '∣'));
        if let Some(bar) = bar {
            // 条件 u,v∈V
            let member = (bar + 1..close).find(|k| is_sym(t.tok(*k), '∈')).ok_or_else(|| Halt::Say("イデアルの条件は、v ∈ V のように書いてください".into()))?;
            let Value::Space(s) = self.range(t, member + 1, close, env)? else { return say("イデアルの条件は、v ∈ V のように書いてください") };
            for k in bar + 1..member {
                if let Some(Tok::Var(v)) = t.tok(k) {
                    inner.insert(v.clone(), Value::Elem(self.moving(v, s.n)));
                }
            }
            dim = Some(s.n);
        }
        let mut relations = Vec::new();
        let old = self.free.replace(true);
        let made = (|| {
            for g in Scan::new(&format!("({})", t.chars(t.end(open), t.start(bar.unwrap_or(close))))).map(|g| { let e = g.len_tokens() - 1; g.arguments(0, e) }).unwrap_or_default() {
                relations.extend(self.relation(&g, &inner, dim.or(self.dim))?);
            }
            Ok(())
        })();
        self.free.set(old);
        made?;
        let n = dim.or(self.dim).unwrap_or_else(|| relations.iter().flat_map(|r: &Tensor<Rat>| r.terms.keys().flatten()).max().map_or(0, |k| k + 1));
        Ok(Value::Ideal(Box::new(Quotient { n, relations })))
    }

    /// 関係 1 つの、数の係数の関係の並び（番号の文字 i, j は全部、動く文字は係数ごと）
    fn relation(&self, text: &str, env: &Env, dim: Option<usize>) -> Got<Vec<Tensor<Rat>>> {
        let mut out = Vec::new();
        for (_, inner) in self.every_index(text, env, dim)? {
            let v = self.text(text, &inner)?;
            let Some(x) = Ten::of(&v, &self.s) else { return say("イデアルの元は、テンソル（v⊗v など）で書いてください") };
            // 動く文字の係数ごとに分ける（動く文字の値の全部が張る空間 = 係数の張る空間）
            let mut parts: BTreeMap<_, Tensor<Rat>> = BTreeMap::new();
            for (word, c) in &x.x.terms {
                for (m, rest) in c.split(|v| self.s.moves(v)) {
                    let Some(q) = self.s.rational(&rest) else { return say("イデアルの関係の係数は、数で書いてください") };
                    parts.entry(m).or_default().put(&self.s.ring.base, word.clone(), q);
                }
            }
            for p in parts.into_values() {
                match p.degree() {
                    Some(None) => {}
                    Some(Some(d)) if d >= 1 => out.push(p),
                    _ => return say("イデアルの関係は、次数のそろったテンソル（v⊗v など）だけが使えます"),
                }
            }
        }
        Ok(out)
    }

    /// 動く文字のベクトル $v=\sum v_ie_i$
    pub fn moving(&self, name: &str, n: usize) -> Elem {
        let items: Vec<C> = (1..=n).map(|i| self.s.letter(Letter::Moving(format!("{name}_{i}")))).collect();
        Elem::vector(&self.s, &items)
    }

    /// クリフォードの行で、番号でない元に付けた名前（$i=e_2e_3$ を決めた一覧の $e_i$ の i）か
    fn index_only(&self, v: &str) -> bool {
        self.cliff.is_some() && matches!(self.sheet.defs.get(v), Some(Def::Value(b)) if Scan::new(b).is_some_and(|s| s.names().iter().any(|n| n == "vec_e" || unit(n).is_some())))
    }

    /// 決めていない番号の文字 $e_i,e_j$ に、番号を入れた環境の全部。
    ///
    /// 式は番号の大小だけで決まるので、書いてある番号の最大 + 文字の数までを調べれば、全部の番号について言える
    pub fn every_index(&self, text: &str, env: &Env, dim: Option<usize>) -> Got<Vec<(Vec<(String, usize)>, Env)>> {
        let t = Scan::new(text).ok_or(Halt::Not)?;
        let mut letters: Vec<String> = Vec::new();
        let bound = Reader::bound_indices(&t);
        let mut top = 0;
        for k in 0..t.len_tokens() {
            let basis = matches!(t.tok(k), Some(Tok::Var(v)) if v == "vec_e" || v == DUAL);
            if let (true, Some(Tok::Sub), Some(close)) = (basis, t.tok(k + 1), t.close(k + 2)) {
                for j in k + 3..close {
                    match t.tok(j) {
                        Some(Tok::Var(v)) if !letters.contains(v) && !bound.contains(v) && !env.contains_key(v) && !self.sheet.params.contains_key(v) && (!self.sheet.defs.contains_key(v) || self.index_only(v)) => letters.push(v.clone()),
                        Some(Tok::Num(n)) => top = top.max(*n as usize + 1),
                        _ => {}
                    }
                }
            }
            if let Some(Tok::Var(v)) = t.tok(k) {
                top = top.max(unit(v).unwrap_or(0));
            }
        }
        // クリフォードの積は、番号ごとに計量の値が違うので、全部の番号
        let enough = if self.cliff.is_some() { usize::MAX } else { top + letters.len() };
        let most = dim.unwrap_or(top + letters.len()).min(enough).max(usize::from(dim != Some(0)));
        let mut out = vec![(Vec::new(), env.clone())];
        for l in &letters {
            if out.len() * most > MANY {
                return Err(Halt::Big);
            }
            out = out.into_iter().flat_map(|(at, e)| (1..=most).map(move |k| (at.clone(), e.clone(), k))).map(|(mut at, mut e, k)| {
                at.push((l.clone(), k));
                e.insert(l.clone(), Value::Num(super::scalar::plain(k as i64)));
                (at, e)
            }).collect();
        }
        Ok(out)
    }

    /// 類 […] の割る関係。式の一覧の商 $T(V)/I$ の行を探す
    fn divided(&self) -> Got<std::rc::Rc<Divided>> {
        if let Some(d) = self.divided.borrow().clone() {
            return Ok(d);
        }
        let mut found: Option<(String, std::rc::Rc<Divided>)> = None;
        for (name, def) in &self.sheet.defs {
            let (letters, body) = match def {
                Def::Value(b) => (&[][..], b),
                Def::Function(l, b) if l.len() == 1 => (l.as_slice(), b),
                _ => continue,
            };
            if !body.contains('/') || !body.contains(['T', '{']) {
                continue;
            }
            self.divided.replace(None);
            let env = letters.iter().filter_map(|l| if let Some(Def::Value(v)) = self.sheet.defs.get(l) { Some((l.clone(), self.text(v, &Env::new()).ok()?)) } else { None }).collect_tree();
            if !matches!(self.deeper(|| self.text(body, &env)), Ok(Value::Space(_))) {
                continue;
            }
            let Some(d) = self.divided.borrow().clone() else { continue };
            self.note(name);
            if let Some((other, old)) = &found {
                if old.by != d.by {
                    return say(format!("商が 2 つあります（{} と {}）。類 […] を使うときは、割る関係を 1 つにしてください", super::say::name(other), super::say::name(name)));
                }
            }
            found = Some((name.clone(), d));
        }
        let Some((_, d)) = found else { return say("類 […] の、割る関係が決まっていません。I=⟨v⊗v∣v∈V⟩ と Λ(V)=T(V)/I の行を足してください") };
        *self.divided.borrow_mut() = Some(d.clone());
        Ok(d)
    }

    /// $T(V)/I$
    fn quotient(&self, v: &Space, i: &Quotient<Rat>) -> Got<Value> {
        self.sure.set(true);
        if v.kind != Kind::Free {
            return say("イデアルで割れるのは、テンソル代数 T(V) です");
        }
        if v.n > 12 {
            return Err(Halt::Big);
        }
        let by = Quotient { n: v.n, relations: i.relations.clone() };
        if by.relations.iter().any(|r| r.terms.keys().flatten().any(|k| *k >= v.n)) {
            return say(format!("{} 次元の空間に無い e_i が、割る関係の中にあります", v.n));
        }
        let exterior = by.is_exterior(&self.s.ring.base, MANY).ok_or(Halt::Big)?;
        *self.divided.borrow_mut() = Some(std::rc::Rc::new(Divided { by, exterior }));
        Ok(Value::Space(Space { kind: if exterior { Kind::Whole } else { Kind::Divided }, ..v.clone() }))
    }

    /// 並べて書いた積の決まり（$e_i^2=0$・$e_je_i=-e_ie_j$ の行）が作る商
    pub fn presented(&self) -> Got<Option<std::rc::Rc<Divided>>> {
        if let Some(d) = self.divided.borrow().clone() {
            return Ok(Some(d));
        }
        let rows = rules(&self.sheet.lines);
        if rows.is_empty() {
            return Ok(None);
        }
        let n = self.dim.unwrap_or_else(|| self.sheet.lines.iter().flat_map(|l| Scan::new(l).map(|s| s.names()).unwrap_or_default()).filter_map(|v| unit(&v)).max().unwrap_or(0).max(2));
        if n > 12 {
            return Err(Halt::Big);
        }
        let old = self.free.replace(true);
        let made = rows.iter().try_fold(Vec::new(), |mut all, l| {
            let (a, b) = l.split_once('=').ok_or(Halt::Not)?;
            all.extend(self.relation(&format!("({a})-({b})"), &Env::new(), Some(n))?);
            Ok(all)
        });
        self.free.set(old);
        let by = Quotient { n, relations: made? };
        let exterior = by.is_exterior(&self.s.ring.base, MANY).ok_or(Halt::Big)?;
        let d = std::rc::Rc::new(Divided { by, exterior });
        *self.divided.borrow_mut() = Some(d.clone());
        Ok(Some(d))
    }

    /// 類 $[x]$
    fn bracket(&self, v: Value) -> Got<Value> {
        match v {
            // [Λ²A] は、その行列
            Value::Map(m) if m.grade != Grade::K(1) => {
                let how = m.table(&self.s)?.map_or(m.how.clone(), How::Table);
                Ok(Value::Map(Map { grade: m.grade, how }))
            }
            Value::Ten(t) => {
                self.sure.set(true);
                let d = self.divided()?;
                self.class(&d, t)
            }
            Value::Elem(e) if self.divided().is_ok() => Ten::of(&Value::Elem(e), &self.s).ok_or(Halt::Not).and_then(|t| { let d = self.divided()?; self.class(&d, t) }),
            _ => Err(Halt::Not),
        }
    }

    /// テンソルの類。割る関係が外積代数のものなら、$\Lambda V$ の元
    fn class(&self, d: &Divided, t: Ten) -> Got<Value> {
        let dim = Some(d.by.n);
        if t.dim.is_some_and(|n| Some(n) != dim) || t.top().is_some_and(|k| k >= d.by.n) {
            return say(format!("{} 次元の空間のテンソルを、{} 次元の空間の商で考えることはできません", t.dim.or(t.top().map(|k| k + 1)).unwrap_or(0), d.by.n));
        }
        if d.exterior {
            return Ok(Value::Elem(Elem::new(dim, t.x.alternated(&self.s.ring))));
        }
        // 文字の単項式ごとに、数の係数のテンソルを割る
        let mut parts: BTreeMap<_, Tensor<Rat>> = BTreeMap::new();
        for (word, c) in &t.x.terms {
            for (m, q) in &c.terms {
                parts.entry(m.clone()).or_default().put(&self.s.ring.base, word.clone(), q.clone());
            }
        }
        let mut out = Tensor::default();
        for (m, p) in parts {
            let p = d.by.reduced(&self.s.ring.base, &p, MANY / 4).ok_or(Halt::Big)?;
            for (word, q) in p.terms {
                out.put(&self.s.ring, word, C { terms: BTreeMap::from([(m.clone(), q)]) });
            }
        }
        Ok(Value::Class(Ten { dim, x: out }))
    }

    // ---- 写像 ----

    /// 調べる次元の順: 決まっていればそれだけ
    pub fn sizes(&self, want: Option<usize>) -> Vec<usize> {
        match want.or(self.dim) {
            Some(n) => vec![n],
            None => vec![2, 3, 1, 4, 5, 6, 7, 8],
        }
    }

    /// 決めた写像を呼び出した値
    pub fn call(&self, name: &str, d: &Def, given: Vec<Value>) -> Got<Value> {
        match d {
            Def::Function(letters, body) => {
                // 引数が 1 つの写像に T(2,3) と渡したら、点 (2,3)。逆に T(x,y) に点 1 つを渡したら、成分ごとに
                let given = match (letters.len(), given.as_slice()) {
                    (1, [_, _, ..]) => {
                        let items: Vec<C> = given.iter().map(|v| if let Value::Num(c) = v { Ok(c.clone()) } else { Err(Halt::Not) }).collect::<Got<_>>()?;
                        vec![Value::Elem(Elem::vector(&self.s, &items))]
                    }
                    (n, [Value::Elem(e)]) if n > 1 && e.is_degree(1) && e.dim.is_none_or(|d| d == n) => e.components(&self.s, n).into_iter().map(Value::Num).collect(),
                    _ => given,
                };
                if let ([_], [Value::Space(s)]) = (letters.as_slice(), given.as_slice()) {
                    // T(V)=⨁…・Λ(V)=T(V)/I
                    let inner = Env::from([(letters[0].clone(), Value::Space(s.clone()))]);
                    return self.deeper(|| self.text(body, &inner));
                }
                if letters.len() != given.len() {
                    return say(format!("{} の引数の数が違います", crate::expand::pretty_name(name)));
                }
                // ベクトルの写像に、2 次以上の元は渡せない
                if self.cliff.is_none() && given.iter().any(|v| matches!(v, Value::Elem(e) if !e.is_degree(1))) {
                    self.sure.set(true);
                    let n = crate::expand::pretty_name(name);
                    return say(format!("{n} はベクトルに使います。外積の元には、Λ²{n} のように次数を付けるか、{n} の誘導する写像 {n}̄ を使ってください"));
                }
                // 次元の決まっていない e_1 は、写像の次元に合わせる
                let inner: Env = letters.iter().cloned().zip(given).collect_tree();
                self.deeper(|| self.text(body, &inner))
            }
            Def::Multiplier(letter, line) => match given.as_slice() {
                [Value::Map(m)] => {
                    self.sure.set(true);
                    self.deeper(|| super::answer::multiplier(self, name, letter, line, m)).map(Value::Num)
                }
                _ => Err(Halt::Not),
            },
            Def::Images(_) => {
                let m = self.linear(name, None)?;
                match given.as_slice() {
                    [v] => self.times(Value::Map(m), v.clone(), false),
                    _ => {
                        let items: Vec<C> = given.iter().map(|v| if let Value::Num(c) = v { Ok(c.clone()) } else { Err(Halt::Not) }).collect::<Got<_>>()?;
                        m.apply(&self.s, &Elem::vector(&self.s, &items)).map(Value::Elem)
                    }
                }
            }
            Def::Induced(letters, body) => match given.as_slice() {
                [x] => {
                    self.sure.set(true);
                    self.lift(name, letters, body, x)
                }
                _ => Err(Halt::Not),
            },
            _ => Err(Halt::Not),
        }
    }

    /// 決めた写像を、行列に
    pub fn linear(&self, name: &str, want: Option<usize>) -> Got<Map> {
        match self.sheet.defs.get(name) {
            Some(Def::Images(cols)) => {
                let n = cols.keys().max().copied().unwrap_or(0);
                if (1..=n).any(|k| !cols.contains_key(&k)) || want.is_some_and(|w| w != n) {
                    return say(format!("{} の、基本ベクトルの像がすべては決まっていません", crate::expand::pretty_name(name)));
                }
                let cols: Vec<Elem> = cols.values().map(|b| match self.deeper(|| self.text(b, &Env::new()))? {
                    Value::Elem(e) if e.is_degree(1) => Ok(e),
                    _ => Err(Halt::Not),
                }).collect::<Got<_>>()?;
                let rows = cols.iter().filter_map(|e| e.dim).max().unwrap_or_else(|| cols.iter().filter_map(Elem::top).max().map_or(1, |k| k + 1).max(n));
                Ok(Map::plain(Matrix::new(cols.iter().map(|e| e.components(&self.s, rows)).collect(), rows).transposed()))
            }
            Some(Def::Function(letters, body)) => {
                let count = letters.len();
                let sizes = if count > 1 { vec![count] } else { self.sizes(want) };
                let mut why = Halt::Not;
                for n in sizes {
                    let x = self.moving("·", n);
                    let inner: Env = if count > 1 { letters.iter().cloned().zip(x.components(&self.s, n).into_iter().map(Value::Num)).collect_tree() } else { Env::from([(letters[0].clone(), Value::Elem(x.clone()))]) };
                    match self.deeper(|| self.text(body, &inner)) {
                        Ok(Value::Elem(e)) if e.is_degree(1) => {
                            let rows = e.dim.unwrap_or(n);
                            let mut m = vec![vec![self.s.ring.zero(); n]; rows];
                            for (i, c) in e.components(&self.s, rows).iter().enumerate() {
                                for (mono, rest) in c.split(|v| self.s.moves(v)) {
                                    let at = match mono.as_slice() {
                                        [(v, 1)] => (0..n).find(|j| x.x.terms.get(&vec![*j]).is_some_and(|c| c.letters().contains(v))),
                                        _ => None,
                                    };
                                    let Some(j) = at else { return say(format!("{} は線型でないので、外積の写像 Λ^k を作れません", crate::expand::pretty_name(name))) };
                                    m[i][j] = rest;
                                }
                            }
                            return Ok(Map::plain(Matrix::new(m, n)));
                        }
                        Ok(_) => return Err(Halt::Not),
                        Err(e) => why = e,
                    }
                }
                Err(why)
            }
            _ => Err(Halt::Not),
        }
    }

    /// $\bar f(\xi)$
    fn lifted(&self, f: &str, x: &Value) -> Got<Value> {
        let own = format!("bar_{f}");
        let (name, letters, body) = match (self.sheet.defs.get(f), self.sheet.defs.get(&own)) {
            (_, Some(Def::Induced(l, b))) => (own.as_str(), l, b),
            (Some(Def::Function(l, b)), _) => (f, l, b),
            _ => return Err(Halt::Not),
        };
        if !matches!(x, Value::Elem(_)) {
            return Err(Halt::Not);
        }
        self.sure.set(true);
        self.note(name);
        self.note(f);
        self.lift(f, letters, body, x)
    }

    /// 多重線型な $f$ の、値の表。1 次でない文字があれば、その名前を言う
    pub fn multilinear(&self, name: &str, letters: &[String], body: &str, n: usize) -> Got<Multilinear> {
        let v: Vec<Elem> = letters.iter().map(|l| self.moving(&format!("·{l}"), n)).collect();
        let inner: Env = letters.iter().cloned().zip(v.iter().cloned().map(Value::Elem)).collect_tree();
        let value = self.deeper(|| self.text(body, &inner))?;
        let (scalar, dim, terms) = match value {
            Value::Num(c) => (true, None, BTreeMap::from([(Vec::new(), c)])),
            Value::Elem(e) => (false, e.dim, e.x.terms),
            _ => return Err(Halt::Not),
        };
        let place = |id: u32| v.iter().enumerate().find_map(|(g, e)| e.x.terms.iter().find(|(_, c)| c.letters().contains(&id)).map(|(k, _)| (g, k[0])));
        let mut parts = BTreeMap::new();
        for (key, c) in terms {
            let mut table = Tensor::default();
            for (mono, rest) in c.split(|v| self.s.moves(v)) {
                let at: Vec<(usize, usize, u32)> = mono.iter().filter_map(|(id, d)| place(*id).map(|(g, i)| (g, i, *d))).collect();
                let times = |g: usize| at.iter().filter(|a| a.0 == g).map(|a| a.2).sum::<u32>();
                if let Some(g) = (0..letters.len()).find(|g| times(*g) != 1) {
                    return say(format!("{} は {} について 1 次でないので、外積からの線型写像になりません", crate::expand::pretty_name(name), crate::expand::screen_name(&letters[g])));
                }
                table.put(&self.s.ring, (0..letters.len()).map(|g| at.iter().find(|a| a.0 == g).map_or(0, |a| a.1)).collect(), rest);
            }
            parts.insert(key, table);
        }
        Ok(Multilinear { parts, scalar, dim })
    }

    /// 普遍性: 交代な $f$ から決まる線型写像の値 $\bar f(\xi)$。交代でなければ、破れる組を言う
    pub fn lift(&self, name: &str, letters: &[String], body: &str, x: &Value) -> Got<Value> {
        let Value::Elem(x) = x else { return Err(Halt::Not) };
        if !x.is_degree(letters.len()) {
            return say(format!("{} から決まる写像は、{} 次の元に使います", crate::expand::pretty_name(name), letters.len()));
        }
        let mut why = Halt::Not;
        for n in self.sizes(x.dim).into_iter().filter(|n| x.top().is_none_or(|k| k < *n)) {
            let f = match self.multilinear(name, letters, body, n) {
                Ok(f) => f,
                Err(e @ Halt::Say(_)) if self.dim.or(x.dim).is_none() => {
                    why = e;
                    continue;
                }
                Err(e) => return Err(e),
            };
            if let Some(why) = super::answer::flaw(self, name, &f) {
                return say(why);
            }
            let mut out = Ext::zero();
            for (key, table) in &f.parts {
                for (i, c) in &x.x.terms {
                    if let Some(v) = table.terms.get(i) {
                        out.put(&self.s.ring, key.clone(), self.s.ring.mul(c, v));
                    }
                }
            }
            return Ok(if f.scalar { Value::Num(out.at(&self.s.ring, &[])) } else { Value::Elem(Elem::new(f.dim, out)) });
        }
        Err(why)
    }
}

/// 素数の体か
fn prime(p: usize) -> Got<Field> {
    if p <= 1_000_000 && fieldnum::canonical::is_prime(p as u64) {
        Ok(Field::P(p as u64))
    } else {
        say(format!("𝔽_p の p は、100 万までの素数にしてください（{p} です）"))
    }
}

/// 文字 `u` の成分 `u1` の番号
fn component(v: &str, letter: &str) -> Option<usize> {
    let d = v.strip_prefix(letter)?.trim_start_matches('_');
    (!d.is_empty()).then(|| d.parse::<usize>().ok())?
}

/// 積の決まりの行: 番号の文字で書いた $e_i^2=0$・$e_ie_j=-e_je_i$ の全部。無ければ、番号で書いた $e_1^2=0$・$e_1e_2=-e_2e_1$ の全部
pub(super) fn rules(lines: &[String]) -> Vec<&String> {
    let some = |letters: bool| lines.iter().filter(|l| relation_row(l) == Some(letters)).collect::<Vec<_>>();
    let general = some(true);
    if general.is_empty() { some(false) } else { general }
}

/// 両辺が、並べて書いた基底の積の和だけの等式か（∧ の行は、ふつうの等式）。`Some(true)` は、番号の文字があるもの
pub(super) fn relation_row(line: &str) -> Option<bool> {
    let (a, b) = line.split_once('=')?;
    if !line.contains('e') || line.contains(['∧', '⊗', '⦃', '∣', '@']) {
        return None;
    }
    let (mut products, mut letters) = (0, false);
    for side in [a, b] {
        let t = Scan::new(side)?;
        let (mut k, mut run) = (0, 0);
        while k < t.len_tokens() {
            match t.tok(k)? {
                Tok::Var(v) if v == "vec_e" && t.tok(k + 1) == Some(&Tok::Sub) => {
                    letters |= matches!(t.tok(k + 3), Some(Tok::Var(_)));
                    k = t.close(k + 2)?;
                    run += 1;
                }
                Tok::Var(v) if unit(v).is_some() => run += 1,
                // べきは、すぐ前の基底の積
                Tok::Caret if run > 0 => {
                    k = t.close(k + 1)?;
                    run += 1;
                }
                Tok::Plus | Tok::Minus => run = 0,
                Tok::Num(_) | Tok::Star => {}
                _ => return None,
            }
            products += usize::from(run == 2);
            k += 1;
        }
    }
    (products > 0).then_some(letters)
}

/// 字句の範囲を、番号を抜いた文の並びと、番号の文に分ける: `Tv_(n)` → ["Tv", ""], ["n"]
fn indexed(t: &Scan, (a, b): (usize, usize)) -> Option<(Vec<String>, Vec<String>)> {
    let (mut skeleton, mut slots) = (vec![String::new()], Vec::new());
    let mut k = a;
    while k < b {
        match t.tok(k)? {
            Tok::Sub => {
                let close = t.close(k + 1).filter(|e| *e < b)?;
                slots.push(t.chars(t.start(k + 2), t.start(close)).trim().to_string());
                skeleton.push(String::new());
                k = close;
            }
            Tok::Var(v) => {
                let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
                skeleton.last_mut()?.push_str(&crate::views::written(base));
                if base.len() < v.len() {
                    slots.push(v[base.len()..].to_string());
                    skeleton.push(String::new());
                }
            }
            _ => skeleton.last_mut()?.push_str(&t.chars(t.start(k), t.end(k))),
        }
        k += 1;
    }
    Some((skeleton, slots))
}

/// 番号の範囲 a..=b を並べる。並べるだけでメモリがあふれる長さ（スライダーを 10⁹ にした Σ_{j=2}^{d}）は断る
fn listed(a: i64, b: i64) -> Got<Vec<i64>> {
    const MOST: i64 = 1 << 24;
    if b.saturating_sub(a) >= MOST {
        return Err(Halt::Say(format!("番号の範囲が大きすぎて並べられません（{a} から {b} まで）")));
    }
    Ok((a..=b).collect())
}
