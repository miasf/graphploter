//! 同値類 $[a]_R$ と類ごとの塗り分け（`docs/plan-relations.md` の QT0。文書 13）。
//!
//! - 行 `@class(a, ∼)`（latex.ts が `[a]_{\sim}`・`\left[a\right]_{R}` から作る）・定義の行 `C = @class(a, ∼)` は、
//!   集合 $\{b \mid a \sim b\}$（平面なら $\{(u, v) \mid (a_1, a_2) \sim (u, v)\}$）を今の集合の道で描く（[`crate::logic::member`]）
//! - 関係が同値関係か: RL5〜RL6 の判定（[`super::judge::judge`]）で、反射律・対称律・推移律のどれかに ✗（確かな反例）があれば
//!   「同値関係でない」（説明に「R は同値関係でないので、[a] は類ではありません」）。「同値類」と言うのは、同値関係と証明できたときだけ
//!   （[`crate::views::quotient::lawful`]）。反例が見つからないだけ・時間切れは [`Standing`] で分けて、そう書く。
//!   判定は関係ごとに覚えておく（点 a を動かしても判定し直さない）
//! - 実数の台の類の点（情報の行）: ファイバー $F(a)$（[`super::judge::fibre`]）の根と区間を、表示範囲の中で
//! - 塗り分け（D14）: RL6 の核の形 $u$（成分 1 つ）のときだけ。実数の台は横軸の下の帯を $u(x)$ で、平面は平面全体を $u(x, y)$ で塗る。
//!   ∈ℤ の形は周期の色（$u \bmod 1$ の角度 $2\pi u$ を (cos, sin) で渡す。色の両端がつながり、画素の補間で継ぎ目が出ない）

use std::cell::RefCell;

use super::judge::{self, Grade};
use super::{Declared, Relation, Side};
use crate::eval::{Params, Program};
use crate::logic::ClassRel;
use crate::parser::{Chain, Expr, Formula, SetE};
use crate::raster::{Raster, RasterKind};
use num_complex::Complex64 as C;

/// 類の点を情報の行に返す数の上限（文に出すのは画面側で 8 個まで）・区間の数の上限
pub const MAX_POINTS: usize = 64;
/// 描く類の点の数の上限
pub const MAX_DRAWN: usize = 4096;

/// 同値類の行の結果（[`flatten`](ClassInfo::flatten) で画面に渡す）
#[derive(Debug, Clone, PartialEq)]
pub struct ClassInfo {
    /// 1 同値類（証明できた）、2 同値関係でない（反射律・対称律・推移律のどれかに確かな反例がある）、
    /// 3 調べた範囲に反例は無いが証明できていない、4 調べ切れていない（時間切れ・決められない点だけ）
    pub status: u8,
    /// 関係の名前・記号（文に出す）
    pub rel: String,
    /// 点 a（1 成分か 2 成分）
    pub a: Vec<f64>,
    /// 実数の台: 類の点を探した範囲（表示範囲の横）
    pub range: (f64, f64),
    /// 実数の台: 描く範囲の中の類の孤立した点（小さい順）
    pub points: Vec<f64>,
    /// 実数の台: 描く範囲の中の類の区間
    pub intervals: Vec<(f64, f64)>,
    /// 塗り分けに使える核の形 u（左の変数の式）と、∈ℤ の形（周期の色）か。成分 1 つの核の形のときだけ
    pub kernel: Option<(Expr, bool)>,
    /// 核の形の u の変数（関係の左の変数）
    pub vars: Vec<String>,
}

impl ClassInfo {
    /// 画面に渡す数の並び: [状態, 成分の数 k, a × k, 範囲の下, 上, 点の数 n, 点 × n, 区間の数 m, (下, 上) × m, 塗り分け（0 できない・1 値・2 周期）]。
    /// 点・区間は範囲（画面 V の横）の中のもの（点は 64 個まで）
    pub fn flatten(&self) -> Vec<f64> {
        let mut out = vec![self.status as f64, self.a.len() as f64];
        out.extend(&self.a);
        let (lo, hi) = self.range;
        let pts = self.shown_points();
        out.extend([lo, hi, pts.len() as f64]);
        out.extend(&pts);
        let ivs: Vec<(f64, f64)> = self.intervals.iter().map(|&(a, b)| (a.max(lo), b.min(hi))).filter(|(a, b)| a <= b).collect();
        out.push(ivs.len() as f64);
        for (a, b) in &ivs {
            out.extend([*a, *b]);
        }
        out.push(match &self.kernel {
            None => 0.0,
            Some((_, false)) => 1.0,
            Some((_, true)) => 2.0,
        });
        out
    }

