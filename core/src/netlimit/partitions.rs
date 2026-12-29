//! 分割の幅が 0 に近づく極限 $\lim_{|\Delta|\to0}E(\Delta)$（文書 28 の 2.4・2.3a・RL6）。
//!
//! 中身 E は、分割から決まる数なら何でもよい: $R(f,\Delta,\zeta)$・$U-L$・$\sum f(\zeta_k)\Delta x_k$・$\sum(\Delta x_k)^2$・区間の数。
//! E の中の名前（Δ・x_k・Δx_k・区間の数・そこから選んだ ζ_k）を [`partition::replaced`] で別の分割に替えて計算するので、
//! 和の形を知らなくてもよい。分割が 2 つ以上のときも、→ の左を組 $(|\Delta_1|,|\Delta_2|)\to(0,0)$ にすれば同じ道を通る。
//!
//! **答えは 2 段**（決まり D1）
//!
//! 1. この行の選び方のままの値: δ ごとに分割をいろいろ作り（[`make`]）、値の広がりを [`spread::judge`] で判定する
//! 2. どんな選び方でも同じか: 和 1 つなら上の和と下の和の広がりと `darboux::integrable`、ほかの式なら選び方を替えた値の広がり
//!
//! **値の式**（[`Asked::settled`]）: 中のリーマン和が全部積分できて、和の値の四則だけの式なら、和を ∫ に替えた式が極限（証明ずみ・厳密値も出る）。
//!
//! | ファイル | 中身 |
//! |---|---|
//! | この下 | 読み取り・計算・判定・式の中の値 [`value`]・外に付いた上限と下限 [`outer`] |
//! | `partitions/make.rs` | 分割の作り方 |
//! | `partitions/index.rs` | 番号で変わる分割の $\lim_{n\to\infty}$（$n\to\infty$ と $\lvert\Delta\rvert\to0$ は別のもの） |
//! | `partitions/wide.rs` | 分割が 2 つ以上の和・図形の上の和（$n$ 重・線・面・流束） |
//! | `partitions/draw.rs` | 行の文・δ のグラフ・▶ の短冊 |

use std::rc::Rc;

use super::spread::{judge, End, Nearby, Shell, Verdict};
use crate::expand::{add_note, Expander};
use crate::parser::{unroll_mlim, BinOp, Expr, PLIM, PLIM_PAIR};
use crate::timing::{resume, save, Resumed};
use crate::views::choice::{apart, choices_of, Rule};
use crate::views::darboux::{integrable, Basis, Integrable};
use crate::views::partition::{self, name_of, nodes_of, Nodes};
use crate::views::riemann::pieces::factors;
use crate::views::riemann::{self, read, Kind, Sum, Tags};
use crate::views::{Row, Shaped};
use make::plans;

mod draw;
mod index;
mod make;
mod wide;

pub(crate) use index::sequence_value;

/// δ の段の数の既定（分割 1 つ・2 つ以上）
const STEPS: [usize; 2] = [10, 7];
/// 途中まで計算した判定の誤りの頭（`darboux::integrable` の文）
const PAUSED: &str = "計算の途中です";
const COORDINATES: &str = "座標を使う、分割の幅の極限は、まだ書けません（中身は、分割から決まる数にしてください）";

/// 動かす分割 1 つ
#[derive(Debug, Clone)]
struct Moved {
    /// 行の名前
    name: String,
    base: Nodes,
}

/// 中身の中の和 1 つ
#[derive(Debug, Clone)]
struct Part {
    sum: Sum,
    /// 動かす分割の番号
    of: usize,
    /// 書き並べた代表点の、小区間の中の割合
    shares: Option<Rc<[f64]>>,
    /// リーマン積分できるか（重み g の和・まだ計算していなければ `None`）
    whole: Option<Integrable>,
    /// 種類を広げた和（$n$ 重・線・面・流束）。あれば `sum` は初めの分割の決まりだけで、計算はこちら
    wide: Option<Box<wide::Wide>>,
}

/// 読み取った極限
#[derive(Debug, Clone)]
pub(crate) struct Asked {
    moved: Vec<Moved>,
    /// 書いたままの中身
    body: Expr,
    /// 中身の和を文字 `#sum0`・区間の数を `#count0` にした式
    frame: Expr,
    parts: Vec<Part>,
    /// 任意の代表点を使うか
    arbitrary: bool,
    /// 選んだ元を使うか（使わなければ、選び方の話をしない）
    chosen: bool,
    notes: Vec<String>,
}

fn sum_name(i: usize) -> String {
    format!("#sum{i}")
}

fn count_name(i: usize) -> String {
    format!("#count{i}")
}

/// → の左の式（分割の幅が 1 つでもあるとき）
fn meshes<'a>(var: &str, body: &'a Expr) -> Option<(&'a [Expr], &'a Expr)> {
    let Expr::Op { op, args } = unroll_mlim(var, body).1 else { return None };
    let (body, lefts) = args.split_last().filter(|_| op == PLIM_PAIR)?;
    lefts.iter().any(|l| matches!(l, Expr::Op { op, .. } if op == "mesh")).then_some((lefts, body))
}

/// 式の中の全部の節を見る
fn visit(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    let f = std::cell::RefCell::new(f);
    let _ = e.rewrite(&|n| {
        (f.borrow_mut())(n);
        None
    });
}

