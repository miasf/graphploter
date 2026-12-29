//! 式の一覧の中のテンソル [`Sheet`] と、式の値の計算。
//!
//! 式は計算エンジンの解析器で読み（下ごしらえは [`super::text`]）、テンソルの所だけをここで計算する。ほかの所（関数・根号・場合分け）は、
//! 今までの厳密値の道にそのまま渡す。値はいつも [`Tensor`]（数は軸 0 本）で、成分は聞かれた番号だけ計算する

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::text::{self, plain};
use super::value::{contraction, places, say, Got, Halt, Tensor};
use crate::eval::Params;
use crate::exact::term::{self, Term};
use crate::exact::{self, num};
use crate::expand::{Def, Defs};
use crate::parser::{BinOp, Expr, Formula};

/// 式の中だけの名前の値（番号の文字 → 今の番号）
pub(super) type Env = Vec<(String, usize)>;

/// 左辺の番号 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Place {
    /// 文字（行の中だけの名前）
    Letter(String),
    /// 留めた番号
    At(usize),
    /// `:`
    All,
}

/// 決め方 1 つ（1 行）
pub(super) struct Rule {
    /// 左辺の番号（`T=…` なら None）
    pub places: Option<Vec<Place>>,
    pub body: Expr,
    /// 書いてある番号の範囲（文字 → 1 から何まで）
    pub ranges: BTreeMap<String, usize>,
}

/// 式の一覧
pub(crate) struct Sheet {
    pub(super) defs: Rc<Defs>,
    pub(super) params: Params,
    /// テンソルを決めた行
    pub(super) rules: RefCell<BTreeMap<String, Rc<Vec<Rule>>>>,
    /// `T∈ℝ^(2×3×3)` で決めた形
    pub(super) shapes: BTreeMap<String, Vec<usize>>,
    /// 範囲だけの行 `1<=i<=2,1<=j<=3`
    pub(super) ranges: BTreeMap<String, usize>,
    /// 求めたテンソル
    pub(super) made: RefCell<BTreeMap<String, Option<Got<Tensor>>>>,
    /// 計算の途中の名前（自分自身を使う定義を止める）
    busy: RefCell<Vec<String>>,
    /// 決めていないベクトル（$T(u,v,w)$ に入れた名前 → 成分の数）。成分は文字 $u_1,u_2,\dots$ のまま
    pub(super) generic: RefCell<BTreeMap<String, usize>>,
    /// 決めていない数の文字（$T(ap+bq,v,w)$ の a, b・∀a∈ℝ の a）。文字のまま計算する
    pub(super) scalars: RefCell<BTreeSet<String>>,
    /// $e_i$ の空間の次元を、書いてある番号の最大とした
    pub(super) guessed: Cell<usize>,
    /// 番号と値の組の集合で決めた名前
    pub(super) sets: RefCell<BTreeSet<String>>,
}

/// テンソルの計算に使う命令の名前（同じ名前の定義があれば、そちら）
pub(super) const WORDS: &[&str] = &["einsum", "Sym", "sym", "Alt", "alt", "shape", "size", "ndim"];

fn is_word(op: &str, words: &[&str]) -> bool {
    words.contains(&op)
}

/// 式の節の、番号の並び
fn listed(index: &Expr) -> Vec<Expr> {
    if let Expr::Tuple(v) = index { v.clone() } else { vec![index.clone()] }
}

/// 番号の置き換えの節: `@tnpick(k, p₁, …, pₙ)` は pₖ
const PICK: &str = "tnpick";

/// $\sum_{\sigma\in S_n}$ の、文字・n・中身
fn over_permutations(e: &Expr) -> Option<(&str, usize, &Expr)> {
    let Expr::Op { op, args } = e else { return None };
    let [Expr::Var(v), Expr::Cond(c), body] = args.as_slice() else { return None };
    let Formula::In(Expr::Var(w), crate::parser::SetE::Named(set)) = &**c else { return None };
    let n = set.strip_prefix('S')?.trim_start_matches('_').parse().ok()?;
    (op == "sumset" && v == w).then_some((v, n, body))
}

/// 集合の無い `@sumset(j; ⊤)`・`@sumset((i,j); ⊤)` の、番号の文字と中身
fn open_sum(e: &Expr) -> Option<(Vec<String>, &Expr)> {
    let Expr::Op { op, args } = e else { return None };
    let [vars, Expr::Cond(c), body] = args.as_slice() else { return None };
    if op != "sumset" || **c != Formula::True {
        return None;
    }
    let names = listed(vars).into_iter().map(|v| if let Expr::Var(v) = v { Some(v) } else { None }).collect::<Option<_>>()?;
    Some((names, body))
}

/// 番号を動かす和か
fn is_sum(e: &Expr) -> bool {
    open_sum(e).is_some() || matches!(e, Expr::Binder { op, .. } if op == "sum")
}

/// einsum の書き方: 因子と、その番号（`letters` の番号）、番号ごとの大きさ、答えに残す番号
struct Network {
    factors: Vec<(Tensor, Vec<usize>)>,
    sizes: Vec<usize>,
    out: Vec<usize>,
    letters: Vec<char>,
}

impl Sheet {
    pub(super) fn new(defs: Rc<Defs>, params: &Params) -> Sheet {
        Sheet {
            defs,
            params: params.clone(),
            rules: RefCell::default(),
            shapes: BTreeMap::new(),
            ranges: BTreeMap::new(),
            made: RefCell::default(),
            busy: RefCell::default(),
            generic: RefCell::default(),
            scalars: RefCell::default(),
            guessed: Cell::new(0),
            sets: RefCell::default(),
        }
    }

    /// 名前を決めた行
    pub(super) fn rule(&self, name: &str) -> Option<Rc<Vec<Rule>>> {
        self.rules.borrow().get(name).cloned()
    }

    /// 形 `T∈ℝ^(2×3×3)` だけを書いて、決める行の無いテンソルか
    pub(super) fn shaped_only(&self, name: &str) -> bool {
        self.shapes.get(name).is_some_and(|s| s.len() > 2) && !self.known(name)
    }

    /// ここで読むテンソルの名前か（決めた行か、形の行がある）
    pub(super) fn tensor(&self, name: &str) -> bool {
        self.rule(name).is_some() || self.shaped_only(name)
    }

    /// 定義の表が決めている名前か
    pub(super) fn known(&self, name: &str) -> bool {
        self.rule(name).is_some() || self.defs.get(name).is_some() || self.params.contains_key(name)
    }

    /// 名前のテンソル（決めた行・ほかの行の行列とベクトル）。テンソルでなければ None
    pub(crate) fn named(self: &Rc<Self>, name: &str) -> Option<Got<Tensor>> {
        if let Some(n) = self.generic.borrow().get(name) {
            let n = *n;
            return Some(Tensor::dense(vec![n], (1..=n).map(|k| Term::Sym(format!("{name}_{{{k}}}"))).collect()));
        }
        if let Some(t) = self.made.borrow().get(name) {
            return t.clone();
        }
        if self.busy.borrow().iter().any(|b| b == name) {
            return Some(say(format!("{} の決め方が、自分自身を使っています", crate::expand::screen_name(name))));
        }
        self.busy.borrow_mut().push(name.into());
        let t = if self.rule(name).is_some() {
            Some(self.ruled(name))
        } else if let Some(shape) = self.shapes.get(name).filter(|_| self.shaped_only(name)) {
            // 形の行だけがあるテンソル。成分はどれも未定
            Some(Ok(Tensor::new(shape.clone(), |at| Err(Halt::Undecided(at.to_vec())))))
        } else {
            self.given(name).map(Ok)
        };
        self.busy.borrow_mut().pop();
        self.made.borrow_mut().insert(name.into(), t.clone());
        t
    }