    /// 範囲（画面 V の横）の中の類の点（64 個まで）
    pub fn shown_points(&self) -> Vec<f64> {
        self.points.iter().copied().filter(|p| (self.range.0..=self.range.1).contains(p)).take(MAX_POINTS).collect()
    }

    /// 塗り分けができるか（核の形 u が成分 1 つ）
    pub fn paintable(&self) -> bool {
        self.kernel.is_some()
    }
}

thread_local! {
    /// 最後に描いた同値類の行の結果（`lib.rs` の plot が読む。[`crate::expand::install`] で空にする）
    static LAST: RefCell<Option<ClassInfo>> = const { RefCell::new(None) };
    /// 次の plot の頼み（[`set_style`]）: 塗り分けるか・画面 V・画面の大きさ
    static STYLE: std::cell::Cell<Option<Style>> = const { std::cell::Cell::new(None) };
    /// この plot の画面 V（[`set_view`]。無ければ表示の箱）
    static VIEW: std::cell::Cell<Option<[f64; 4]>> = const { std::cell::Cell::new(None) };
    /// 関係の判定の覚え（鍵: 関係・使うパラメータの値・範囲。値: 同値関係でないか・核の形）
    static JUDGED: RefCell<Vec<(String, Standing, Option<Vec<(Expr, bool)>>)>> = const { RefCell::new(Vec::new()) };
}

/// 同値類の行の頼み（`lib.rs` の `class_style`。次の plot だけに効く）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// 類ごとに塗るか
    pub paint: bool,
    /// 画面 V [x0, x1, y0, y1]（類の点を数える範囲・塗る範囲。NaN なら表示の箱）
    pub view: [f64; 4],
    /// 画面の大きさ（CSS の画素。塗り分けの画素の数）
    pub px: (u32, u32),
}

/// 次の plot の頼みを置く
pub fn set_style(s: Option<Style>) {
    STYLE.with(|c| c.set(s));
}

/// 次の plot の頼みを取り出す（plot の最初に呼ぶ）
pub fn take_style() -> Option<Style> {
    STYLE.with(|c| c.take())
}

/// この plot の画面 V を置く（None なら表示の箱）
pub fn set_view(v: Option<[f64; 4]>) {
    VIEW.with(|c| c.set(v.filter(|v| v.iter().all(|x| x.is_finite()) && v[1] > v[0] && v[3] > v[2])));
}

/// この plot の画面 V
pub fn view() -> Option<[f64; 4]> {
    VIEW.with(|c| c.get())
}

/// 判定の覚えの数の上限（古いものから捨てる）
const MAX_JUDGED: usize = 16;

/// 最後の同値類の行の結果を空にする
pub fn clear() {
    LAST.with(|l| *l.borrow_mut() = None);
}

/// 最後の同値類の行の結果（取り出して空にする）
pub fn take() -> Option<ClassInfo> {
    LAST.with(|l| l.borrow_mut().take())
}

/// 最後の同値類の行の結果（空にしない）
pub fn last() -> Option<ClassInfo> {
    LAST.with(|l| l.borrow().clone())
}