impl Asked {
    /// 節 `@mlim((|Δ|, …), (0, …)) 中身` を読む。分割の幅の極限でなければ `None`
    pub(crate) fn read(x: &mut Expander, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Asked>, String> {
        let Some((lefts, body)) = meshes(var, body) else { return Ok(None) };
        let Some((side, to)) = args.split_last() else { return Ok(None) };
        let mut moved: Vec<Moved> = Vec::new();
        let mut parts = Vec::new();
        for l in lefts {
            match l {
                // 直積の幅 |Δ_1×Δ_2| は、どの分割の幅も 0 へ
                Expr::Op { op, args } if op == "mesh" && args.len() == 1 => parts.extend(factors(&args[0])),
                _ => return Err("分割の幅とほかの量を、一緒に近づける極限は、まだ書けません（→ の左は |Δ| だけにしてください）".into()),
            }
        }
        for of in &parts {
            let Some(name) = name_of(x, of) else {
                if let Expr::Var(v) = of {
                    if x.params.contains_key(v) {
                        let v = partition::shown_name(v);
                        return Err(format!("{v} はスライダーなので、分割の幅 |{v}| の極限にできません（{v}=[0, 0.5, 1] のような分割の行にしてください）"));
                    }
                }
                nodes_of(x, of).or_else(|e| if matches!(of, Expr::Index { .. }) { Ok(crate::views::partition::from_points(vec![0.0, 1.0], Vec::new())?) } else { Err(e) })?;
                return Err("→ の左の |Δ| には、行で決めた分割の名前を書いてください（番号で変わる分割 Δ_n の極限は、lim_{n→∞} と書きます）".into());
            };
            if moved.iter().any(|m| m.name == name) {
                continue;
            }
            let base = crate::timing::whole(|| nodes_of(x, &Expr::Var(name.clone())))?;
            moved.push(Moved { name, base });
        }
        let below = matches!(side, Expr::Num(v) if *v < 0.0) || matches!(side, Expr::Neg(_));
        for t in to {
            if riemann::number(x, t) != Ok(0.0) || below {
                return Err("分割の幅 |Δ| は 0 より大きいので、0 に近づける極限だけを書けます（|Δ| → 0）".into());
            }
        }
        let mut out = Asked { moved, body: body.clone(), frame: body.clone(), parts: Vec::new(), arbitrary: false, chosen: false, notes: Vec::new() };
        out.split(x)?;
        Ok(Some(out))
    }

    /// 動かす分割の番号
    fn place(&self, x: &Expander, e: &Expr) -> Option<usize> {
        let name = name_of(x, e)?;
        self.moved.iter().position(|m| m.name == name)
    }

    /// 節が、動かす分割の上の和 1 つか
    fn part(&self, x: &mut Expander, e: &Expr) -> Result<Option<Part>, String> {
        if let Some(w) = wide::Wide::read(self, x, e)? {
            let sum = Sum { kind: w.pieces.kind, ..w.pieces.axes[0].clone() };
            let of = w.of.iter().flatten().next().copied().unwrap_or(0);
            return Ok(Some(Part { sum, of, shares: None, whole: None, wide: Some(Box::new(w)) }));
        }
        let (sum, of) = match e {
            Expr::Op { op, args } if matches!(op.as_str(), "rsum" | "upsum" | "downsum") && !riemann::is_taken(x, args) => {
                let Some(of) = args.get(2).and_then(|d| self.place(x, d)) else { return Ok(None) };
                (Sum::of(x, op, args)?, of)
            }
            // sup_ζ R・inf_ζ R は、上の和・下の和（小区間のすべての点から選ぶとき）
            Expr::Op { op, args } if matches!(op.as_str(), "choicesup" | "choiceinf" | "choicemax" | "choicemin") => {
                let [Expr::Var(z), Expr::Text(_), Expr::Op { op: inner, args: r }] = args.as_slice() else { return Ok(None) };
                if inner != "rsum" || !matches!(r.get(3), Some(Expr::Var(t)) if t == z) || riemann::is_taken(x, r) || op.ends_with("max") || op.ends_with("min") {
                    return Ok(None);
                }
                let Some(of) = r.get(2).and_then(|d| self.place(x, d)) else { return Ok(None) };
                let s = Sum::of(x, inner, r)?;
                if !matches!(&s.tags, Tags::Chosen(c) if c.unrestricted()) {
                    return Ok(None);
                }
                let kind = if op == "choicesup" { Kind::Upper } else { Kind::Lower };
                (Sum { kind, tags: Tags::Share(0.0), written: Vec::new(), ..s }, of)
            }
            // Σ で書いた和
            Expr::Bin(BinOp::Mul | BinOp::Div, ..) | Expr::Binder { .. } => {
                let mut found = false;
                visit(e, &mut |n| found |= matches!(n, Expr::Binder { op, .. } if op == "sum"));
                if !found {
                    return Ok(None);
                }
                let read::Found::Sum(s) = read::read(x, e) else { return Ok(None) };
                let Some(of) = s.letter.clone().and_then(|l| self.place(x, &Expr::Var(l))) else { return Ok(None) };
                (*s, of)
            }
            _ => return Ok(None),
        };
        let shares = self.shares(x, &sum)?;
        Ok(Some(Part { sum, of, shares, whole: None, wide: None }))
    }

    /// 書き並べた代表点（`ζ=[0.1,0.4,0.9]`）なら、小区間の中の割合
    fn shares(&self, x: &mut Expander, s: &Sum) -> Result<Option<Rc<[f64]>>, String> {
        let listed = match &s.tags {
            Tags::Items(_) => true,
            Tags::Term(_, Expr::Index { name, .. }) => x.defs.seq(name).is_none() && x.defs.views.get(name).is_none() && name_of(x, &Expr::Var(name.clone())).is_none(),
            _ => false,
        };
        if !listed {
            return Ok(None);
        }
        (1..=s.nodes.count())
            .map(|k| {
                let t = s.tag(x, k)?;
                let (a, b) = (s.nodes.at(k - 1), s.nodes.at(k));
                Ok((riemann::number(x, &t)? - a) / (b - a))
            })
            .collect::<Result<Vec<f64>, String>>()
            .map(|v| Some(v.into()))
    }

    /// 中身を、和と、区間の数と、残りに分ける
    fn split(&mut self, x: &mut Expander) -> Result<(), String> {
        let state = std::cell::RefCell::new((Vec::<Part>::new(), None::<String>));
        let cell = std::cell::RefCell::new(&mut *x);
        let this = &*self;
        let frame = self.body.rewrite(&|n| {
            let found = this.part(&mut cell.borrow_mut(), n);
            let mut s = state.borrow_mut();
            match found {
                Ok(Some(p)) => {
                    s.0.push(p);
                    Some(Expr::Var(sum_name(s.0.len() - 1)))
                }
                Ok(None) => None,
                Err(e) => {
                    s.1.get_or_insert(e);
                    Some(n.clone())
                }
            }
        });
        let (parts, failed) = state.into_inner();
        if let Some(e) = failed {
            return Err(e);
        }
        self.parts = parts;
        self.frame = self.counted(x, &frame);
        // 選んだ元を使うか・任意か
        let (mut names, mut chosen, mut arbitrary) = (Vec::new(), false, false);
        visit(&self.frame, &mut |n| match n {
            Expr::Var(v) | Expr::Index { name: v, .. } => names.push(v.clone()),
            _ => {}
        });
        for n in names {
            if let Some(c) = choices_of(x, &Expr::Var(n))? {
                if c.nodes().is_some() {
                    chosen = true;
                }
                arbitrary |= c.arbitrary();
            }
        }
        for p in &self.parts {
            chosen |= p.sum.kind == Kind::Tagged;
            arbitrary |= p.wide.as_ref().map_or_else(|| p.sum.arbitrary(), |w| w.pieces.arbitrary());
        }
        (self.chosen, self.arbitrary) = (chosen, arbitrary);
        if self.parts.iter().any(|p| p.shares.is_some()) {
            self.notes.push("並べて書いた代表点は、小区間の中の割合にして使いました（増えた小区間は真ん中）".into());
        }
        let mut uses = !self.parts.is_empty();
        for m in &self.moved {
            uses |= partition::uses(x, &self.frame, None).is_some_and(|e| name_of(x, &e).as_deref() == Some(&m.name));
        }
        if !uses && !(0..self.moved.len()).any(|i| self.frame.uses_var(&count_name(i))) {
            let names: Vec<String> = self.moved.iter().map(|m| partition::shown_name(&m.name)).collect();
            self.notes.push(format!("中身が分割 {} を使っていないので、いつも同じ値です", names.join("・")));
        }
        Ok(())
    }

    /// 区間の数を文字にする: Σ の終わり・区間の数の式（スライダー n）・決めていない n
    fn counted(&self, x: &mut Expander, e: &Expr) -> Expr {
        let cell = std::cell::RefCell::new(&mut *x);
        let own = |e: &Expr| -> Option<usize> {
            let x = &mut *cell.borrow_mut();
            let of = partition::uses(x, e, None)?;
            // 選んだ元の名前が返ることもあるので、分割の名前にする
            self.place(x, &of)
        };
        let number = |e: &Expr| crate::expand::isolated(|| riemann::number(&mut cell.borrow_mut(), e)).ok();
        fn walk(e: &Expr, own: &dyn Fn(&Expr) -> Option<usize>, number: &dyn Fn(&Expr) -> Option<f64>, count: &dyn Fn(usize) -> f64) -> Expr {
            e.rewrite(&|n| {
                let Expr::Binder { op, var, args, body } = n else { return None };
                let [lo, hi] = args.as_slice() else { return None };
                if !matches!(op.as_str(), "sum" | "prod") {
                    return None;
                }
                let i = own(body)?;
                let (from, to) = (number(lo)?, number(hi)?);
                let name = Expr::Var(count_name(i));
                // 終わりが区間の数か、その 1 つ手前（始まりはどこでもよい）
                let hi = if to == count(i) {
                    name
                } else if to == count(i) - 1.0 && from <= 1.0 {
                    Expr::Bin(BinOp::Sub, Box::new(name), Box::new(Expr::Num(1.0)))
                } else {
                    return None;
                };
                Some(Expr::Binder { op: op.clone(), var: var.clone(), args: vec![lo.clone(), hi], body: Box::new(walk(body, own, number, count)) })
            })
        }
        let mut out = walk(e, &own, &number, &|i| self.moved[i].base.count() as f64);
        let x = cell.into_inner();
        for (i, m) in self.moved.iter().enumerate() {
            match partition::count_expr(x, &Expr::Var(m.name.clone())) {
                Some(Expr::Var(n)) => out = out.substitute(&|v| (v == n).then(|| Expr::Var(count_name(i)))),
                Some(c) if !matches!(c, Expr::Num(_)) => out = out.rewrite(&|n| (*n == c).then(|| Expr::Var(count_name(i)))),
                _ => {}
            }
        }
        if self.moved.len() == 1 && !x.params.contains_key("n") && x.defs.get("n").is_none() {
            out = out.substitute(&|v| (v == "n").then(|| Expr::Var(count_name(0))));
        }
        out
    }

    /// 中身が和 1 つだけか
    fn single(&self) -> Option<&Part> {
        match (&self.frame, self.parts.as_slice()) {
            (Expr::Var(v), [p]) if *v == sum_name(0) => Some(p),
            _ => None,
        }
    }

    /// 上の和と下の和の広がりで「どの選び方でも」を調べるか（和 1 つ。有理数だけの集合から選ぶ ζ のときは選び方を替えて試す）
    fn by_extremes(&self) -> bool {
        self.single().is_some_and(|p| match &p.sum.tags {
            _ if p.wide.is_some() => false,
            _ if p.sum.kind != Kind::Tagged => false,
            Tags::Chosen(c) => c.unrestricted(),
            _ => true,
        })
    }

    /// 和を、別の分割に置く
    fn placed(p: &Part, nodes: &Nodes, rule: Option<&Rule>) -> Option<Sum> {
        if let Some(s) = &p.shares {
            let tag = |k: usize| {
                let (a, b) = (nodes.at(k - 1), nodes.at(k));
                let t = a + (b - a) * s.get(k - 1).copied().unwrap_or(0.5);
                Expr::Num(partition::plain(t).parse::<f64>().ok().filter(|t| a <= *t && *t <= b).unwrap_or(t))
            };
            let tags = match rule {
                Some(r) => Tags::Share(share_of(r)?),
                None => Tags::Items((1..=nodes.count()).map(tag).collect()),
            };
            return Some(Sum { tags, nodes: nodes.clone(), count: None, letter: None, ..p.sum.clone() });
        }
        let mut s = p.sum.on(nodes)?;
        if let Some(r) = rule {
            s.tags = match &s.tags {
                Tags::Chosen(c) => Tags::Chosen(Rc::new(c.with_rule(r.clone()))),
                _ => Tags::Share(share_of(r)?),
            };
        }
        Some(s)
    }

    /// 分割を `nodes` に替えた、中身の値
    fn at(&self, x: &mut Expander, nodes: &[Nodes], rule: Option<&Rule>) -> Result<f64, String> {
        // 展開器は毎回新しく（覚えた数列の項 ζ_k に、前の分割の点が残らないように）
        let x = &mut Expander::new(x.defs, x.params);
        let list: Vec<(String, Nodes)> = self.moved.iter().zip(nodes).map(|(m, n)| (m.name.clone(), n.clone())).collect();
        crate::expand::isolated(|| {
            partition::replaced(&list, || {
                apart(rule.cloned(), || {
                    let mut values = Vec::new();
                    for p in &self.parts {
                        if let Some(w) = &p.wide {
                            let s = w.on(nodes, rule).map_or_else(|| w.reread(x), Ok)?;
                            let v = s.value(x)?;
                            values.push(riemann::number(x, &v)?);
                            continue;
                        }
                        let v = match Asked::placed(p, &nodes[p.of], rule) {
                            Some(s) => s.value(x)?,
                            // 番号の式で書いた代表点・ほかの集合から選んだ元は、名前から読み直す
                            None if p.sum.written.is_empty() => return Err("代表点を、別の分割に当てはめられません（ζ_k ∈ [x_{k-1}, x_k] の行で選んでください）".into()),
                            None => {
                                let mut args = vec![Expr::Var(p.sum.name.clone())];
                                args.extend(p.sum.written.iter().cloned());
                                Sum::of(x, "rsum", &args)?.value(x)?
                            }
                        };
                        values.push(riemann::number(x, &v)?);
                    }
                    let e = self.frame.substitute(&|v| {
                        let find = |head: &str| v.strip_prefix(head).and_then(|i| i.parse::<usize>().ok());
                        find("#sum").and_then(|i| values.get(i).map(|v| Expr::Num(*v))).or_else(|| find("#count").map(|i| Expr::Num(nodes[i].count() as f64)))
                    });
                    match &collapsed(x, &e)? {
                        Expr::Num(v) => Ok(*v),
                        e => riemann::number(x, e),
                    }
                })
            })
        })
    }

    /// 上の和と下の和（と、小区間ごとの下限と上限）
    fn extremes(&self, x: &mut Expander, nodes: &[Nodes]) -> Result<(f64, f64, Cells), String> {
        let p = &self.parts[0];
        if let Some(w) = &p.wide {
            let s = w.on(nodes, None).ok_or("上の和・下の和を、別の分割に当てはめられません")?;
            let e = crate::expand::isolated(|| s.extremes(x))?;
            return Ok((e.lower, e.upper, Vec::new()));
        }
        let s = Sum { nodes: nodes[p.of].clone(), ..p.sum.with_share(0.0) };
        let e = crate::expand::isolated(|| s.extremes(x))?;
        Ok((e.lower, e.upper, e.cells))
    }

    /// 中の和を ∫（上の和なら上積分・下の和なら下積分）に替えた式。そのまま極限になるときだけ: 選んだ点の和は積分でき、
    /// 残りが和の値の連続な式で、分割をほかに使わない。|Δ| は 0 にする
    fn settled(&self, x: &mut Expander) -> Option<Settled> {
        let mut forms = Vec::new();
        let mut values = Vec::new();
        let mut basis = Basis::Proven;
        for p in &self.parts {
            let i = p.whole.as_ref()?;
            let (v, form) = match p.sum.kind {
                Kind::Tagged if i.equal != Some(true) => return None,
                Kind::Lower => (i.lower?, i.lower_form.clone()),
                _ => (i.upper?, i.upper_form.clone()),
            };
            basis = basis.min(i.basis);
            values.push(v);
            forms.push(form);
        }
        let frame = self.frame.rewrite(&|n| match n {
            Expr::Op { op, args } if op == "mesh" && args.first().is_some_and(|a| factors(a).iter().all(|a| self.place(x, a).is_some())) => Some(Expr::Num(0.0)),
            _ => None,
        });
        let put = |values: &[Expr], e: &Expr| e.substitute(&|v| v.strip_prefix("#sum").and_then(|i| values.get(i.parse::<usize>().ok()?).cloned()));
        let numbers: Vec<Expr> = values.iter().map(|v| Expr::Num(*v)).collect();
        if self.single().is_none() {
            if values.iter().any(|v| !v.is_finite()) || partition::uses(x, &frame, None).is_some() || frame.uses_var("n") {
                return None;
            }
            let mut fine = true;
            visit(&frame, &mut |n| match n {
                Expr::Bin(BinOp::Div, _, b) => fine &= crate::expand::isolated(|| riemann::number(x, &put(&numbers, b))).is_ok_and(|v| v.abs() > 1e-9),
                Expr::Bin(BinOp::Pow, a, b) => {
                    let whole = matches!(&**b, Expr::Num(v) if v.fract() == 0.0 && *v >= 0.0);
                    fine &= whole || crate::expand::isolated(|| riemann::number(x, &put(&numbers, a))).is_ok_and(|v| v > 1e-9);
                }
                Expr::Bin(..) | Expr::Neg(_) | Expr::Num(_) | Expr::Const(_) => {}
                Expr::Var(v) => fine &= if v.starts_with('#') { v.starts_with("#sum") } else { x.params.contains_key(v) },
                Expr::Call(crate::functions::Func::Abs | crate::functions::Func::Sin | crate::functions::Func::Cos | crate::functions::Func::Exp, _) => {}
                _ => fine = false,
            });
            if !fine {
                return None;
            }
        }
        let value = match self.single() {
            Some(_) => values[0],
            None => crate::expand::isolated(|| riemann::number(x, &put(&numbers, &frame))).ok().filter(|v| v.is_finite())?,
        };
        let form = forms.into_iter().collect::<Option<Vec<Expr>>>().map(|f| put(&f, &frame));
        Some(Settled { value, form, basis, frame })
    }
}

/// δ の段の数の既定
fn usual(asked: &Asked) -> usize {
    asked.parts.iter().filter_map(|p| p.wide.as_ref()).map(|w| w.steps()).min().unwrap_or(STEPS[usize::from(asked.moved.len() > 1)])
}

/// 式の中の長い Σ・Π を、項ごとに計算した数にする（ふつうの展開は、項の式を全部並べるので、項の数に限りがある）
fn collapsed(x: &mut Expander, e: &Expr) -> Result<Expr, String> {
    let cell = std::cell::RefCell::new(x);
    let failed = std::cell::RefCell::new(None::<String>);
    let out = e.rewrite(&|n| {
        let Expr::Binder { op, var, args, body } = n else { return None };
        let ([lo, hi], "sum" | "prod") = (args.as_slice(), op.as_str()) else { return None };
        let x = &mut **cell.borrow_mut();
        let ends = (riemann::number(x, lo).ok()?, riemann::number(x, hi).ok()?);
        if !(ends.1 - ends.0 >= 64.0) || !ends.1.is_finite() || ends.0.fract() != 0.0 || ends.1.fract() != 0.0 {
            return None;
        }
        let (mut sum, mut product) = (crate::accurate::Sum::default(), 1.0);
        for k in ends.0 as i64..=ends.1 as i64 {
            let term = body.substitute(&|v| (v == var).then_some(Expr::Num(k as f64)));
            match collapsed(x, &term).and_then(|t| riemann::number(x, &t)) {
                Ok(v) if op == "sum" => sum.add(v),
                Ok(v) => product *= v,
                Err(e) => {
                    failed.borrow_mut().get_or_insert(e);
                    break;
                }
            }
        }
        Some(Expr::Num(if op == "sum" { sum.value() } else { product }))
    });
    match failed.into_inner() {
        Some(e) => Err(e),
        None => Ok(out),
    }
}

/// 規則の選び方の、小区間の中の割合（関数や数の種類で選ぶものは `None`）
fn share_of(r: &Rule) -> Option<f64> {
    match r {
        Rule::Left => Some(0.0),
        Rule::Right => Some(1.0),
        Rule::Middle => Some(0.5),
        Rule::Share(s) => Some(*s),
        _ => None,
    }
}

/// 極限になる式
#[derive(Debug, Clone)]
struct Settled {
    value: f64,
    /// ∫ と数だけの式
    form: Option<Expr>,
    basis: Basis,
    /// 和を文字のままにした式（文にするため）
    frame: Expr,
}

/// どんな選び方でも同じか
#[derive(Debug, Clone, PartialEq)]
enum Any {
    /// 選ばない（上の和・区間の数など）
    None,
    /// 同じ値（±∞ も）
    Same(f64),
    /// 選び方で変わる（下と上）
    Differ(f64, f64),
    Unknown,
}

/// 試した選び方
fn rules() -> [Rule; 6] {
    [Rule::Left, Rule::Right, Rule::Middle, Rule::Random(1), Rule::Rational, Rule::Irrational]
}

/// 1 段の中の計算 1 つ
#[derive(Debug, Clone, Copy, PartialEq)]
enum Task {
    /// この行の選び方の値（作り方の番号）
    Own(usize),
    /// 上の和と下の和
    Ends(usize),
    /// 選び方を替えた値（作り方・選び方の番号）
    Rule(usize, usize),
}

/// 小区間ごとの下限と上限
type Cells = Vec<[f64; 2]>;

/// 段の途中の広がり
type Span = Option<(End, End)>;

fn widen(span: &mut Span, e: f64, at: &[f64]) {
    if e.is_nan() {
        return;
    }
    let end = End { e, noise: 1e-15 * if e.is_finite() { e.abs() } else { 0.0 }, at: at.to_vec() };
    match span {
        None => *span = Some((end.clone(), end)),
        Some((lo, hi)) => {
            if e < lo.e {
                *lo = end;
            } else if e > hi.e {
                *hi = end;
            }
        }
    }
}

/// 調べている途中・終わった結果
#[derive(Debug, Clone)]
struct Net {
    asked: Asked,
    /// δ の指数: $k$ 段目の δ は $2^{u-k}$
    unit: i32,
    /// この行の選び方の広がり・どんな選び方でもの広がり（使えた段）
    own: Vec<Shell>,
    any: Vec<Shell>,
    /// 等分の分割での、この行の選び方の値（段ごと。計算できなければ NaN）
    even: Vec<f64>,
    /// 今の分割を細かくしたものの、小区間ごとの下限と上限（段ごと。図の帯・上の和の短冊）
    cells: Vec<Rc<Cells>>,
    /// 式の中の値だけが要る（絵のための計算をしない）
    quick: bool,
    /// 次に調べる段（1 から）と、その段の途中
    next: usize,
    task: usize,
    span: [Span; 2],
    /// 計算できなかった分割の理由（この行の選び方）と、できた数・できなかった数
    failed: Option<String>,
    counts: [usize; 2],
}

/// 分割の作り方の差し替え口（[`Nearby`]）: k 段目の広がり
struct Partitions<'n, 'x, 'a> {
    net: &'n mut Net,
    x: &'x mut Expander<'a>,
}

