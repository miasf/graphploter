//! 種類を広げた和（$n$ 重・線・面・流束。`views/riemann/pieces.rs`）の、分割の幅が 0 に近づく極限（文書 28 の RL6 と RL9 のつなぎ）。
//!
//! 値の広がりの調べ方（作り方・段・判定）は 1 変数の和と同じ。ここが足すのは
//!
//! - 和の読み取りと、別の分割の組での和 [`Wide::on`]
//! - 極限が積分の値になるか [`Wide::integrable`]: 足す関数と図形の接ベクトルが箱の上で連続なら、どの選び方でも $\int f\,dS$（証明ずみ）。
//!   不連続な所があっても有界で、そこを含む小片の体積が細かくすると 0 へ縮むなら積分できる（数値）
//! - 段ごとの小片の絵 [`figure`]

use super::Asked;
use crate::ellipsis::tex_of;
use crate::eval::{Params, Program};
use crate::expand::Expander;
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::parser::Expr;
use crate::scene::{Frames, Scene};
use crate::views::choice::Rule;
use crate::views::darboux::{Basis, Integrable};
use crate::views::partition::Nodes;
use crate::views::riemann::pieces::{applies, draw, form, read, Pieces};
use crate::views::riemann::{read::tidied, Kind, Tags};
use crate::views::Row;

use super::make::refined;

/// 図に描く小片の数の目安（これより細かい段は、1 つ前の段の図のまま）
const DRAWN: usize = 1024;
/// 積分できるかを調べる箱の数の目安（分けた回数で決まるので、値の上限ではない）
const BOXES: usize = 1 << 15;

/// 種類を広げた和 1 つ
#[derive(Debug, Clone)]
pub(super) struct Wide {
    pub pieces: Pieces,
    /// 分割 d が、動かす分割の何番か（動かさない分割は `None`）
    pub of: Vec<Option<usize>>,
    /// 1 つの和に時間がかかるか（上の和・下の和と、𝟏_ℚ のように点の由来が要る関数）
    pub slow: bool,
}