/// 行（定義の行 `C = …` なら右辺）が同値類 `@class(a, R)` だけなら、その a と R と、定義の行なら名前
pub fn class_of_line(source: &str) -> Option<(Expr, String, Option<String>)> {
    if !source.contains("@class") {
        return None;
    }
    let names = crate::expand::names();
    let read = |src: &str| match crate::parser::parse_formula(src, &names).ok()? {
        Formula::Set(SetE::Class(a, r)) => Some((*a, r)),
        _ => None,
    };
    if let Some((a, r)) = read(source) {
        return Some((a, r, None));
    }
    let (lhs, rhs) = source.split_once('=')?;
    let name = crate::expand::set_def_name(lhs);
    if !(crate::expand::definable(&name) && !name.is_empty() && name.chars().all(|c| c.is_alphanumeric())) {
        return None;
    }
    read(rhs).map(|(a, r)| (a, r, Some(name)))
}

/// 同値類の下付き R の関係の形（比較 ≤ < ≥ > = は実数の上の関係を作る。≽ だけが ≼ の逆として定義されていれば左右を入れ替える）
pub fn relation_of(rel: &str) -> Result<Relation, String> {
    let lookup = |n: &str| crate::expand::set_def(n);
    match crate::logic::class_relation(rel, &lookup)? {
        ClassRel::Compare(op) => {
            let v = |n: &str| Expr::Var(n.to_string());
            Ok(Relation {
                name: rel.to_string(),
                left: Side { vars: vec!["x".into()], set: None },
                right: Side { vars: vec!["y".into()], set: None },
                cond: Formula::Chain(Chain { exprs: vec![v("x"), v("y")], rels: vec![op], pos: vec![0, 0] }),
                declared: Declared::Set,
            })
        }
        ClassRel::Named(n, swap) => {
            let r = super::of(&n).ok_or_else(|| format!("{rel} は関係として読めません（2 つ組か 4 つ組の集合で定義してください）"))?;
            Ok(if swap { Relation { name: rel.to_string(), left: r.right, right: r.left, ..r } } else { r })
        }
    }
}

/// 点 a の値（成分ごと。定義した点の名前も開く）
fn point_value(a: &Expr, params: &Params) -> Result<Vec<f64>, String> {
    let e = crate::expand::expand(a, params)?;
    let items = match e {
        Expr::Tuple(items) => items,
        e => vec![e],
    };
    items
        .iter()
        .map(|it| {
            let p = Program::compile_with(it, &[], params).map_err(|_| "同値類 [a] の a には、数・パラメータの式か点を書いてください".to_string())?;
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            if o[0].re.is_finite() && o[0].im.abs() <= 1e-9 * (1.0 + o[0].re.abs()) {
                Ok(o[0].re)
            } else {
                Err("同値類 [a] の a の値が実数になりません".to_string())
            }
        })
        .collect()
}

/// 同値関係の法則について分かったこと
#[derive(Debug, Clone, Copy, PartialEq)]
struct Standing {
    /// 反射律に確かな反例がある（$ad=bc\land b,d\ne0$ の $b=0$ の点）。自分と関係のある点の中では、同値類になりうる
    irreflexive: bool,
    /// 対称律か推移律に確かな反例がある
    broken: bool,
    /// 3 つの法則を証明できた
    proved: bool,
    /// 対称律と推移律を証明できた（自分と関係のある点の [a] は同値類）
    partial: bool,
    /// 証明できていない法則を、予定の点の全部で調べ終えて、反例が無かった
    searched: bool,
}