impl Nearby for Partitions<'_, '_, '_> {
    fn shell(&mut self, k: usize) -> Result<Option<Shell>, String> {
        while self.net.next <= k {
            self.net.step(self.x, true);
        }
        Ok(self.net.own.iter().find(|s| s.k == k).cloned())
    }
}

impl Net {
    fn new(asked: Asked) -> Net {
        let length = asked.moved.iter().map(|m| m.base.ends().1 - m.base.ends().0).fold(0.0, f64::max);
        let unit = (length.log2() - 1e-9).ceil() as i32;
        Net { asked, unit, own: Vec::new(), any: Vec::new(), even: Vec::new(), cells: Vec::new(), quick: false, next: 1, task: 0, span: [None, None], failed: None, counts: [0; 2] }
    }

    fn delta(&self, k: usize) -> f64 {
        f64::from(self.unit - k as i32).exp2()
    }

    /// 1 段の計算の並び
    fn tasks(&self) -> Vec<Task> {
        let plans = plans(self.asked.moved.len());
        // 時間のかかる和（上の和・𝟏_ℚ）は、作り方を減らす: 細かくしたもの・等分・1 か所だけ粗いもの・無理数の点・片方だけ細かい組
        let slow = self.asked.parts.iter().any(|p| p.wide.as_ref().is_some_and(|w| w.slow));
        let mut out: Vec<Task> = (0..plans.len()).filter(|j| !slow || [0, 1, 4, 6, 8].contains(j)).map(Task::Own).collect();
        // 選び方の話が、中の和の判定から決まっているか
        let sure = self.asked.parts.iter().all(|p| p.whole.as_ref().is_some_and(|i| i.upper.is_some() && i.lower.is_some()));
        if self.asked.by_extremes() {
            if !(self.quick && sure) {
                out.extend([0, 1, 5].map(Task::Ends));
            }
        } else if self.asked.chosen {
            let equal = !self.asked.parts.is_empty() && self.asked.parts.iter().all(|p| p.sum.kind != Kind::Tagged || p.whole.as_ref().is_some_and(|i| i.equal == Some(true)));
            if equal && !self.quick {
                out.extend((0..3).map(|r| Task::Rule(1, r)));
            } else if !equal {
                out.extend([1, 5, 6].into_iter().flat_map(|j| (0..rules().len()).map(move |r| Task::Rule(j, r))));
            }
        }
        out
    }