    /// 名前の軸の数（テンソルでなければ None）
    pub(super) fn axes(self: &Rc<Self>, name: &str) -> Option<usize> {
        match name {
            text::DELTA | text::SIGN => return None,
            _ => {}
        }
        if let Some(n) = self.rule(name).and_then(|r| r[0].places.as_ref().map(Vec::len)) {
            return Some(n);
        }
        self.named(name).and_then(|t| t.ok()).map(|t| t.axes())
    }

    /// ほかの行の行列・ベクトル
    fn given(&self, name: &str) -> Option<Tensor> {
        // 数の並び L=[1,2,3] は、ベクトルではない
        if !matches!(self.defs.get(name), Some(Def::Value(e)) if !matches!(e, Expr::List(..))) {
            return None;
        }
        let t = self.converted(&Expr::Var(name.into()), Vec::new()).ok()?;
        Tensor::of_term(&t).filter(|t| t.axes() > 0)
    }

    /// 決めた行から
    fn ruled(self: &Rc<Self>, name: &str) -> Got<Tensor> {
        let Some(rules) = self.rule(name) else { return say("内部エラー: 決めた行がありません") };
        let shown = crate::expand::screen_name(name);
        let declared = self.shapes.get(name);
        // 式で決まる形と、形の行 T∈ℝ^{…} が違えば、偽なのは形の行のほう（値は式のとおり）
        if rules[0].places.is_none() {
            return self.value(&rules[0].body, &Env::new());
        }
        let whole = |r: &Rule| r.places.iter().flatten().all(|p| !matches!(p, Place::At(_)));
        if let [r] = rules.as_slice() {
            if whole(r) {
                let places = r.places.clone().unwrap_or_default();
                return self.part(r, &places, declared.map(Vec::as_slice)).map_err(|e| if let Halt::Say(s) = e { Halt::Say(format!("{shown} の行: {s}")) } else { e });
            }
        }
        let axes = rules[0].places.as_ref().map_or(0, Vec::len);
        // 留めた番号の軸の大きさは、宣言した形か、書いてある番号の最大
        let mut shape = declared.cloned().unwrap_or_else(|| vec![0; axes]);
        if shape.len() != axes {
            return say(format!("{shown} の軸は {} 本と書いてありますが、番号は {axes} 個です", shape.len()));
        }
        let mut parts: Vec<(Vec<Place>, Tensor)> = Vec::new();
        for r in rules.iter() {
            let places = r.places.clone().unwrap_or_default();
            let part = self.part(r, &places, declared.map(Vec::as_slice)).map_err(|e| match e {
                Halt::Say(s) => Halt::Say(format!("{shown} の行: {s}")),
                e => e,
            })?;
            let mut sizes = part.shape().iter();
            for (k, p) in places.iter().enumerate() {
                let n = match p {
                    Place::At(i) => *i,
                    _ => *sizes.next().unwrap_or(&0),
                };
                match (declared, p) {
                    (Some(s), Place::At(i)) if *i > s[k] => return say(format!("{shown} の {} 番目の番号 {i} は範囲の外です（1 から {} まで）", k + 1, s[k])),
                    (Some(s), Place::Letter(_) | Place::All) if n != s[k] => return say(format!("{shown} の {} 番目の番号は 1 から {} までと書いてありますが、式では {n} までです", k + 1, s[k])),
                    (None, Place::At(_)) => shape[k] = shape[k].max(n),
                    (None, _) => {
                        let fixed = rules.iter().filter_map(|r| r.places.as_ref()).any(|q| matches!(q[k], Place::At(i) if i > n));
                        if shape[k] != 0 && parts.iter().any(|(q, _)| !matches!(q[k], Place::At(_))) && shape[k] != n || fixed {
                            return say(format!("{shown} の断面の大きさがそろいません（{} 番目の番号が {} までと {n} まで）", k + 1, shape[k].max(1)));
                        }
                        shape[k] = shape[k].max(n);
                    }
                    _ => {}
                }
            }
            parts.push((places, part));
        }
        Ok(Tensor::new(shape, move |at| {
            let mut found: Option<Term> = None;
            for (places, part) in &parts {
                if places.iter().zip(at).any(|(p, i)| matches!(p, Place::At(k) if k != i)) {
                    continue;
                }
                let own: Vec<usize> = places.iter().zip(at).filter(|(p, _)| !matches!(p, Place::At(_))).map(|(_, i)| *i).collect();
                let x = part.at(&own)?;
                match &found {
                    Some(y) if !exact::vanish::vanishes(&term::sub(x.clone(), y.clone())) => return say(format!("番号 {} の成分を、2 つの行が違う値に決めています", super::value::place(at))),
                    _ => found = Some(x),
                }
            }
            found.ok_or_else(|| Halt::Undecided(at.to_vec()))
        }))
    }

    /// 1 行が決める所（留めた番号を除いた軸のテンソル）
    fn part(self: &Rc<Self>, r: &Rule, places: &[Place], declared: Option<&[usize]>) -> Got<Tensor> {
        let letters: Vec<String> = places.iter().filter_map(|p| if let Place::Letter(v) = p { Some(v.clone()) } else { None }).collect();
        // T_{::1}=A・T_{ij1}=（行列）: 右辺の軸を、左から順に
        let used = letters.iter().any(|v| r.body.uses_var(v));
        if !used && places.iter().any(|p| !matches!(p, Place::At(_))) {
            let free = places.iter().filter(|p| !matches!(p, Place::At(_))).count();
            let v = self.value(&r.body, &Env::new())?;
            if v.axes() == free {
                return Ok(v);
            }
            if v.axes() > 0 || letters.len() != free {
                return say(format!("左辺に残る軸は {free} 本ですが、右辺は {} です", super::value::described(v.shape())));
            }
        }
        if letters.len() != places.iter().filter(|p| !matches!(p, Place::At(_))).count() {
            return say("番号は、文字か : のどちらかにそろえて書いてください");
        }
        let mut shape = Vec::new();
        let mut at = 0;
        for (k, p) in places.iter().enumerate() {
            let Place::Letter(v) = p else { continue };
            let n = match r.ranges.get(v) {
                Some(n) => Some(*n),
                None => match self.extent(&r.body, v)? {
                    Some(n) => Some(n),
                    None => self.ranges.get(v).copied().or(declared.map(|s| s[k])),
                },
            };
            let Some(n) = n else {
                let v = plain(v).unwrap_or(v);
                return say(format!("番号 {v} の範囲が決まりません。1 ≤ {v} ≤ 3 のように、同じ行か別の行に書いてください"));
            };
            shape.push(n);
            at += 1;
        }
        debug_assert_eq!(at, letters.len());
        Ok(self.lettered(r.body.clone(), letters, shape, Env::new()))
    }

    /// 番号の文字を軸にした値（名前の無い式）
    pub(super) fn unnamed(self: &Rc<Self>, r: &Rule) -> Got<Tensor> {
        self.part(r, r.places.as_deref().unwrap_or_default(), None)
    }