/// 関係が同値関係か（反例・証明・調べた範囲）と、核の形（RL6）。関係・パラメータ・範囲ごとに覚える
fn judged(r: &Relation, params: &Params, view: [f64; 4]) -> (Standing, Option<Vec<(Expr, bool)>>) {
    // 鍵: 関係の形と、名前の定義（中の関係・集合）と、そこに出てくるパラメータの値（点 a だけを動かしても判定し直さない）
    let shape = format!("{r:?}|{:?}|{:?}", crate::expand::set_def(&r.name), crate::expand::names());
    let values: Vec<(&String, &C)> = params.iter().filter(|(n, _)| shape.contains(&format!("Var({n:?})"))).collect();
    let key = format!("{shape}|{values:?}|{view:?}");
    if let Some(hit) = JUDGED.with(|j| j.borrow().iter().find(|(k, _, _)| *k == key).map(|(_, a, b)| (*a, b.clone()))) {
        return hit;
    }
    let report = judge::judge(r, params, view);
    let is = |k: usize, g: Grade| report.verdicts[k].grade == g;
    let both = |g: Grade| is(judge::SYMMETRIC, g) && is(judge::TRANSITIVE, g);
    let mut at = Standing {
        irreflexive: is(judge::REFLEXIVE, Grade::Refuted),
        broken: is(judge::SYMMETRIC, Grade::Refuted) || is(judge::TRANSITIVE, Grade::Refuted),
        proved: is(judge::REFLEXIVE, Grade::Proved) && both(Grade::Proved),
        partial: both(Grade::Proved),
        searched: false,
    };
    // 判定で決まらなければ、3 つの法則の文を式の計算で確かめる（時間切れの判定からは何も言えない）
    if !at.broken && !at.partial || !at.irreflexive && !at.proved && !at.broken {
        let (whole, partial) = crate::views::quotient::lawful(r, params);
        at.broken |= partial == Some(false);
        at.partial |= partial == Some(true);
        at.proved |= whole == Some(true) && !at.irreflexive;
        at.irreflexive |= whole == Some(false) && partial == Some(true);
    }
    let calm = |k: usize| is(k, Grade::NoCounterexample) || is(k, Grade::Proved);
    at.searched = !report.partial() && (calm(judge::REFLEXIVE) || at.irreflexive) && (at.partial || calm(judge::SYMMETRIC) && calm(judge::TRANSITIVE));
    let kernel = judge::prove::prove(r, params).kernel;
    if crate::effort::over() {
        return (at, kernel);
    }
    JUDGED.with(|j| {
        let mut j = j.borrow_mut();
        if j.len() >= MAX_JUDGED {
            j.remove(0);
        }
        j.push((key, at, kernel.clone()));
    });
    (at, kernel)
}

/// 同値類 [a]_R を調べる。`draw` は描く範囲（実数の台の類の点を探す横の範囲）、`view` は画面 V [x0, x1, y0, y1]
/// （判定の範囲・情報の行に出す点の範囲）。結果は [`take`] で読めるように覚える
pub fn analyze(a: &Expr, rel: &str, params: &Params, draw: (f64, f64), view: [f64; 4]) -> Result<ClassInfo, String> {
    let r = relation_of(rel)?;
    // 点 a と関係に出てくるパラメータを「使った」に数える（描く式に残らないので。a を動かしたら計算し直す）
    let text = format!("{a:?}|{r:?}|{:?}", crate::expand::set_def(&r.name));
    let used: Vec<String> = params.keys().filter(|n| text.contains(&format!("Var({n:?})"))).cloned().collect();
    crate::expand::note_params(&used);
    let own = a.clone();
    let a = point_value(a, params)?;
    if a.len() != r.left.vars.len() {
        return Err(format!("同値類 [a]_{rel} の a の成分の数（{}）が、関係 {rel} の点の成分の数（{}）と違います", a.len(), r.left.vars.len()));
    }
    let (known, kernel) = judged(&r, params, view);
    // a が自分自身と関係を持つか。台の点なのに持たなければ、反射律の反例は a そのもの。関係全体の判定は時間で打ち切るので、それを待たずに言える
    let (itself, alone) = match crate::expand::expand(&own, params) {
        Ok(e) => {
            let p = if let Expr::Tuple(v) = e { v } else { vec![e] };
            let known = |f: Formula| settled(&f, params);
            let itself = known(related(&r, &p, &p));
            let within = |set: Option<&SetE>| inside(&p, set).is_none_or(|f| known(f) == Some(true));
            (itself == Some(true), itself == Some(false) && within(r.left.set.as_ref()) && within(r.right.set.as_ref()))
        }
        Err(_) => (false, false),
    };
    let not_equivalence = known.broken || alone || known.irreflexive && !itself;
    let status = match known {
        _ if not_equivalence => 2,
        Standing { proved: true, .. } => 1,
        Standing { partial: true, .. } if itself => 1,
        Standing { searched: true, .. } => 3,
        _ => 4,
    };
    let ok = |p: (f64, f64)| p.0.is_finite() && p.1.is_finite() && p.1 > p.0;
    let range = if ok((view[0], view[1])) { (view[0], view[1]) } else { (-5.0, 5.0) };
    let draw = if ok(draw) { (draw.0.min(range.0), draw.1.max(range.1)) } else { range };
    let (mut points, mut intervals) = (Vec::new(), Vec::new());
    if a.len() == 1 && r.right.vars.len() == 1 {
        if let Ok(ind) = judge::Indicator::of(&r, params) {
            let ind = ind.with_scale(range.1 - range.0);
            let f = judge::fibre(&ind, a[0], draw, false);
            points = f.points.iter().chain(&f.isolated).copied().filter(|p| (draw.0..=draw.1).contains(p)).collect();
            points.sort_by(f64::total_cmp);
            points.dedup_by(|p, q| (*p - *q).abs() <= 1e-12 * (1.0 + p.abs()));
            points.truncate(MAX_DRAWN);
            intervals = f.intervals.iter().map(|&(lo, hi)| (lo.max(draw.0), hi.min(draw.1))).filter(|(lo, hi)| lo <= hi).take(MAX_POINTS).collect();
        }
    }
    // 塗り分けは、核の形が成分 1 つで、同値関係でないと分かっていないときだけ
    let kernel = match kernel {
        Some(mut k) if k.len() == 1 && !not_equivalence => Some(k.remove(0)),
        _ => None,
    };
    let info = ClassInfo { status, rel: super::sign_text(rel), a, range, points, intervals, kernel, vars: r.left.vars.clone() };
    LAST.with(|l| *l.borrow_mut() = Some(info.clone()));
    Ok(info)
}