    /// 1 段で試す分割の作り方の数
    fn ways(&self) -> usize {
        self.tasks().iter().filter(|t| matches!(t, Task::Own(_))).count()
    }

    /// 計算を 1 つ進める。時間で区切られたら偽（同じ計算を、次の頼みでもう一度）。`last` なら区切らずに計算している
    fn step(&mut self, x: &mut Expander, last: bool) -> bool {
        let k = self.next;
        let tasks = self.tasks();
        let task = tasks[self.task];
        let j = match task {
            Task::Own(j) | Task::Ends(j) | Task::Rule(j, _) => j,
        };
        let delta = self.delta(k);
        let plan = plans(self.asked.moved.len()).swap_remove(j);
        let nodes: Result<Vec<Nodes>, String> = self.asked.moved.iter().zip(&plan).map(|(m, (kind, s))| make::make(*kind, &m.base, delta * s, k)).collect();
        let side = self.asked.single().map(|p| p.sum.kind).filter(|k| *k != Kind::Tagged);
        let (found, paused) = match &nodes {
            Err(e) => (Err(e.clone()), false),
            Ok(nodes) => crate::timing::trial(|| match (task, side) {
                (Task::Own(_), Some(side)) => self.asked.extremes(x, nodes).map(|(l, u, c)| if side == Kind::Upper { (u, u, c) } else { (l, l, c) }),
                (Task::Own(_), None) => self.asked.at(x, nodes, None).map(|v| (v, v, Vec::new())),
                (Task::Ends(_), _) => self.asked.extremes(x, nodes),
                (Task::Rule(_, r), _) => self.asked.at(x, nodes, Some(&rules()[r])).map(|v| (v, v, Vec::new())),
            }),
        };
        if paused && !last {
            return false;
        }
        let own = matches!(task, Task::Own(_));
        // 表示に使う数: 区間の数（分割ごと）と、作り方の番号
        let mut at: Vec<f64> = nodes.iter().flatten().map(|n| n.count() as f64).collect();
        at.push(j as f64);
        if own {
            self.counts[usize::from(found.is_err())] += 1;
            if j == 1 {
                self.even.push(found.as_ref().map_or(f64::NAN, |v| v.0));
            }
        }
        match found {
            Ok((lo, hi, cells)) => {
                if j == 0 && (side.is_some() || matches!(task, Task::Ends(_))) {
                    self.cells.push(Rc::new(cells));
                }
                let span = &mut self.span[usize::from(!own)];
                widen(span, lo, &at);
                widen(span, hi, &at);
            }
            Err(e) if own => {
                self.failed.get_or_insert(e);
            }
            Err(_) => {}
        }
        self.task += 1;
        if self.task == tasks.len() {
            let [own, any] = std::mem::take(&mut self.span);
            self.own.extend(own.map(|(lo, hi)| Shell { k, lo, hi }));
            self.any.extend(any.map(|(lo, hi)| Shell { k, lo, hi }));
            self.next += 1;
            self.task = 0;
        }
        true
    }