    /// 和 $\sum$・einsum の、足す前の項のテンソル。軸は、残る番号 `letters`（大きさ `shape`）、足す番号の順。
    /// 足す番号の名前も返す。外側が和でない式・1 から始まらない和は None
    pub(super) fn summands(self: &Rc<Self>, e: &Expr, mut letters: Vec<String>, mut shape: Vec<usize>) -> Got<Option<(Tensor, Vec<String>)>> {
        let free = letters.len();
        let mut body = e;
        // 和の前の係数 2Σ…・−Σ…・(1/2)Σ…（項ごとに掛ける）
        let mut scale: Vec<Expr> = Vec::new();
        if let Expr::Apply { name, args, .. } = body {
            if name == "einsum" && !self.known(name) && free == 0 {
                let n = self.network(args, &Env::new())?;
                let summed: Vec<usize> = (0..n.sizes.len()).filter(|k| !n.out.contains(k)).collect();
                if summed.is_empty() {
                    return Ok(None);
                }
                let names = summed.iter().map(|&k| text::own(&n.letters[k].to_string())).collect();
                let all = [n.out, summed].concat();
                return Ok(Some((contraction(n.factors, n.sizes, all), names)));
            }
        }
        loop {
            if let Some((vars, inner)) = open_sum(body) {
                for v in vars {
                    let Some(n) = self.extent(inner, &v)?.or(self.ranges.get(&v).copied()) else { return Ok(None) };
                    letters.push(v);
                    shape.push(n);
                }
                body = inner;
                continue;
            }
            match body {
                Expr::Binder { op, var, args, body: inner } if op == "sum" && args.len() == 2 => {
                    // 端がほかの番号で変わる和（Σ_{i<j}）は、箱の形にならない
                    let env = Env::new();
                    let (Ok(1), Ok(n)) = (self.whole(&args[0], &env), self.whole(&args[1], &env)) else { return Ok(None) };
                    let Some(n) = usize::try_from(n).ok().filter(|n| *n > 0) else { return Ok(None) };
                    letters.push(var.clone());
                    shape.push(n);
                    body = inner;
                }
                Expr::Neg(inner) => {
                    scale.push(Expr::Num(-1.0));
                    body = inner;
                }
                // 掛ける数は、和の中の番号を含まないものだけ（Σ の外の文字と紛れない）
                Expr::Bin(BinOp::Mul, a, inner) if letters.len() == free && !self.touches(a) && is_sum(inner) => {
                    scale.push((**a).clone());
                    body = inner;
                }
                Expr::Bin(BinOp::Div, inner, a) if letters.len() == free && !self.touches(a) && is_sum(inner) => {
                    scale.push(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), a.clone()));
                    body = inner;
                }
                _ => break,
            }
        }
        // 足す番号が残る番号と同じ文字なら、軸を分けられない
        if letters.len() == free || (1..letters.len()).any(|k| letters[..k].contains(&letters[k])) {
            return Ok(None);
        }
        let summed = letters[free..].to_vec();
        let body = scale.into_iter().fold(body.clone(), |b, c| Expr::Bin(BinOp::Mul, Box::new(c), Box::new(b)));
        Ok(Some((self.lettered(body, letters, shape, Env::new()), summed)))
    }

    /// 番号の文字 `letters` を軸にしたテンソル
    fn lettered(self: &Rc<Self>, body: Expr, letters: Vec<String>, shape: Vec<usize>, env: Env) -> Tensor {
        let sheet = self.clone();
        Tensor::new(shape, move |at| {
            let mut env = env.clone();
            env.extend(letters.iter().cloned().zip(at.iter().copied()));
            sheet.number(&body, &env)
        })
    }

    /// 1 つの項の中に、文字 `v` が番号として何回出るか（和は、項ごとのいちばん多い数）
    pub(super) fn repeats(e: &Expr, v: &str) -> usize {
        let all = |x: &[Expr]| x.iter().map(|a| Sheet::repeats(a, v)).max().unwrap_or(0);
        match e {
            Expr::Index { index, .. } => listed(index).iter().filter(|i| **i == Expr::Var(v.into())).count(),
            Expr::Neg(a) => Sheet::repeats(a, v),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => Sheet::repeats(a, v).max(Sheet::repeats(b, v)),
            Expr::Bin(BinOp::Pow, a, _) => Sheet::repeats(a, v),
            Expr::Bin(_, a, b) => Sheet::repeats(a, v) + Sheet::repeats(b, v),
            Expr::Op { op, args } if op == crate::parser::KRONECKER => args.iter().map(|a| Sheet::repeats(a, v)).sum(),
            Expr::Op { args, .. } | Expr::Call(_, args) | Expr::Tuple(args) => all(args),
            Expr::Binder { var, body, .. } if var != v => Sheet::repeats(body, v),
            _ => 0,
        }
    }

    /// 番号の文字 `v` の動く範囲（使っているテンソルの大きさから。分からなければ None）
    pub(super) fn extent(self: &Rc<Self>, e: &Expr, v: &str) -> Got<Option<usize>> {
        self.sized(e, v, &[])
    }

    /// [`Sheet::extent`] の中身。`seen` は、もう調べている文字（δ・ε でつながった番号をたどるときの、輪を止める）
    fn sized(self: &Rc<Self>, e: &Expr, v: &str, seen: &[&str]) -> Got<Option<usize>> {
        let weak: RefCell<Vec<usize>> = RefCell::default();
        let found: RefCell<Vec<(usize, String)>> = RefCell::default();
        let failed: RefCell<Option<Halt>> = RefCell::default();
        e.rewrite(&|n| {
            match n {
                Expr::Index { name, index } => {
                    let list = listed(index);
                    for (k, i) in list.iter().enumerate().filter(|(_, i)| **i == Expr::Var(v.into())) {
                        let _ = i;
                        match self.named(name) {
                            Some(Ok(t)) if t.axes() == list.len() => found.borrow_mut().push((t.shape()[k], name.clone())),
                            Some(Err(e)) => *failed.borrow_mut() = Some(e),
                            _ => {}
                        }
                    }
                    // δ・ε の番号は、いっしょに付いている番号と同じ範囲。ε だけなら、番号の数だけの次元
                    if matches!(name.as_str(), text::DELTA | text::SIGN) && list.contains(&Expr::Var(v.into())) {
                        let others = list.iter().filter_map(|i| if let Expr::Var(w) = i { Some(w.as_str()) } else { None }).filter(|w| *w != v);
                        let known = others.filter(|w| !seen.contains(w)).find_map(|w| self.sized(e, w, &[seen, &[v]].concat()).ok().flatten());
                        if let Some(n) = known.or(if name == text::SIGN { Some(list.len()) } else { None }) {
                            if known.is_some() || found.borrow().is_empty() {
                                weak.borrow_mut().push(n);
                            }
                        }
                    }
                    // a_r（ベクトルの並び）は、番号の付いた名前の数だけ
                    if list == [Expr::Var(v.into())] && self.named(name).is_none() {
                        let count = (1..).take_while(|k| self.defs.get(&format!("{name}{k}")).is_some()).count();
                        if count > 0 {
                            found.borrow_mut().push((count, name.clone()));
                        }
                    }
                }
                // 式の成分 (A^2)_{ik}
                Expr::Apply { name, args, .. } if name == text::ENTRY && args.len() == 2 => {
                    if let (list, Ok(t)) = (listed(&args[1]), self.value(&args[0], &Env::new())) {
                        if t.axes() == list.len() {
                            list.iter().zip(t.shape()).filter(|(i, _)| **i == Expr::Var(v.into())).for_each(|(_, n)| found.borrow_mut().push((*n, "式".into())));
                        }
                    }
                }
                // 中の Σ が同じ文字を使い直している
                e if open_sum(e).is_some_and(|(vars, _)| vars.iter().any(|x| x == v)) => return Some(e.clone()),
                Expr::Binder { var, .. } if var == v => return Some(n.clone()),
                _ => {}
            }
            None
        });
        if let Some(e) = failed.into_inner() {
            return Err(e);
        }
        let found = found.into_inner();
        if let Some(((a, x), (b, y))) = found.iter().zip(found.iter().skip(1)).find(|(p, q)| p.0 != q.0) {
            let name = |n: &str| crate::expand::screen_name(n);
            return say(format!("番号 {} の動く範囲が合いません（{} では 1 から {a}、{} では 1 から {b}）", plain(v).unwrap_or(v), name(x), name(y)));
        }
        Ok(found.first().map(|f| f.0).or(weak.into_inner().first().copied()))
    }

    /// 数の値
    pub(super) fn number(self: &Rc<Self>, e: &Expr, env: &Env) -> Got<Term> {
        let v = self.value(e, env)?;
        if v.axes() > 0 {
            return say(format!("数になるはずの所が {} です", super::value::described(v.shape())));
        }
        v.at(&[])
    }

    /// 正の整数の値（番号・範囲の端）
    pub(super) fn whole(self: &Rc<Self>, e: &Expr, env: &Env) -> Got<i64> {
        match e {
            Expr::Var(v) => {
                if let Some((_, i)) = env.iter().rev().find(|(n, _)| n == v) {
                    return Ok(*i as i64);
                }
            }
            Expr::Num(v) if v.fract() == 0.0 => return Ok(*v as i64),
            // σ(k)
            Expr::Op { op, args } if op == PICK => {
                let k = self.whole(&args[0], env)?;
                return match usize::try_from(k).ok().filter(|k| *k > 0).and_then(|k| args.get(k)) {
                    Some(p) => self.whole(p, env),
                    None => say(format!("置換に入れた番号 {k} は範囲の外です（1 から {} まで）", args.len() - 1)),
                };
            }
            _ => {}
        }
        let t = self.number(e, env)?;
        // スライダーの文字は、今の値で
        let t = exact::vanish::at_sliders(&t, &self.params).unwrap_or(t);
        let n = t.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok());
        n.map_or_else(|| say("番号が整数に決まりません"), Ok)
    }

    /// テンソルの節か（中を、ここで計算する）
    fn ours(self: &Rc<Self>, e: &Expr) -> bool {
        match e {
            e if self.counted(e) => true,
            Expr::Var(v) => self.tensor(v) || self.unit(v).is_some() || self.generic.borrow().contains_key(v) || self.scalars.borrow().contains(v),
            Expr::Index { name, .. } => matches!(name.as_str(), text::DELTA | text::SIGN) || self.named(name).is_some(),
            Expr::Apply { name, .. } => name == text::ENTRY || self.tensor(name) || is_word(name, WORDS) && !self.known(name),
            Expr::Op { op, .. } if op == PICK => true,
            Expr::Op { op, args } if open_sum(e).is_some() || over_permutations(e).is_some() || matches!(op.as_str(), "lpnorm" | "dot" | "norm") => args.iter().any(|a| self.touches(a)),
            Expr::Binder { op, body, .. } if op == "sum" => self.touches(body),
            Expr::Binder { op, args, body, .. } if op == "max" || op == "min" => args.len() == 2 && self.touches(body),
            _ => false,
        }
    }

    /// 式の中に、テンソルの節があるか
    pub(super) fn touches(self: &Rc<Self>, e: &Expr) -> bool {
        let found = Cell::new(false);
        e.rewrite(&|n| {
            if found.get() || self.ours(n) {
                found.set(true);
                return Some(n.clone());
            }
            None
        });
        found.get()
    }

    /// 番号の文字の付いた成分だけのノルム ‖T_{ij1}‖ は、数の大きさなのか断面のノルムなのか決まらない
    fn norm_of_entry(e: &Expr) -> bool {
        matches!(e, Expr::Index { index, .. } if listed(index).iter().any(|i| matches!(i, Expr::Var(v) if plain(v).is_some())))
    }

    /// 番号と値の組の集合で決めたテンソルの、集合としての個数 `|T|`・`#T`
    fn counted(self: &Rc<Self>, e: &Expr) -> bool {
        let set = |a: &[Expr]| matches!(a, [Expr::Var(v)] if self.sets.borrow().contains(v));
        match e {
            Expr::Call(crate::functions::Func::Abs, a) if set(a) => true,
            Expr::Apply { name, args, .. } if name == "count" && set(args) => true,
            Expr::Bin(BinOp::Mul, a, b) if matches!(&**a, Expr::Var(c) if c == "count") && set(std::slice::from_ref(&**b)) => true,
            _ => false,
        }
    }

    /// 式の値
    pub(super) fn value(self: &Rc<Self>, e: &Expr, env: &Env) -> Got<Tensor> {
        match e {
            e if self.counted(e) => {
                let name = match e {
                    Expr::Call(_, a) | Expr::Apply { args: a, .. } => &a[0],
                    Expr::Bin(_, _, b) => b,
                    e => e,
                };
                let t = self.value(name, env)?;
                return Ok(Tensor::scalar(Term::Num(num::Rat::from(t.count()))));
            }
            Expr::Var(v) => {
                if let Some((_, i)) = env.iter().rev().find(|(n, _)| n == v) {
                    return Ok(Tensor::scalar(Term::int(*i as i64)));
                }
                if self.scalars.borrow().contains(v) {
                    return Ok(Tensor::scalar(Term::Sym(v.clone())));
                }
                if let Some(t) = self.named(v) {
                    return t;
                }
                if let Some(t) = self.unit(v) {
                    return Ok(t);
                }
            }
            Expr::Op { op, args } if op == "cases" && self.touches(e) => {
                if let Some(v) = super::branches::chosen(args, env) {
                    return self.value(v, env);
                }
            }
            Expr::Op { op, .. } if op == PICK => return self.whole(e, env).map(|k| Tensor::scalar(Term::int(k))),
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e15 => return Ok(Tensor::scalar(Term::int(*v as i64))),
            Expr::Neg(a) if self.touches(a) => return Ok(self.value(a, env)?.scaled(Term::int(-1))),
            Expr::Bin(op, a, b) if self.touches(a) || self.touches(b) || self.apart(e) => {
                if let Some(t) = self.binary(*op, a, b, env)? {
                    return Ok(t);
                }
            }
            Expr::Index { name, index } => {
                if let Some(t) = self.entry(name, index, env)? {
                    return Ok(t);
                }
            }
            Expr::Op { op, .. } if op == crate::parser::KRONECKER => {
                if let Some(t) = self.product(e, env)? {
                    return Ok(t);
                }
            }
            Expr::Op { op, args } if op == crate::parser::KRONECKER_POWER && args.len() == 2 => {
                let t = self.value(&args[0], env)?;
                if t.axes() != 2 && t.axes() != 0 {
                    let n = self.whole(&args[1], env)?;
                    if n < 1 {
                        return say(format!("⊗ の累乗の指数は 1 以上の整数にしてください（今は {n}）"));
                    }
                    return Ok((1..n).fold(t.clone(), |s, _| s.outer(&t)));
                }
            }
            // 並べて書いた集合の成分（`sets.rs`）
            Expr::Op { op, args } if op == super::sets::CELLS => {
                let shape = listed(&args[0]).iter().map(|n| self.whole(n, env).map(|n| n as usize)).collect::<Got<Vec<_>>>()?;
                let cells = args[1..].iter().map(|x| self.number(x, env)).collect::<Got<Vec<_>>>()?;
                return Tensor::dense(shape, cells);
            }
            Expr::Op { op, args } if op == "sumset" && args.last().is_some_and(|b| self.touches(b)) && over_permutations(e).is_some() => {
                let Some((v, n, body)) = over_permutations(e) else { return say("内部エラー: 置換の和") };
                return self.permutations(v, n, body, env);
            }
            Expr::Op { op, .. } if op == "sumset" && self.touches(e) => {
                if let Some((vars, body)) = open_sum(e) {
                    let mut ranges = Vec::new();
                    for v in &vars {
                        let n = self.extent(body, v)?.or(self.ranges.get(v).copied());
                        let Some(n) = n else {
                            let v = plain(v).unwrap_or(v);
                            return say(format!("Σ の番号 {v} の範囲が決まりません。Σ の下と上に、1 から何までかを書いてください"));
                        };
                        ranges.push((1, n as i64));
                    }
                    return self.total(&vars, &ranges, body, env);
                }
            }
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && (self.touches(body) || self.apart(body)) => {
                let (lo, hi) = (self.whole(&args[0], env)?, self.whole(&args[1], env)?);
                return self.total(std::slice::from_ref(var), &[(lo, hi)], body, env);
            }
            Expr::Op { op, args } if matches!(op.as_str(), "norm" | "lpnorm") && args.first().is_some_and(Sheet::norm_of_entry) => {
                return say("番号の文字が残った成分のノルムは決まりません。断面のノルムは ‖T_{::1}‖ のように、: で書いてください");
            }
            // 番号を動かす最大・最小。大小は、スライダーの今の値で比べる
            Expr::Binder { op, var, args, body } if (op == "max" || op == "min") && args.len() == 2 && self.touches(body) => {
                let lo = self.whole(&args[0], env)?;
                let hi = if matches!(&args[1], Expr::Var(v) if v == text::ALL) {
                    let Some(n) = self.extent(body, var)?.or(self.ranges.get(var).copied()) else {
                        return say(format!("番号 {} の範囲が決まりません", plain(var).unwrap_or(var)));
                    };
                    n as i64
                } else {
                    self.whole(&args[1], env)?
                };
                let mut best: Option<Term> = None;
                let job = crate::timing::job();
                for i in lo..=hi {
                    if i % 64 == 63 && job.out_of_time() {
                        return Err(Halt::Late);
                    }
                    let Ok(at) = usize::try_from(i) else { return say("番号は 0 以上の整数にしてください") };
                    let mut env = env.clone();
                    env.push((var.clone(), at));
                    let x = self.number(body, &env)?;
                    let x = exact::vanish::at_sliders(&x, &self.params).unwrap_or(x);
                    let better = match &best {
                        None => true,
                        Some(b) => match super::claims::order(&term::sub(x.clone(), b.clone()), &self.params) {
                            Some(o) => (o > 0) == (op == "max") && o != 0,
                            None => return say("成分の大小を比べられないので、最大・最小が決まりません"),
                        },
                    };
                    if better {
                        best = Some(x);
                    }
                }
                return best.map_or_else(|| say("動かす番号が 1 つもないので、最大・最小はありません"), |x| Ok(Tensor::scalar(x)));
            }
            Expr::Op { op, args } if op == "lpnorm" && args.len() == 2 && matches!(&args[1], Expr::Var(f) if f == "F") && self.touches(&args[0]) => {
                let t = self.value(&args[0], env)?;
                return Ok(Tensor::scalar(term::pow(square(&t)?, Term::rat(1, 2))));
            }
            // 軸が 3 本からの ‖T‖_1・‖T‖_∞ は、成分の絶対値の和・最大（行列の ‖A‖_1 は、今までの作用素ノルム）
            Expr::Op { op, args } if op == "lpnorm" && args.len() == 2 && self.touches(&args[0]) => {
                let t = self.value(&args[0], env)?;
                if t.axes() > 2 {
                    let mut sizes = Vec::new();
                    let job = crate::timing::job();
                    for (k, at) in places(t.shape()).enumerate() {
                        if k % 64 == 63 && job.out_of_time() {
                            return Err(Halt::Late);
                        }
                        let x = t.at(&at)?;
                        let x = exact::vanish::at_sliders(&x, &self.params).unwrap_or(x);
                        sizes.push(match super::claims::order(&x, &self.params) {
                            Some(o) if o < 0 => term::mul(vec![Term::int(-1), x]),
                            Some(_) => x,
                            None => return say("成分の絶対値が決まりません"),
                        });
                    }
                    return match &args[1] {
                        Expr::Num(p) if *p == 1.0 => Ok(Tensor::scalar(term::add(sizes))),
                        Expr::Num(p) if *p == 2.0 => Ok(Tensor::scalar(term::pow(square(&t)?, Term::rat(1, 2)))),
                        p if p.infinity_sign() == Some(1) => {
                            let mut best = Term::zero();
                            for x in sizes {
                                if super::claims::order(&term::sub(x.clone(), best.clone()), &self.params) == Some(1) {
                                    best = x;
                                }
                            }
                            Ok(Tensor::scalar(best))
                        }
                        _ => say("テンソルのノルムは、‖T‖_F・‖T‖_1・‖T‖_∞ で書いてください"),
                    };
                }
            }
            // ‖T‖ は、軸が 3 本からなら成分の 2 乗の和の平方根（行列の ‖A‖ は、今までの作用素ノルム）
            Expr::Op { op, args } if op == "norm" && args.len() == 1 && self.touches(&args[0]) => {
                let t = self.value(&args[0], env)?;
                if t.axes() > 2 {
                    return Ok(Tensor::scalar(term::pow(square(&t)?, Term::rat(1, 2))));
                }
            }
            // 式の成分 (A^2)_{ik}・(p×q)_i
            Expr::Apply { name, args, .. } if name == text::ENTRY && args.len() == 2 => {
                let t = self.value(&args[0], env)?;
                let list = listed(&args[1]);
                if t.axes() == 0 || list.len() != t.axes() {
                    return say(format!("この式の値は {} なので、番号は {} 個です（{} 個あります）", super::value::described(t.shape()), t.axes(), list.len()));
                }
                let at = list.iter().map(|i| self.whole(i, env)).collect::<Got<Vec<_>>>()?;
                return t.at(&at.iter().map(|i| usize::try_from(*i).unwrap_or(0)).collect::<Vec<_>>()).map(Tensor::scalar);
            }
            Expr::Op { op, args } if op == "dot" && args.len() == 2 && args.iter().any(|a| self.touches(a)) => {
                return Ok(Tensor::scalar(self.value(&args[0], env)?.dot(&self.value(&args[1], env)?)?));
            }
            Expr::Apply { name, primes: 0, args } => {
                if let Some(t) = self.applied(name, args, env)? {
                    return Ok(t);
                }
            }
            Expr::Tuple(items) => {
                let cells = items.iter().map(|x| self.number(x, env)).collect::<Got<Vec<_>>>()?;
                return Tensor::dense(vec![cells.len()], cells);
            }
            Expr::Matrix { rows, cols, items } => {
                // ブロック行列 (A O; O I) は、数の表でなく、並べた行列（今までの厳密値の道が、大きさを合わせて並べる）
                let unit = |x: &Expr| crate::expand::units::unsized_unit(x).is_some();
                let block = items.len() > 1 && items.iter().any(|x| unit(x) || self.value(x, env).is_ok_and(|t| t.axes() > 0));
                if !block {
                    let cells = items.iter().map(|x| self.number(x, env)).collect::<Got<Vec<_>>>()?;
                    return Tensor::dense(vec![*rows, *cols], cells);
                }
            }
            _ => {}
        }
        let t = self.plainly(e, env)?;
        Tensor::of_term(&t).map_or_else(|| say("この式の値は、数・ベクトル・行列になりません"), Ok)
    }

    /// 今までの厳密値の道で。中のテンソルの節は、先に計算した値の文字に
    fn plainly(self: &Rc<Self>, e: &Expr, env: &Env) -> Got<Term> {
        let bound: RefCell<Vec<(String, Term)>> = RefCell::default();
        let failed: RefCell<Option<Halt>> = RefCell::default();
        // 番号の文字は、場合分けの条件 i=j=k の中も、今の番号に
        let e = e.substitute(&|v| env.iter().rev().find(|(x, _)| x == v).map(|(_, i)| Expr::Num(*i as f64)));
        let e = e.rewrite(&|n| {
            // 根の節は、ここでは計算できないと分かっている（中だけを値にする）
            if failed.borrow().is_some() || std::ptr::eq(n, &e) || !self.ours(n) {
                return None;
            }
            match self.value(n, env).and_then(|t| t.term()) {
                Ok(t) => {
                    let name = format!("tnvalue{}", bound.borrow().len());
                    bound.borrow_mut().push((name.clone(), t));
                    Some(Expr::Var(name))
                }
                Err(e) => {
                    *failed.borrow_mut() = Some(e);
                    None
                }
            }
        });
        if let Some(e) = failed.into_inner() {
            return Err(e);
        }
        self.converted(&e, bound.into_inner()).map_err(|why| match self.missing(&e) {
            Some(n) if matches!(why, Halt::Say(_)) => {
                let n = crate::expand::screen_name(&n);
                Halt::Say(format!("{n} が決まっていません。{n} の成分を決めた行を足してください"))
            }
            _ => why,
        })
    }

    /// 番号を付けて使っているのに、どの行も決めていない名前
    fn missing(&self, e: &Expr) -> Option<String> {
        let found = RefCell::new(None);
        e.rewrite(&|n| {
            if let Expr::Index { name, .. } = n {
                let numbered = (0..3).any(|k| self.known(&format!("{name}{k}")));
                if !self.known(name) && !numbered && self.defs.seq(name).is_none() && self.defs.views.get(name).is_none() {
                    found.borrow_mut().get_or_insert_with(|| name.clone());
                }
            }
            None
        });
        found.into_inner()
    }

    /// 厳密な式に（スライダーは文字のまま）
    fn converted(&self, e: &Expr, bound: Vec<(String, Term)>) -> Got<Term> {
        // ブロック行列の I・O の大きさは、今の定義の表からも読む
        let _defs = crate::expand::again(&self.defs);
        let (r, _) = exact::with_work_limit(exact::DEFAULT_WORK, || {
            let mut c = exact::convert::Converter::new(&self.defs, &self.params);
            c.keep_params = true;
            c.term_with(bound, e).map(|t| exact::assume::refine(&t, &c.assume))
        });
        r.map_err(|s| match s {
            exact::Stop::NotFound(s) | exact::Stop::NotExist(s) => Halt::Say(super::text::restored(&s)),
            exact::Stop::TimeUp => Halt::Late,
        })
    }

    /// 番号の付いた名前の値。`:` の軸は残す
    fn entry(self: &Rc<Self>, name: &str, index: &Expr, env: &Env) -> Got<Option<Tensor>> {
        let list = listed(index);
        if matches!(name, text::DELTA | text::SIGN) {
            let at = list.iter().map(|i| self.whole(i, env)).collect::<Got<Vec<_>>>()?;
            let v = if name == text::DELTA { i64::from(at.windows(2).all(|w| w[0] == w[1])) } else { sign(&at) };
            return Ok(Some(Tensor::scalar(Term::int(v))));
        }
        let Some(t) = self.named(name) else { return Ok(None) };
        let t = t?;
        let fixed = list.iter().map(|i| if matches!(i, Expr::Var(v) if v == text::ALL) { Ok(None) } else { self.whole(i, env).map(Some) }).collect::<Got<Vec<_>>>()?;
        let shown = crate::expand::screen_name(name);
        if fixed.len() != t.axes() {
            return say(format!("{shown} の番号は {} 個ですが、{} 個あります", t.axes(), fixed.len()));
        }
        let mut at = Vec::new();
        for (k, f) in fixed.iter().enumerate() {
            at.push(match f {
                None => None,
                Some(i) => match usize::try_from(*i).ok().filter(|i| (1..=t.shape()[k]).contains(i)) {
                    Some(i) => Some(i),
                    None => return say(format!("{shown} の {} 番目の番号 {i} は範囲の外です（1 から {} まで）", k + 1, t.shape()[k])),
                },
            });
        }
        if let Some(at) = at.iter().copied().collect::<Option<Vec<usize>>>() {
            let x = t.at(&at).map_err(|e| match e {
                Halt::Undecided(at) => Halt::Say(format!("{shown}: {}", Halt::Undecided(at).text())),
                e => e,
            })?;
            return Ok(Some(Tensor::scalar(x)));
        }
        t.sliced(&at).map(Some)
    }

    /// Σ の値
    fn total(self: &Rc<Self>, vars: &[String], ranges: &[(i64, i64)], body: &Expr, env: &Env) -> Got<Tensor> {
        if ranges.iter().any(|r| r.0 < 1 && self.indexes(body, vars)) {
            return say("テンソルの番号は 1 から始まります");
        }
        let sizes: Vec<usize> = ranges.iter().map(|(a, b)| usize::try_from(b - a + 1).unwrap_or(0)).collect();
        let first = ranges.iter().map(|r| r.0).collect::<Vec<_>>();
        let shift = |at: &[usize]| -> Got<Env> {
            let mut env = env.clone();
            for ((v, i), lo) in vars.iter().zip(at).zip(&first) {
                let Ok(i) = usize::try_from(*i as i64 - 1 + lo) else { return say("Σ の番号は 0 以上にしてください") };
                env.push((v.clone(), i));
            }
            Ok(env)
        };
        let job = crate::timing::job();
        let mut sum: Vec<Term> = Vec::new();
        let mut tensors: Vec<Tensor> = Vec::new();
        for (k, at) in places(&sizes).enumerate() {
            if k % 64 == 63 && job.out_of_time() {
                return Err(Halt::Late);
            }
            let t = self.value(body, &shift(&at)?)?;
            if t.axes() == 0 {
                sum.push(t.at(&[])?);
            } else {
                tensors.push(t);
            }
        }
        let Some(one) = tensors.first() else { return Ok(Tensor::scalar(term::add(sum))) };
        if !sum.is_empty() {
            return say("数とテンソルは足せません");
        }
        if let Some(t) = tensors.iter().find(|t| t.shape() != one.shape()) {
            return say(format!("形の違うテンソルは足せません（{} と {}）", super::value::described(one.shape()), super::value::described(t.shape())));
        }
        if tensors.len() == 1 {
            return Ok(one.clone());
        }
        Ok(Tensor::new(one.shape().to_vec(), move |at| Ok(term::add(tensors.iter().map(|t| t.at(at)).collect::<Got<Vec<_>>>()?))))
    }

    /// 置換 σ∈S_n を動かす和。σ(i) は番号、sgn σ は符号
    fn permutations(self: &Rc<Self>, v: &str, n: usize, body: &Expr, env: &Env) -> Got<Tensor> {
        let mut order: Vec<usize> = (1..=n).collect();
        let job = crate::timing::job();
        let mut sum: Option<Tensor> = None;
        let mut count = 0usize;
        loop {
            count += 1;
            if count % 64 == 63 && job.out_of_time() {
                return Err(Halt::Late);
            }
            let sign = if super::value::odd(&order) { -1.0 } else { 1.0 };
            let here = |e: &Expr| matches!(e, Expr::Var(w) if w == v);
            let one = body.rewrite(&|e| match e {
                Expr::Apply { name, args, .. } if name == v && args.len() == 1 => {
                    Some(Expr::Op { op: PICK.into(), args: args.iter().cloned().chain(order.iter().map(|k| Expr::Num(*k as f64))).collect() })
                }
                Expr::Bin(BinOp::Mul, a, b) if here(a) && !matches!(**b, Expr::Index { .. }) => {
                    Some(Expr::Op { op: PICK.into(), args: std::iter::once((**b).clone()).chain(order.iter().map(|k| Expr::Num(*k as f64))).collect() })
                }
                Expr::Apply { name, args, .. } if matches!(name.as_str(), "sgn" | "sign") && args.len() == 1 && here(&args[0]) => Some(Expr::Num(sign)),
                Expr::Call(crate::functions::Func::Sign, args) if args.len() == 1 && here(&args[0]) => Some(Expr::Num(sign)),
                _ => None,
            });
            let t = self.value(&one, env)?;
            sum = Some(match sum {
                None => t,
                Some(s) => s.plus(&t)?,
            });
            if !super::value::advance(&mut order) {
                break;
            }
        }
        sum.map_or_else(|| say("足す置換がありません"), |s| if s.axes() == 0 { s.at(&[]).map(Tensor::scalar) } else { Ok(s) })
    }

    /// Σ の文字を、テンソルの番号に使っているか
    fn indexes(self: &Rc<Self>, body: &Expr, vars: &[String]) -> bool {
        vars.iter().any(|v| self.extent(body, v).is_ok_and(|n| n.is_some()))
    }

    /// 式の中に ⊗ の積があって、行列だけの積でないか
    fn apart(self: &Rc<Self>, e: &Expr) -> bool {
        let found = Cell::new(false);
        e.rewrite(&|n| {
            if let Expr::Op { op, .. } = n {
                if op == crate::parser::KRONECKER || op == crate::parser::KRONECKER_POWER {
                    found.set(true);
                }
            }
            None
        });
        found.get()
    }

    /// ⊗ の積。因子が全部行列（か数）なら None（今までのクロネッカー積）
    fn product(self: &Rc<Self>, e: &Expr, env: &Env) -> Got<Option<Tensor>> {
        fn factors<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
            match e {
                Expr::Op { op, args } if op == crate::parser::KRONECKER => args.iter().for_each(|a| factors(a, out)),
                e => out.push(e),
            }
        }
        let mut list = Vec::new();
        factors(e, &mut list);
        let list = list.into_iter().map(|f| self.value(f, env)).collect::<Got<Vec<_>>>()?;
        // 行列の入った積は、軸が 3 本以上のテンソルが混じるときだけテンソル積（行列とベクトルだけなら、今までのクロネッカー積）
        let matrices = list.iter().any(|t| t.axes() == 2);
        if matrices && !list.iter().any(|t| t.axes() > 2) || list.iter().all(|t| t.axes() == 0) {
            return Ok(None);
        }
        Ok(list.into_iter().reduce(|a, b| a.outer(&b)))
    }

    /// 二項の計算（今までの道に渡すなら None）
    fn binary(self: &Rc<Self>, op: BinOp, a: &Expr, b: &Expr, env: &Env) -> Got<Option<Tensor>> {
        if op == BinOp::Mul {
            // T(u,v,w) が、名前と組の積と読まれた形
            if let Expr::Var(n) = a {
                let args = if let Expr::Tuple(v) = b { v.clone() } else { vec![b.clone()] };
                if self.tensor(n) && matches!(b, Expr::Tuple(_)) || is_word(n, WORDS) && !self.known(n) {
                    return self.applied(n, &args, env);
                }
            }
        }
        if op == BinOp::Pow && matches!(b, Expr::Var(t) if t == "T") {
            let t = self.value(a, env)?;
            return match t.axes() {
                2 => t.permuted(&[1, 0]).map(Some),
                n if n > 2 => say(format!("軸が {n} 本のテンソルの転置は 1 通りに決まりません。S_{{jik}}=T_{{ijk}} のように、軸の入れ替えを番号で書いてください")),
                _ => Ok(None),
            };
        }
        let (x, y) = (self.value(a, env)?, self.value(b, env)?);
        let number = |t: &Tensor| t.at(&[]);
        match (op, x.axes(), y.axes()) {
            (BinOp::Add, 0, 0) => Ok(Some(Tensor::scalar(term::add(vec![number(&x)?, number(&y)?])))),
            (BinOp::Sub, 0, 0) => Ok(Some(Tensor::scalar(term::sub(number(&x)?, number(&y)?)))),
            (BinOp::Add, ..) => x.plus(&y).map(Some),
            (BinOp::Sub, ..) => x.plus(&y.scaled(Term::int(-1))).map(Some),
            (BinOp::Mul, 0, 0) => Ok(Some(Tensor::scalar(term::mul(vec![number(&x)?, number(&y)?])))),
            (BinOp::Mul, 0, _) => Ok(Some(y.scaled(number(&x)?))),
            (BinOp::Mul, _, 0) => Ok(Some(x.scaled(number(&y)?))),
            (BinOp::Div, _, 0) => {
                let c = number(&y)?;
                if exact::vanish::vanishes(&c) {
                    return say("0 で割っています");
                }
                Ok(Some(if x.axes() == 0 { Tensor::scalar(term::div(number(&x)?, c)) } else { x.scaled(term::div(Term::one(), c)) }))
            }
            (BinOp::Mul, 2, 1 | 2) => {
                let (n, m) = (x.shape().to_vec(), y.shape().to_vec());
                if n[1] != m[0] {
                    return say(format!("{} と {} の積は、大きさが合いません", super::value::described(&n), super::value::described(&m)));
                }
                Ok(Some(if m.len() == 1 { contraction(vec![(x, vec![0, 1]), (y, vec![1])], vec![n[0], n[1]], vec![0]) } else { contraction(vec![(x, vec![0, 1]), (y, vec![1, 2])], vec![n[0], n[1], m[1]], vec![0, 2]) }))
            }
            (BinOp::Mul, p, q) if p > 2 || q > 2 => say("テンソルどうしの積は、どの軸をつなぐかで違います。T⊗S か、Σ と番号（\\sum_k T_{ijk}S_{kl}）で書いてください"),
            (BinOp::Pow, 0, 0) => Ok(Some(Tensor::scalar(term::pow(number(&x)?, number(&y)?)))),
            (BinOp::Pow | BinOp::Div, ..) if x.axes() > 2 || y.axes() > 2 => say("テンソルの累乗・割り算は決まっていません。T^{⊗2} か、番号を付けた式で書いてください"),
            _ => Ok(None),
        }
    }

    /// 命令と、多重線形の値 T(u,v,w)
    fn applied(self: &Rc<Self>, name: &str, args: &[Expr], env: &Env) -> Got<Option<Tensor>> {
        if self.tensor(name) {
            let Some(t) = self.named(name) else { return Ok(None) };
            let t = t?;
            let shown = crate::expand::screen_name(name);
            if args.len() != t.axes() {
                return say(format!("{shown} の軸は {} 本なので、{shown}(…) に入れるベクトルも {} 個です（{} 個あります）", t.axes(), t.axes(), args.len()));
            }
            let n = t.axes();
            let mut factors = vec![(t.clone(), (0..n).collect::<Vec<usize>>())];
            let mut out = Vec::new();
            for (k, a) in args.iter().enumerate() {
                if matches!(a, Expr::Var(v) if v == text::ALL) {
                    out.push(k);
                    continue;
                }
                let v = self.value(a, env)?;
                if v.shape() != [t.shape()[k]] {
                    return say(format!("{shown} の {} 番目に入れるのは、成分が {} 個のベクトルです（{} があります）", k + 1, t.shape()[k], super::value::described(v.shape())));
                }
                factors.push((v, vec![k]));
            }
            let v = contraction(factors, t.shape().to_vec(), out);
            return Ok(Some(if v.axes() == 0 { Tensor::scalar(v.at(&[])?) } else { v }));
        }
        if !is_word(name, WORDS) || self.known(name) {
            return Ok(None);
        }
        if name == "einsum" {
            return self.einsum(args, env).map(Some);
        }
        let [a] = args else { return say(format!("{name} には、テンソルを 1 つ書いてください")) };
        let t = self.value(a, env)?;
        let int = |n: &num::Int| Term::Num(num::Rat::from(n.clone()));
        Ok(Some(match name {
            "Sym" | "sym" => t.symmetrized(false)?,
            "Alt" | "alt" => t.symmetrized(true)?,
            "shape" => Tensor::dense(vec![t.axes()], t.shape().iter().map(|n| Term::int(*n as i64)).collect())?,
            "size" => Tensor::scalar(int(&t.count())),
            _ => Tensor::scalar(Term::int(t.axes() as i64)),
        }))
    }

    /// `einsum("ij,jk->ik",A,B)`: 答えに無い番号について足す
    fn einsum(self: &Rc<Self>, args: &[Expr], env: &Env) -> Got<Tensor> {
        let n = self.network(args, env)?;
        let v = contraction(n.factors, n.sizes, n.out);
        if v.axes() == 0 { Ok(Tensor::scalar(v.at(&[])?)) } else { Ok(v) }
    }

    /// einsum の書き方を読む
    fn network(self: &Rc<Self>, args: &[Expr], env: &Env) -> Got<Network> {
        let Some((Expr::Text(rule), rest)) = args.split_first() else {
            return say("einsum(\"ij,jk->ik\", A, B) の形で書いてください（1 つ目は番号の付け方）");
        };
        let rule: String = rule.chars().filter(|c| !c.is_whitespace()).collect();
        let (left, right) = rule.split_once("->").map_or((rule.as_str(), None), |(a, b)| (a, Some(b)));
        let groups: Vec<Vec<char>> = left.split(',').map(|g| g.chars().collect()).collect();
        if groups.len() != rest.len() {
            return say(format!("einsum の番号の組は {} つ、テンソルは {} つです", groups.len(), rest.len()));
        }
        let mut letters: Vec<char> = Vec::new();
        let mut sizes: Vec<usize> = Vec::new();
        let mut factors = Vec::new();
        for (g, a) in groups.iter().zip(rest) {
            let t = self.value(a, env)?;
            if g.len() != t.axes() || g.iter().any(|c| !c.is_alphabetic()) {
                return say(format!("einsum の番号「{}」は {} 個ですが、テンソルの軸は {} 本です", g.iter().collect::<String>(), g.len(), t.axes()));
            }
            let mut own = Vec::new();
            for (c, n) in g.iter().zip(t.shape()) {
                let k = letters.iter().position(|x| x == c).unwrap_or_else(|| {
                    letters.push(*c);
                    sizes.push(*n);
                    letters.len() - 1
                });
                if sizes[k] != *n {
                    return say(format!("einsum の番号 {c} の範囲が合いません（1 から {} と、1 から {n}）", sizes[k]));
                }
                own.push(k);
            }
            factors.push((t, own));
        }
        let out: Vec<usize> = match right {
            Some(r) => {
                let list: Option<Vec<usize>> = r.chars().map(|c| letters.iter().position(|x| *x == c)).collect();
                let Some(list) = list else { return say("einsum の -> の右には、左にある番号だけを書いてください") };
                if (1..list.len()).any(|k| list[..k].contains(&list[k])) {
                    return say("einsum の -> の右に、同じ番号が 2 回あります");
                }
                list
            }
            // -> の無い形: 1 回だけ出る番号を、アルファベットの順に残す
            None => {
                let mut once: Vec<char> = letters.iter().copied().filter(|c| groups.iter().flatten().filter(|x| *x == c).count() == 1).collect();
                once.sort_unstable();
                once.iter().filter_map(|c| letters.iter().position(|x| x == c)).collect()
            }
        };
        Ok(Network { factors, sizes, out, letters })
    }

    /// 標準の単位ベクトル $e_k$（次元は、宣言した形か、行に書いてある番号の最大）
    fn unit(&self, name: &str) -> Option<Tensor> {
        let k = text::unit(name)?;
        let n = self.guessed.get();
        if k > n || self.defs.get(name).is_some() || self.params.contains_key(name) {
            return None;
        }
        Tensor::dense(vec![n], (1..=n).map(|j| Term::int(i64::from(j == k))).collect()).ok()
    }
}

/// 2 乗の和（複素数の成分は絶対値の 2 乗）
fn square(t: &Tensor) -> Got<Term> {
    let real = t.map(|x| x);
    let has_i = t.count() <= num::Int::from(4096) && t.cells()?.iter().any(term::has_i);
    if has_i {
        return t.dot(&real.map(|x| match term::re_im(&x) {
            Some((re, im)) => term::add(vec![re, term::mul(vec![Term::int(-1), Term::Atom(term::Atom::I), im])]),
            None => term::call(crate::functions::Func::Conj, vec![x]),
        }));
    }
    t.dot(t)
}

/// 番号の並びの符号（重なりがあれば 0）
fn sign(at: &[i64]) -> i64 {
    let mut s = 1;
    for i in 0..at.len() {
        for j in i + 1..at.len() {
            s *= (at[j] - at[i]).signum();
        }
    }
    s
}