/// 数の入った文の真偽（厳密値の道と、文を調べる芯）。決められなければ None
pub(crate) fn settled(f: &Formula, params: &Params) -> Option<bool> {
    // ∀・∃ の文は、まず式の計算だけで
    if matches!(f, Formula::Quant { .. }) {
        if let Some(t) = crate::judge::truth(f, params) {
            return Some(t);
        }
    }
    let set = SetE::Builder { point: Expr::Var("#row".into()), cond: Box::new(f.clone()) };
    let eliminate = |_: &Formula| Err(String::new());
    match crate::belongs::judge(&Expr::Num(0.0), &set, params, &eliminate) {
        Some(Ok(crate::belongs::Answer::Yes)) => Some(true),
        Some(Ok(crate::belongs::Answer::No)) => Some(false),
        _ => crate::judge::truth(f, params),
    }
}

/// 台の所属 `p∈A`（台が無ければ None）
pub(crate) fn inside(p: &[Expr], set: Option<&SetE>) -> Option<Formula> {
    let point = if let [e] = p { e.clone() } else { Expr::Tuple(p.to_vec()) };
    Some(Formula::In(point, set?.clone()))
}

/// 文 $p\mathrel Rq$（台の所属も）
pub(crate) fn related(r: &Relation, p: &[Expr], q: &[Expr]) -> Formula {
    let value = |n: &str| {
        let at = |v: &[String], w: &[Expr]| v.iter().position(|x| x == n).map(|k| w[k].clone());
        at(&r.left.vars, p).or_else(|| at(&r.right.vars, q))
    };
    let mut parts = vec![crate::logic::substitute(&r.cond, &value)];
    parts.extend(inside(p, r.left.set.as_ref()));
    parts.extend(inside(q, r.right.set.as_ref()));
    if parts.len() == 1 { parts.remove(0) } else { Formula::And(parts) }
}

/// 行の説明（[`crate::expand::set_kind`]）
pub fn kind_text(info: &ClassInfo) -> String {
    let r = &info.rel;
    let a = if info.a.len() == 1 { fmt(info.a[0]) } else { format!("({})", info.a.iter().map(|v| fmt(*v)).collect::<Vec<_>>().join(", ")) };
    if info.status == 2 {
        format!("{r} は同値関係でないので、[a] は類ではありません（a = {a} と {r} の関係にある点の集合 {{b ∣ a {r} b}} を描きます）")
    } else if info.status > 2 {
        let why = if info.status == 3 { "証明できていません（調べた範囲に反例はありません）" } else { "確かめ切れていません" };
        format!("{r} が同値関係かは{why}。a = {a} と {r} の関係にある点の集合 {{b ∣ a {r} b}} を描きます")
    } else if info.a.len() == 1 {
        format!("同値類 [{a}]（{r} の類。数直線の上の集合）")
    } else {
        format!("同値類 [{a}]（{r} の類。平面の上の集合）")
    }
}