    /// 中の和が積分できるかを調べる。時間で区切られたら偽
    fn judge_sums(&mut self, x: &mut Expander) -> bool {
        for p in &mut self.asked.parts {
            if p.whole.is_some() || p.sum.weight.is_some() {
                continue;
            }
            if let Some(w) = &p.wide {
                p.whole = Some(crate::expand::isolated(|| w.integrable(x)));
                continue;
            }
            let f = p.sum.f.at(&Expr::Var("x".into()));
            let (a, b) = (p.sum.nodes.expr(0), p.sum.nodes.expr(p.sum.nodes.count()));
            match crate::expand::isolated(|| integrable(x, &f, "x", &a, &b)) {
                Ok(i) => p.whole = Some(i),
                Err(e) if e.starts_with(PAUSED) => return false,
                Err(e) => p.whole = Some(Integrable { upper: None, lower: None, upper_form: None, lower_form: None, equal: None, basis: Basis::Unknown, reason: e }),
            }
        }
        true
    }

    fn answer(&self, x: &mut Expander) -> Answer {
        // 丸めの残りだけの値は 0
        let settled = self.asked.settled(x).map(|s| Settled { value: cleaned(s.value, size(&self.own).max(size(&self.any))), ..s });
        let line = extrapolated(&self.even);
        let mut why = Vec::new();
        let mut own = judge(&self.own, settled.as_ref().map(|s| s.value).or(line));
        match (&settled, own) {
            (Some(s), Verdict::Value(v)) if !near(v, s.value, 0.01 * size(&self.own) + 4.0 * width(&self.own)) => {
                own = Verdict::Unknown;
                why.push("分割を細かくした値と、積分の値が食い違いました".into());
            }
            // 定理で決まる値は、段の少ない標本の広がりより確か
            (Some(s), Verdict::Differ(..)) if s.value.is_finite() && self.quick && s.basis == Basis::Proven => own = Verdict::Value(s.value),
            (Some(s), Verdict::Differ(lo, hi)) if s.value.is_finite() => {
                own = Verdict::Unknown;
                why.push(format!("分割を細かくした値が {} から {} まで残り、積分の値と食い違いました", super::number(lo), super::number(hi)));
            }
            (Some(s), _) => own = if s.value.is_finite() { Verdict::Value(s.value) } else { Verdict::Infinite(s.value) },
            (None, Verdict::Unknown) => {
                if let Some(v) = line.filter(|v| shrinking(&self.own, *v)) {
                    own = Verdict::Value(v);
                    why.push("ゆっくり近づくので、等分を細かくした値を延ばして決めました".into());
                }
            }
            // 延ばせない列は、広がりの真ん中。広がりの桁までにする
            (None, Verdict::Value(v)) if !line.is_some_and(|l| l == v) && width(&self.own) > 1e-6 * size(&self.own) => {
                let unit = 10f64.powf(width(&self.own).log10().floor());
                own = Verdict::Value(partition::plain((v / unit).round() * unit).parse().unwrap_or(v));
                why.push("近づき方がそろわないので、確かな桁までの値です".into());
            }
            _ => {}
        }
        if let Verdict::Value(v) = &mut own {
            *v = cleaned(*v, size(&self.own));
        }
        // 書き並べた代表点は、有理数かどうかの分からない数なので、選び方で変わるときは決められない
        let listed = self.asked.parts.iter().any(|p| p.shares.is_some());
        let mut basis = Basis::Numeric;
        let any = if !self.asked.chosen {
            Any::None
        } else if let Some(s) = &settled {
            basis = s.basis;
            Any::Same(s.value)
        } else {
            let equal = self.asked.single().is_some_and(|p| p.wide.is_some() && p.whole.as_ref().is_some_and(|i| i.equal == Some(true)));
            let whole = self.asked.single().filter(|_| self.asked.by_extremes()).and_then(|p| p.whole.as_ref());
            match whole.map(|i| (i.lower, i.upper, i.basis)) {
                Some((Some(l), Some(u), b)) => {
                    basis = b;
                    let (l, u) = (cleaned(l, size(&self.any)), cleaned(u, size(&self.any)));
                    if l == u { Any::Same(l) } else { Any::Differ(l, u) }
                }
                // 積分できると分かっていて、値の式だけが無い
                _ if equal && matches!(own, Verdict::Value(_)) => {
                    basis = self.asked.parts.iter().filter_map(|p| p.whole.as_ref()).map(|i| i.basis).min().unwrap_or(Basis::Numeric);
                    let Verdict::Value(v) = own else { unreachable!() };
                    Any::Same(v)
                }
                // 選び方の全部が、この選び方の値へ同じ速さで縮む
                _ if matches!(own, Verdict::Value(v) if shrinking(&self.any, v)) => {
                    let Verdict::Value(v) = own else { unreachable!() };
                    Any::Same(v)
                }
                _ => match judge(&self.any, if let Verdict::Value(v) = own { Some(v) } else { None }) {
                    Verdict::Value(v) | Verdict::Infinite(v) => Any::Same(cleaned(v, size(&self.any))),
                    Verdict::Differ(l, u) => {
                        let (l, u) = snapped(&self.any, l, u);
                        Any::Differ(l, u)
                    }
                    Verdict::Unknown => Any::Unknown,
                },
            }
        };
        if listed && !matches!(any, Any::Same(_)) {
            own = Verdict::Unknown;
            why = vec!["並べて書いた代表点からは、細かくしたときの選び方が 1 つに決まりません".into()];
        }
        // 全部の選び方で同じ値なら、この選び方でもその値
        if let (Verdict::Unknown, Any::Same(v), true) = (own, &any, why.is_empty()) {
            own = if v.is_finite() { Verdict::Value(*v) } else { Verdict::Infinite(*v) };
        }
        if let Verdict::Differ(l, h) = &mut own {
            (*l, *h) = snapped(&self.own, *l, *h);
        }
        Answer { own, any, basis, settled, why }
    }
}