impl Wide {
    /// 節が、動かす分割を使う広げた和か
    pub fn read(asked: &Asked, x: &mut Expander, e: &Expr) -> Result<Option<Wide>, String> {
        let pieces = match e {
            Expr::Op { op, args } if matches!(op.as_str(), "rsum" | "upsum" | "downsum") && !crate::views::riemann::is_taken(x, args) && applies(x, op, args) => Pieces::of(x, op, args)?,
            Expr::Bin(..) | Expr::Binder { .. } => match read::read(x, e) {
                Some(read::Found::Sum(p)) => *p,
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        let of: Vec<Option<usize>> = pieces
            .axes
            .iter()
            .map(|a| a.written.get(1).and_then(|p| asked.place(x, p)).or_else(|| a.letter.clone().and_then(|l| asked.place(x, &Expr::Var(l)))))
            .collect();
        if of.iter().all(Option::is_none) {
            return Ok(None);
        }
        let slow = pieces.kind != Kind::Tagged || !pieces.quick(x);
        Ok(Some(Wide { pieces, of, slow }))
    }

    /// どの分割も 0 へ縮むか（縮まない分割があれば、極限は積分ではない）
    fn full(&self) -> bool {
        self.of.iter().all(Option::is_some)
    }

    /// δ の段の数の既定（小片の数は、分割の数だけ速く増える）
    pub fn steps(&self) -> usize {
        match (self.of.iter().flatten().count(), self.slow) {
            (1, _) => 8,
            (2, false) => 7,
            (2, true) | (3, false) => 6,
            _ => 4,
        }
    }

    /// 動かす分割を `nodes` に替えた和。書き並べた代表点・番号の式の代表点なら `None`（名前から読み直す）
    pub fn on(&self, nodes: &[Nodes], rule: Option<&Rule>) -> Option<Pieces> {
        let own: Vec<Nodes> = self.of.iter().zip(&self.pieces.axes).map(|(of, a)| of.map_or_else(|| a.nodes.clone(), |i| nodes[i].clone())).collect();
        let mut p = self.pieces.on(&own)?;
        if let Some(r) = rule {
            for a in &mut p.axes {
                a.tags = match &a.tags {
                    Tags::Chosen(c) => Tags::Chosen(std::rc::Rc::new(c.with_rule(r.clone()))),
                    _ => Tags::Share(super::share_of(r)?),
                };
            }
        }
        Some(p)
    }

    /// 書いた引数から読み直した和（分割を替えている間に呼ぶ）
    pub fn reread(&self, x: &mut Expander) -> Result<Pieces, String> {
        if self.pieces.written.is_empty() {
            return Err("代表点を、別の分割に当てはめられません（ζ_k ∈ [x_{k-1}, x_k] の行で選んでください）".into());
        }
        let mut args = vec![Expr::Var(self.pieces.name.clone())];
        args.extend(self.pieces.written.iter().cloned());
        Pieces::of(x, "rsum", &args)
    }

    /// 極限が、どの選び方でも積分の値になるか
    pub fn integrable(&self, x: &mut Expander) -> Integrable {
        let none = |reason: &str| Integrable { upper: None, lower: None, upper_form: None, lower_form: None, equal: None, basis: Basis::Unknown, reason: reason.into() };
        if !self.full() {
            return none("幅が 0 に近づかない分割があるので、極限は積分ではありません");
        }
        let p = &self.pieces;
        let Ok((checked, density)) = p.density(x) else { return none("足す関数を式にできません") };
        if !p.quick(x) {
            return none("足す関数の値が、点の由来（有理数か）で変わります");
        }
        let names = p.names();
        let looks: Option<Vec<Look>> = checked.iter().map(|e| Look::of(e, &names, x.params, 0)).collect();
        let Some(looks) = looks else { return none("足す関数の連続な所が分かりません") };
        let ends: Vec<Interval> = p.axes.iter().map(|a| { let (a, b) = a.nodes.ends(); Interval::new(a, b) }).collect();
        let (basis, reason) = match smooth(&looks, &ends) {
            Some(true) => (Basis::Proven, "連続で、有界"),
            Some(false) => (Basis::Numeric, "有界で、不連続な所を含む小片の体積の合計が、細かくすると 0 に近づく"),
            None => return none("積分できるかは、連続な所の広さからは決められません"),
        };
        let value = p.integral(x);
        let form = value.map(|_| self.nested(&density));
        Integrable { upper: value, lower: value, upper_form: form.clone(), lower_form: form, equal: Some(true), basis, reason: reason.into() }
    }

    /// 積分の変数に書く文字
    fn letters(&self) -> Vec<String> {
        let p = &self.pieces;
        (0..p.dims()).map(|d| p.wanted(d).first().map_or_else(|| format!("u_{}", d + 1), |s| s.to_string())).collect()
    }

    fn lettered(&self, e: &Expr) -> Expr {
        let (names, letters) = (self.pieces.names(), self.letters());
        e.substitute(&|v| names.iter().position(|n| n == v).map(|d| Expr::Var(letters[d].clone())))
    }

    /// 重ねた ∫ の式（初めの分割が内側）
    fn nested(&self, density: &Expr) -> Expr {
        let mut e = self.lettered(density);
        for (a, l) in self.pieces.axes.iter().zip(self.letters()) {
            e = Expr::Binder { op: "int".into(), var: l, args: vec![a.nodes.expr(0), a.nodes.expr(a.nodes.count())], body: Box::new(e) };
        }
        e
    }

    /// 積分の形の LaTeX $\int_0^1\int_0^1x^2y\,dx\,dy$
    pub fn tex(&self, x: &mut Expander) -> Option<String> {
        let (_, density) = self.pieces.density(x).ok()?;
        let e = tidied(&self.lettered(&density));
        let t = tex_of(&e);
        if t.contains("\\ldots") || t.contains('#') || t.len() > 160 {
            return None;
        }
        let t = if matches!(e, Expr::Bin(crate::parser::BinOp::Add | crate::parser::BinOp::Sub, ..) | Expr::Neg(_)) { format!("\\left({t}\\right)") } else { t };
        let mut out = (String::new(), String::new());
        for (a, l) in self.pieces.axes.iter().zip(self.letters()) {
            let end = |k: usize| tex_of(&tidied(&a.nodes.expr(k)));
            out.0 = format!("\\int_{{{}}}^{{{}}}{}", end(0), end(a.nodes.count()), out.0);
            out.1.push_str(&format!("\\,d{l}"));
        }
        Some(format!("{}{t}{}", out.0, out.1))
    }

    /// 行に書いた和の LaTeX
    pub fn head(&self, x: &mut Expander) -> Option<String> {
        if !self.pieces.written.is_empty() {
            return Some(form::head(&self.pieces));
        }
        // 区間の数は、細かくすると変わる
        form::written(x, &self.pieces).map(|(mut t, _)| {
            let many = t.indices.len() > 1;
            t.indices.iter_mut().enumerate().for_each(|(d, i)| i[2] = if many { format!("n_{{{}}}", d + 1) } else { "n".into() });
            t.tex()
        })
    }
}

/// 箱の上の値の範囲と飾りを調べる式。場合分けは、箱の全部で条件が決まるかを見る
enum Look {
    Plain(Program),
    /// 場合ごとの、条件の余裕（真なら > 0、偽なら ≥ 0 で成り立つ）と、その場合の式
    Cases(Vec<(Vec<(Program, bool)>, Look)>),
}

impl Look {
    fn of(e: &Expr, names: &[String], params: &Params, depth: usize) -> Option<Look> {
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let program = |e: &Expr| Program::compile_with(e, &vars, params).ok().filter(Program::supports_interval);
        let first = std::cell::RefCell::new(None);
        let _ = e.rewrite(&|n| {
            if matches!(n, Expr::Call(Func::Piece, _)) && first.borrow().is_none() {
                first.replace(Some(n.clone()));
            }
            None
        });
        let Some(found) = first.into_inner() else { return program(e).map(Look::Plain) };
        let Expr::Call(_, args) = &found else { return None };
        if depth > 3 {
            return None;
        }
        // 並びは「条件の数・真の不等号の印・余裕…・値」の繰り返しと、最後の「どれでもない」
        let mut out = Vec::new();
        let mut k = 0;
        while k + 2 < args.len() {
            let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return None };
            let (n, strict) = (*n as usize, *strict as u64);
            let value = args.get(k + 2 + n)?;
            let margins = args[k + 2..k + 2 + n].iter().enumerate().map(|(j, m)| program(m).map(|m| (m, strict >> j & 1 == 1))).collect::<Option<Vec<_>>>()?;
            let whole = e.rewrite(&|n| (*n == found).then(|| value.clone()));
            out.push((margins, Look::of(&whole, names, params, depth + 1)?));
            k += n + 3;
        }
        Some(Look::Cases(out))
    }

    /// 箱の上の飾り（`Com` なら連続で有界、`Def` なら定義されていて有界）
    fn on(&self, b: &[Interval]) -> Dec {
        match self {
            Look::Plain(p) => {
                let r = p.eval_interval_dec(b);
                if r.bounded() { r.dec } else { Dec::Trv }
            }
            Look::Cases(list) => {
                let mut dec = Dec::Com;
                for (margins, value) in list {
                    let ranges: Vec<_> = margins.iter().map(|(m, strict)| (m.eval_interval_dec(b), *strict)).collect();
                    if ranges.iter().any(|(r, strict)| r.dec >= Dec::Def && (r.hi < 0.0 || *strict && r.hi <= 0.0)) {
                        continue;
                    }
                    let sure = ranges.iter().all(|(r, strict)| r.dec >= Dec::Def && (r.lo > 0.0 || !strict && r.lo >= 0.0));
                    dec = dec.min(value.on(b));
                    if sure {
                        return dec;
                    }
                    dec = dec.min(Dec::Def);
                }
                // どの場合にも入らない点があるかもしれない
                Dec::Trv
            }
        }
    }
}

/// 箱の上で全部の式が連続で有界なら `Some(true)`、有界で、連続と言えない箱の体積の合計が分けるほど縮むなら `Some(false)`、ほかは `None`
fn smooth(looks: &[Look], ends: &[Interval]) -> Option<bool> {
    let m = ends.len();
    let volume = |b: &[Interval]| -> f64 { b.iter().zip(ends).map(|(i, e)| (i.hi - i.lo) / (e.hi - e.lo)).product() };
    let mut open = vec![ends.to_vec()];
    let mut sizes: Vec<f64> = Vec::new();
    let bounded = loop {
        let mut bad = Vec::new();
        let mut fine = true;
        for b in &open {
            let dec = looks.iter().map(|l| l.on(b)).min().unwrap_or(Dec::Trv);
            if dec < Dec::Com {
                fine &= dec >= Dec::Def;
                bad.push(b.clone());
            }
        }
        if bad.is_empty() {
            // 途中で連続と言えない箱があっても、分けたら全部連続だった
            return Some(true);
        }
        sizes.push(bad.iter().map(|b| volume(b)).sum());
        if bad.len() << m > BOXES || sizes.len() > 14 {
            break fine;
        }
        open = bad
            .iter()
            .flat_map(|b| {
                (0..1usize << m).map(move |c| {
                    b.iter().enumerate().map(|(d, i)| { let mid = 0.5 * (i.lo + i.hi); if c >> d & 1 == 0 { Interval::new(i.lo, mid) } else { Interval::new(mid, i.hi) } }).collect::<Vec<_>>()
                })
            })
            .collect();
    };
    let n = sizes.len();
    (bounded && n >= 5 && sizes[n - 1] <= 0.25 * sizes[n - 4] && sizes[n - 1] < 0.1).then_some(false)
}

/// 段ごとの小片の絵（▶ のコマ）。戻り値は、段ごとの描いた小片の数
pub(super) fn figure(row: &Row, x: &mut Expander, asked: &Asked, w: &Wide, deltas: &[f64], s: &mut Scene, frames: &mut Frames) -> Vec<usize> {
    let mut levels: Vec<Pieces> = Vec::new();
    for &delta in deltas {
        let nodes: Option<Vec<Nodes>> = asked.moved.iter().map(|m| refined(&m.base, delta).ok()).collect();
        let fine = nodes.and_then(|n| w.on(&n, None).or_else(|| {
            let list: Vec<(String, Nodes)> = asked.moved.iter().zip(&n).map(|(m, n)| (m.name.clone(), n.clone())).collect();
            let x = &mut Expander::new(x.defs, x.params);
            crate::views::partition::replaced(&list, || w.reread(x).ok()?.fixed(x))
        }));
        let fine = fine.filter(|p| p.count() <= DRAWN as f64);
        levels.push(fine.or_else(|| levels.last().cloned()).unwrap_or_else(|| w.pieces.clone()));
    }
    let counts = levels.iter().map(|p| p.count() as usize).collect();
    crate::timing::whole(|| draw::levels(row, x, &levels, s, frames));
    counts
}