/// 説明の数（有効数字 6 桁ほど。整数はそのまま）
fn fmt(v: f64) -> String {
    if v == v.round() && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let s = format!("{:.6}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.replace('-', "−") }
}

/// 核の形の u の値を点の並びで（点は左の変数の成分ごとの列。テストと塗り分けが同じ道を通る）
pub fn invariant_values(info: &ClassInfo, params: &Params, cols: &[&[f64]]) -> Result<Vec<f64>, String> {
    let Some((u, _)) = &info.kernel else { return Err("核の形ではありません".into()) };
    let names: Vec<&str> = info.vars.iter().map(String::as_str).collect();
    let u = crate::expand::expand(u, params)?;
    let prog = Program::compile_with(&u, &names, params)?;
    let n = cols.first().map_or(0, |c| c.len());
    let mut out = vec![C::new(0.0, 0.0); n];
    prog.eval_batch(cols, &mut out);
    Ok(out.iter().map(|c| if c.im.abs() <= 1e-9 * (1.0 + c.re.abs()) { c.re } else { f64::NAN }).collect())
}

/// 類ごとの塗り分けの画像（種類 [`RasterKind::Quotient`]）。`view` は表示範囲 [x0, x1, y0, y1]、`px` は画面の大きさ（CSS の画素）。
/// 実数の台は横軸の下の帯（高さは表示範囲の縦の 4 %。横軸が見えなければ表示範囲の下の端）、平面は表示範囲の全体。
/// チャンネル: 周期の形は (cos 2πu, sin 2πu)、値の形は (表示範囲の中の u の最小〜最大を 0〜1 にした値, NaN)
pub fn paint(info: &ClassInfo, params: &Params, view: [f64; 4], px: (u32, u32)) -> Option<Raster> {
    let (_, periodic) = info.kernel.as_ref()?;
    let [x0, x1, y0, y1] = view;
    if !(x0.is_finite() && x1 > x0 && y0.is_finite() && y1 > y0) {
        return None;
    }
    let mut r = if info.vars.len() == 1 {
        let band = 0.04 * (y1 - y0);
        let top = if (y0 + band..=y1).contains(&0.0) { 0.0 } else { y0 + band };
        let (w, _) = crate::raster::raster_size([x0, x1, y0, y1], px, false);
        Raster::new(RasterKind::Quotient, [x0, x1, top - band, top], w.max(2) * 2, 1, 2)
    } else {
        let (w, h) = crate::raster::raster_size(view, px, false);
        Raster::new(RasterKind::Quotient, view, w, h, 2)
    };
    let (xs, ys) = r.centers();
    let u = if info.vars.len() == 1 { invariant_values(info, params, &[&xs]) } else { invariant_values(info, params, &[&xs, &ys]) }.ok()?;
    if *periodic {
        for (k, v) in u.iter().enumerate() {
            let t = v - v.floor();
            let (s, c) = (std::f64::consts::TAU * t).sin_cos();
            r.data[2 * k] = if v.is_finite() { c as f32 } else { f32::NAN };
            r.data[2 * k + 1] = if v.is_finite() { s as f32 } else { f32::NAN };
        }
    } else {
        let lo = u.iter().copied().filter(|v| v.is_finite()).fold(f64::INFINITY, f64::min);
        let hi = u.iter().copied().filter(|v| v.is_finite()).fold(f64::NEG_INFINITY, f64::max);
        for (k, v) in u.iter().enumerate() {
            r.data[2 * k] = if v.is_finite() { (if hi > lo { (v - lo) / (hi - lo) } else { 0.5 }) as f32 } else { f32::NAN };
            r.data[2 * k + 1] = f32::NAN;
        }
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_layout() {
        let info = ClassInfo {
            status: 1,
            rel: "∼".into(),
            a: vec![0.3],
            range: (-5.0, 5.0),
            points: vec![-0.7, 0.3],
            intervals: vec![(1.0, 2.0)],
            kernel: Some((Expr::Var("x".into()), true)),
            vars: vec!["x".into()],
        };
        assert_eq!(info.flatten(), vec![1.0, 1.0, 0.3, -5.0, 5.0, 2.0, -0.7, 0.3, 1.0, 1.0, 2.0, 2.0]);
        assert_eq!(fmt(0.3), "0.3");
        assert_eq!(fmt(-1.5), "−1.5");
        assert_eq!(fmt(2.0), "2");
    }

    /// 判定の覚えを、時間切れ（何も分からない）・調べた範囲で反例なしに書き換えると、類と言わずにそう書く。証明できていれば類のまま
    #[test]
    fn a_class_is_claimed_only_with_a_proof() {
        let params = Params::new();
        let space = crate::equation::Space::standard();
        let open = Standing { irreflexive: false, broken: false, proved: false, partial: false, searched: false };
        let rows = [
            ("a+d=b+c", "[(1,0)]", "同値類 [(1, 0)]"),
            ("a^(2)+b^(2)=c^(2)+d^(2)", "[(1,0)]", "同値類 [(1, 0)]"),
            ("ad=bc, b≠0, d≠0", "[(1,2)]", "同値類 [(1, 2)]"),
            ("ad=bc", "[(1,2)]", "類ではありません"),
            ("a<=c", "[(1,2)]", "類ではありません"),
        ];
        for (cond, row, want) in rows {
            let kind = || {
                let mut rows = [row.to_string()];
                let _defs = crate::generic::install(&format!("(a,b)≈(c,d)⇔{cond}"), &mut rows, &params).unwrap();
                crate::views::look(&rows[0], &params, &space, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap().kind
            };
            let set = |s: Standing| JUDGED.with(|j| j.borrow_mut().iter_mut().for_each(|e| e.1 = s));
            JUDGED.with(|j| j.borrow_mut().clear());
            assert!(kind().contains(want), "{cond}: {}", kind());
            set(open);
            let got = kind();
            assert!(got.contains("同値関係かは確かめ切れていません") && !got.starts_with("同値類"), "時間切れ {cond}: {got}");
            set(Standing { searched: true, ..open });
            let got = kind();
            assert!(got.contains("同値関係かは証明できていません（調べた範囲に反例はありません）") && !got.starts_with("同値類"), "反例なし {cond}: {got}");
            set(Standing { proved: true, partial: true, ..open });
            assert!(kind().starts_with("同値類"), "証明 {cond}: {}", kind());
            set(Standing { broken: true, ..open });
            assert!(kind().contains("類ではありません"), "反例 {cond}: {}", kind());
        }
        JUDGED.with(|j| j.borrow_mut().clear());
    }

    /// 関係全体の判定が時間切れで反例を 1 つも見つけなくても、自分自身と関係の無い点 a の [a] を類と言わない
    #[test]
    fn a_point_unrelated_to_itself_has_no_class() {
        let params = Params::new();
        let space = crate::equation::Space::standard();
        for (cond, bad) in [("ad=bc, b≠0, d≠0", true), ("a+d=b+c", false)] {
            let kind = || {
                let mut rows = ["[(1,0)]".to_string()];
                let _defs = crate::generic::install(&format!("(a,b)≈(c,d)⇔{cond}"), &mut rows, &params).unwrap();
                crate::views::look(&rows[0], &params, &space, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap().kind
            };
            assert_eq!(kind().contains("類ではありません"), bad, "{cond}: {}", kind());
            JUDGED.with(|j| {
                assert!(!j.borrow().is_empty());
                j.borrow_mut().iter_mut().for_each(|e| e.1 = Standing { irreflexive: false, broken: false, proved: false, partial: false, searched: false });
            });
            assert_eq!(kind().contains("類ではありません"), bad, "時間切れ {cond}: {}", kind());
        }
    }
}