/// 答え
#[derive(Debug, Clone)]
struct Answer {
    /// この行の選び方での極限
    own: Verdict,
    any: Any,
    /// `any` の根拠
    basis: Basis,
    settled: Option<Settled>,
    why: Vec<String>,
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    a == b || (a - b).abs() <= tol.max(1e-12)
}

/// 有限の値の大きさ
fn size(shells: &[Shell]) -> f64 {
    shells.iter().flat_map(|s| [s.lo.e.abs(), s.hi.e.abs()]).filter(|v| v.is_finite()).fold(0.0, f64::max)
}

fn width(shells: &[Shell]) -> f64 {
    shells.last().map_or(0.0, |s| s.hi.e - s.lo.e)
}

/// 丸めの残りだけの値は 0。短く書ける数との差が丸めだけなら、その数
fn cleaned(v: f64, size: f64) -> f64 {
    if !v.is_finite() {
        return v;
    }
    let short: f64 = partition::plain(v).parse().unwrap_or(v);
    if v.abs() <= 1e-9 * size { 0.0 } else if (short - v).abs() <= 1e-13 * v.abs() { short } else { v }
}

/// 標本の端は、丸めの分だけ落とす
fn rounded(v: f64) -> f64 {
    if v.is_finite() { partition::short(v).parse().unwrap_or(v) } else { v }
}

/// 段ごとの離れ方が、決まった割合より速く縮むか（1/ln のような遅いものは入れない）
fn shrinking(shells: &[Shell], v: f64) -> bool {
    let off: Vec<f64> = shells.iter().map(|s| (s.hi.e - v).abs().max((s.lo.e - v).abs())).collect();
    let n = off.len();
    let a = n / 3;
    n >= 6 && off.iter().all(|d| d.is_finite()) && off[n - 1] <= 0.8f64.powi((n - 1 - a) as i32) * off[a]
}

/// 広がりの両端の行き先: 段を追って短い数に近づいていれば、その数（0.00072 → 0）。ほかは標本の値のまま
fn snapped(shells: &[Shell], lo: f64, hi: f64) -> (f64, f64) {
    let one = |v: f64, pick: fn(&Shell) -> f64| {
        if !v.is_finite() {
            return v;
        }
        let own: Vec<Shell> = shells.iter().map(|s| Shell { k: s.k, lo: End { e: pick(s), noise: 0.0, at: Vec::new() }, hi: End { e: pick(s), noise: 0.0, at: Vec::new() } }).collect();
        let last = own.last().map_or(v, |s| s.lo.e);
        [1.0, 0.1, 0.01].into_iter().map(|u| (last / u).round() * u).find(|c| shrinking(&own, *c)).map_or(rounded(v), rounded)
    };
    (one(lo, |s| s.lo.e), one(hi, |s| s.hi.e))
}

/// δ を半分ずつにした値の列を延ばした極限（いちばん落ち着く延ばし方。落ち着かなければ `None`）
fn extrapolated(v: &[f64]) -> Option<f64> {
    if v.len() < 4 || v[v.len() - 4..].iter().any(|v| !v.is_finite()) {
        return None;
    }
    let mix = |v: &[f64], q: f64| -> Vec<f64> { v.windows(2).map(|w| (q * w[1] - w[0]) / (q - 1.0)).collect() };
    let first = mix(v, 2.0);
    // 差の比が一定の列（√δ の速さなど）
    let aitken = |v: &[f64]| -> Vec<f64> { v.windows(3).map(|w| { let d = w[2] - 2.0 * w[1] + w[0]; if d == 0.0 { w[2] } else { w[2] - (w[2] - w[1]).powi(2) / d } }).collect() };
    let ratio = aitken(v);
    let (twice, slope) = (aitken(&ratio), mix(&ratio, 2.0));
    let size = v.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    [v.to_vec(), mix(&first, 4.0), mix(v, 4.0), first, ratio, twice, slope]
        .into_iter()
        .filter_map(|s| {
            let [.., a, b] = s.as_slice() else { return None };
            // 偶然に近い 2 つを選ばないよう、その前の差も見る
            let before = s.len().checked_sub(3).map_or(0.0, |i| 0.1 * (a - s[i]).abs());
            let d = (b - a).abs().max(before);
            (b.is_finite() && d.is_finite()).then_some((d, *b))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(d, _)| *d <= 1e-4 * size)
        .map(|(d, v)| {
            // 延ばした値の確かな桁まで（2.00001 ± 0.00001 は 2）
            let unit = 10f64.powf((5.0 * d).log10().ceil());
            if d <= 1e-13 * size || !unit.is_finite() || unit == 0.0 { v } else { partition::plain((v / unit).round() * unit).parse().unwrap_or(v) }
        })
}

// ---------------------------------------------------------------------------
// 式の中の値
// ---------------------------------------------------------------------------

const UNKNOWN: &str = "極限を数値では決められません（分割を細かくしても、値の広がりが 1 点に縮むか分かりません）";

/// 最後まで計算した答え（同じ頼みは覚えておく）
fn finished(x: &mut Expander, asked: Asked) -> Result<(Net, Answer), String> {
    let key = crate::timing::digest(&[&"netlimit.partitions", &asked, x.params, &crate::expand::current_defs(), &crate::views::settings()]);
    if let Resumed::Done(v) = resume::<(Net, Answer)>(&key) {
        save(&key, v.clone(), true);
        return Ok(v);
    }
    let mut steps = usual(&asked);
    let mut net = Net::new(asked);
    net.quick = true;
    crate::timing::whole(|| {
        net.judge_sums(x);
        // 値が定理で決まっていれば、確かめは粗い段だけ
        if net.asked.settled(x).is_some_and(|s| s.basis == Basis::Proven) {
            steps = steps.min(if net.asked.parts.iter().any(|p| p.wide.as_ref().is_some_and(|w| w.slow)) { 4 } else { 6 });
        }
        Partitions { net: &mut net, x }.shell(steps).map(|_| ())
    })?;
    let a = net.answer(x);
    refused(x, &net, &a)?;
    save(&key, (net.clone(), a.clone()), true);
    Ok((net, a))
}

/// どの分割でも計算できなかったときの誤り
fn refused(x: &mut Expander, net: &Net, a: &Answer) -> Result<(), String> {
    if !net.own.is_empty() || !matches!(a.any, Any::None | Any::Unknown) || a.settled.is_some() {
        return Ok(());
    }
    let mut vars = Vec::new();
    net.asked.body.collect_vars(&mut vars);
    if vars.iter().any(|v| matches!(v.as_str(), "x" | "y" | "z") && !x.params.contains_key(v)) && net.failed.as_deref() == Some("値が実数になりません") {
        return Err(COORDINATES.into());
    }
    Err(net.failed.clone().unwrap_or_else(|| super::NO_VALUE.into()))
}

/// 範囲の文「0 から 1 まで」
fn between(lo: f64, hi: f64) -> String {
    format!("{} から {} まで", told(lo), told(hi))
}

/// 数の文（6 桁）
fn told(v: f64) -> String {
    if v.is_finite() && (v == 0.0 || (1e-4..1e7).contains(&v.abs())) { partition::short(v).replace('-', "−") } else { super::number(v) }
}

/// 式の中の極限の値。分割の幅の極限でなければ `None`
pub(crate) fn value(x: &mut Expander, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Expr>, String> {
    let Some(asked) = Asked::read(x, var, args, body)? else { return Ok(None) };
    crate::expand::mark_numeric();
    let arbitrary = asked.arbitrary;
    let (_, a) = finished(x, asked)?;
    if arbitrary {
        return match a.any {
            Any::Same(v) => Ok(Some(Expr::Num(v))),
            Any::Differ(lo, hi) => Err(format!("極限は決まりません（代表点の選び方で {}変わります）", between(lo, hi))),
            _ => Err(UNKNOWN.into()),
        };
    }
    if let Any::Differ(lo, hi) = a.any {
        add_note(&format!("この行の選び方での極限（選び方で {}変わります）", between(lo, hi)));
    }
    match a.own {
        Verdict::Value(v) | Verdict::Infinite(v) => Ok(Some(Expr::Num(v))),
        Verdict::Differ(lo, hi) => Err(format!("極限は存在しません（分割の作り方で {}変わります）", between(lo, hi))),
        Verdict::Unknown => Err(UNKNOWN.into()),
    }
}

/// 極限の節（分割の幅の極限のときだけ）
fn limit_of<'e>(e: &'e Expr) -> Option<(&'e str, &'e [Expr], &'e Expr)> {
    match e {
        Expr::Binder { op, var, args, body } if op == PLIM && meshes(var, body).is_some() => Some((var, args, body)),
        _ => None,
    }
}

/// $\sup_\zeta\lim_{|\Delta|\to0}R$・$\inf_\zeta\lim$: 選び方の全部での極限の上限・下限。上の和に近い値を選んでいけば、極限は上積分になる
pub(crate) fn outer(x: &mut Expander, of: &Expr, set: &Expr, body: &Expr, max: bool) -> Result<Option<Expr>, String> {
    let Some((var, args, inner)) = limit_of(body) else { return Ok(None) };
    let Some(asked) = Asked::read(x, var, args, inner)? else { return Ok(None) };
    if !asked.chosen {
        return Ok(None);
    }
    check_outer(x, of, set)?;
    crate::expand::mark_numeric();
    let (_, a) = finished(x, asked)?;
    match a.any {
        Any::Same(v) => Ok(Some(Expr::Num(v))),
        Any::Differ(lo, hi) => {
            add_note(&format!("極限は、選び方で {}変わります", between(lo, hi)));
            Ok(Some(Expr::Num(if max { hi } else { lo })))
        }
        _ => Err(UNKNOWN.into()),
    }
}

/// 上限の下に書いた元が、小区間から選ぶ行の名前か
fn check_outer(x: &mut Expander, of: &Expr, set: &Expr) -> Result<(), String> {
    let name = match of {
        Expr::Var(n) | Expr::Index { name: n, .. } => n.clone(),
        _ => String::new(),
    };
    let own = choices_of(x, &Expr::Var(name.clone()))?.is_some_and(|c| c.nodes().is_some());
    if own && (matches!(set, Expr::Text(_)) || matches!(of, Expr::Index { .. })) {
        return Ok(());
    }
    Err(format!("極限の外の上限・下限は、小区間から選ぶ {}_k ∈ [x_{{k-1}}, x_k] の行の名前で取ってください", crate::views::choice::greek(&name)))
}

/// 厳密値の道に渡す式: 選び方によらずに決まるときだけ（⚙ の選び方は厳密値の計算に届かないので、選び方で変わる値は渡さない）
pub(super) fn exact_form(defs: &crate::expand::Defs, params: &crate::eval::Params, var: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
    let x = &mut Expander::new(defs, params);
    crate::expand::isolated(|| {
        let asked = Asked::read(x, var, args, body).ok()??;
        let mut net = Net::new(asked);
        crate::timing::whole(|| net.judge_sums(x));
        net.asked.settled(x)?.form
    })
}

/// 分割の幅の極限だけの行・外に上限か下限の付いた行・番号で変わる分割の $\lim_{n\to\infty}$ の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let head = row.source.trim_start_matches(|c: char| c.is_whitespace() || c == '(');
    let over = head.starts_with("@mlim") || head.starts_with("@choice") && head.contains("@mlim");
    let along = head.starts_with("@lim") || head.starts_with("@seqlim");
    if !over && !along {
        return Ok(Shaped::No);
    }
    let Ok(e) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let x = &mut Expander::new(&defs, row.params);
    if along {
        return index::row(row, x, &e);
    }
    let (outside, inner) = match &e {
        Expr::Op { op, args } if op.starts_with("choice") => match args.as_slice() {
            [of, set, body] => (Some((of, set, op.ends_with("sup") || op.ends_with("max"))), body),
            _ => return Ok(Shaped::No),
        },
        e => (None, e),
    };
    let Some((var, args, body)) = limit_of(inner) else { return Ok(Shaped::No) };
    let Some(asked) = Asked::read(x, var, args, body)? else { return Ok(Shaped::No) };
    if let Some((of, set, _)) = outside {
        if !asked.chosen {
            return Ok(Shaped::No);
        }
        check_outer(x, of, set)?;
    }
    if !row.draw {
        return Ok(Shaped::Scene(crate::scene::Scene::new("分割の幅が 0 に近づく極限")));
    }
    let usual = usual(&asked);
    let steps = row.settings.number("steps", usual as f64).max(usual.min(6) as f64) as usize;
    let key = row.key("netlimit.partitions");
    let job = crate::timing::job();
    let (net, judged) = match resume::<(Net, bool)>(&key) {
        Resumed::Done(n) => {
            save(&key, n.clone(), true);
            n
        }
        // 同じ頼みの中で 2 回目に呼ばれた: 進めずに、続きを残す
        Resumed::Paused(n) => {
            save(&key, n.clone(), false);
            n
        }
        Resumed::Continue(old) => {
            let (mut net, _) = old.unwrap_or_else(|| (Net::new(asked), false));
            let judged = net.judge_sums(x);
            let mut going = true;
            while going && net.next <= steps {
                going = net.step(x, false) && !job.out_of_time();
            }
            let done = judged && net.next > steps;
            save(&key, (net.clone(), judged), done);
            (net, judged)
        }
    };
    if net.next <= steps || !judged {
        crate::timing::note_unfinished(&format!("|Δ| < {} まで", net.power(net.next.max(2) - 1)));
    }
    let a = net.answer(x);
    if net.next > steps && judged {
        refused(x, &net, &a)?;
    }
    draw::scene(row, x, &net, &a, steps, outside.map(|o| o.2)).map(Shaped::Scene)
}

impl Net {
    /// $k$ 段目の δ の文「2⁻³」「4」
    fn power(&self, k: usize) -> String {
        let e = self.unit - k as i32;
        if e >= 0 { super::number(f64::from(e).exp2()) } else { super::power(e.unsigned_abs() as usize) }
    }
}
