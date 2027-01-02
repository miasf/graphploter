//! 条件から入力側の図形を作り、その点・線分・三角形を集合の要素式で写す。

use crate::coords::{evaluate_map, refine_mapped};
use crate::equation::{self, Plot, Space};
use crate::eval::{self, Params, Program, ProgramSet};
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::line_set::{LineSet, Span};
use crate::logic::Op;
use crate::mesh::{self, Domain, Mesh};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};
use crate::{Built, Ctx};
use num_complex::Complex64;

mod bent;
pub(crate) mod complex;
mod combined;
mod discrete;
mod ends;
mod fraction;
mod rational;
mod rims;

pub(crate) use rational::in_union;

pub(crate) use discrete::dots;
pub(crate) use ends::join;

pub struct Image {
    maps: Vec<Program>,
    /// 点の色の値の式（[`set_value_color`] のとき、要素の組の最後の成分。変数は `maps` と同じ）。無ければ空
    color: Vec<Program>,
    parts: Vec<Part>,
    arity: usize,
    inputs: usize,
    uses: Vec<String>,
    /// 1 対 1 のアフィン写像の像（座標そのままの集合を含む）のときの、入力側の所属の式と写像の係数（文書 11 の BD2）。
    /// 境界の線（実線・破線）と白丸・黒丸を入力側で作って写す。折り返す写像では境界の像が像の境界にならないので作らない
    boundary: Option<Box<Boundary>>,
    /// 曲がった写像の像の縁（教材の図 ef2。入力 2 つ・成分 2 つの領域で、`boundary` が無いとき）
    bent: Option<Box<bent::Bent>>,
    /// 入力が 1 つで、条件が「かつ」1 つのときの入力の条件（点の列・曲線の閉包。文書 11 の PT3）
    single: Option<Box<Single>>,
    /// 入力が 1 つのとき、条件を数直線の点と区間として解く式（文書 26 の SN4）
    line: Option<Box<Line>>,
    /// 閉包の行（`@cl(⦃…⦄)`。点の列には集積点を、曲線には開いた端に加わる点・線分を足す。文書 11 の PT3）
    closure: bool,
    /// 曲線の端の ○ を決めるもの（文書 26 の SN11）
    ends: ends::Ends,
    /// どの「かつ」にも等式か整数の条件があり、番号に終わりがある（離れた点だけかもしれない。文書 33 の TI13）
    scattered: bool,
}

/// [`Image::line`]: 変数は座標の 1 つ目で、スライダーは数にしてある
struct Line {
    clauses: Vec<Vec<crate::logic::Lit>>,
    /// 「かつ」ごとの、1 次の条件から決めた範囲
    bounds: Vec<(Option<f64>, Option<f64>)>,
    /// 「かつ」ごとの、1 次の条件だけか（範囲の端がそのまま集合の端）
    linear: Vec<bool>,
    /// 要素の式が 1 つで、入力そのものでない: その式（像の端を [`crate::line_set::image`] で決める）
    map: Option<Expr>,
    var: String,
}

impl Line {
    /// 条件を解いて、点と区間の並びにする。`dom` はk 番目の「かつ」を調べる範囲（None は空）。戻り値の 2 つ目は決められなかった区間
    fn solve(&self, s: &crate::line_set::signs::Solver, dom: &dyn Fn(usize) -> Option<(f64, f64)>, terms: usize) -> (LineSet, Vec<(f64, f64)>) {
        let mut spans = Vec::new();
        let mut unknown = Vec::new();
        for (k, c) in self.clauses.iter().enumerate() {
            let Some(d) = dom(k).filter(|d| d.0 <= d.1) else { continue };
            let (set, more) = crate::line_set::solve_in(s, std::slice::from_ref(c), d, terms);
            spans.extend(set.spans);
            unknown.extend(more);
        }
        let mut set = LineSet::of(spans, &|x| s.tol(x));
        set.complete = unknown.is_empty() && !s.sampled.get();
        (set, unknown)
    }

    /// 要素が数 1 つの集合の、見えている所（`view` は横の表示範囲。少し外まで）
    fn visible(&self, view: (f64, f64), terms: usize) -> LineSet {
        use crate::line_set::image::{image, FAR};
        use crate::line_set::signs::Solver;
        let pad = 0.01 * (view.1 - view.0);
        let (lo, hi) = (view.0 - pad, view.1 + pad);
        let params = Params::new();
        let mut solver = Solver::new(&self.var, &params, hi - lo);
        let Some(f) = &self.map else {
            // 端のちょうど外の点・端も分かるように、範囲の条件の端は少し広く取る。1 次の条件だけなら、端が見えていなくても端まで描く
            let dom = |k: usize| {
                let ((a, b), exact) = (self.bounds[k], self.linear[k]);
                let wide = |v: f64| 1e-3 * (hi - lo).max(v.abs() * 1e-6);
                let (a, b) = (a.map(|v| v - wide(v)), b.map(|v| v + wide(v)));
                Some(if exact { (a.unwrap_or(lo), b.unwrap_or(hi)) } else { (a.map_or(lo, |v| lo.max(v)), b.map_or(hi, |v| hi.min(v))) })
            };
            return self.solve(&solver, &dom, terms).0;
        };
        solver.near = 32.0_f64.max(2.0 * view.0.abs().max(view.1.abs()));
        let wide = |v: f64| 1e-3 * v.abs().max(1.0);
        let dom = |k: usize| {
            let b = self.bounds[k];
            Some((b.0.map_or(-FAR, |v| v - wide(v)).max(-FAR), b.1.map_or(FAR, |v| v + wide(v)).min(FAR)))
        };
        let (t, unknown) = self.solve(&solver, &dom, terms);
        image(&solver, f, &t, &unknown, (lo, hi))
    }
}

/// [`Image::single`]
struct Single {
    /// 条件の原子（左辺, 右辺, 関係）。入力は座標の 1 つ目（整数の条件 sin(π n) = 0 は除く）
    conds: Vec<(Program, Program, Op)>,
    /// 1 次の条件から決めた入力の範囲
    lo: Option<f64>,
    hi: Option<f64>,
    /// 入力が整数（n ∈ ℕ・n ∈ ℤ）で、表示中の座標の名前でない: 点の列（項を添字の順に計算する）
    sequence: bool,
    /// 1 次でない条件（≠・mod(n, 2) = 0 など）がある（項を間引く・曲線の途中が抜ける）
    filtered: bool,
}

impl Single {
    /// 入力の値ごとに、条件が全部成り立つか
    fn holds(&self, ts: &[f64]) -> Vec<bool> {
        let zeros = vec![0.0; ts.len()];
        let mut ok = vec![true; ts.len()];
        let mut a = vec![Complex64::default(); ts.len()];
        let mut b = vec![Complex64::default(); ts.len()];
        for (l, r, op) in &self.conds {
            l.eval_batch(&[ts, &zeros, &zeros], &mut a);
            r.eval_batch(&[ts, &zeros, &zeros], &mut b);
            for ((k, x), y) in ok.iter_mut().zip(&a).zip(&b) {
                let (x, y) = (eval::as_real(*x), eval::as_real(*y));
                let close = (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0);
                *k &= !x.is_nan()
                    && !y.is_nan()
                    && match op {
                        Op::Eq => close,
                        Op::Ne => !close,
                        Op::Lt => x < y,
                        Op::Le => x <= y,
                    };
            }
        }
        ok
    }
}

/// [`Image::boundary`]
struct Boundary {
    /// 入力側の所属の式（`dims` は入力の数 1 か 2）
    scene: crate::boundary::SetScene,
    /// 像の成分ごとの [x, y, z, 1] の係数
    affine: Vec<[f64; 4]>,
    /// 領域と、曲線・点の和か（文書 26 の SN11）: 縁の線と印を使う（曲線と点そのものは、枝の線・点で描いてある）
    mixed: bool,
}

struct Part {
    source: Option<Plot>,
    bounds: [(Option<f64>, Option<f64>); 3],
    /// 入力側の線の区間（[`Image::line`] を解いたもの）
    spans: Vec<Span>,
}

impl Image {
    pub fn label(&self) -> &'static str {
        if self.arity == 1 && crate::views::topology::settled() {
            // 端も、開いているか閉じているかも、式から正確に決まった
            "像集合（数直線）"
        } else if self.arity == 1 {
            "像集合（数直線・近似）"
        } else {
            "像集合（近似）"
        }
    }

    pub fn used_params(&self) -> Vec<String> {
        self.uses.clone()
    }

    /// 要素が有限個かもしれない像か（区間・領域・終わりの無い番号の列でない）
    pub(crate) fn scattered(&self) -> bool {
        self.scattered && !self.closure
    }

    /// 閉包の行にする（文書 11 の PT3）。描けるのは、点の列（`⦃(1/n, 0)∣n∈ℕ⦄`）と、媒介変数 1 つの曲線（`⦃(x, sin(1/x))∣0<x≤1⦄`）だけ
    pub(crate) fn into_closure(mut self) -> Result<Image, String> {
        let ok = self.single.as_ref().is_some_and(|s| s.sequence || (self.inputs == 1 && self.arity >= 2));
        if !ok {
            return Err("像集合の閉包は、点の列（⦃(1/n, 0)∣n∈ℕ⦄）と、媒介変数 1 つの曲線（⦃(x, sin(1/x))∣0<x≤1⦄）だけ描けます".into());
        }
        self.closure = true;
        Ok(self)
    }
}

thread_local! {
    /// 次の [`crate::plot`] だけに効く「像集合の最後の成分を、座標ではなく点の色の値にする」（[`set_value_color`]）
    static VALUE_COLOR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 像集合 {(x, y, z, f) | 条件} の最後の成分 f を、座標ではなく点の色の値にするか（積分の図: 曲面・曲線の上の被積分関数の値の色）。
/// [`crate::plot`] が呼び出しごとに決め、終わったら戻す
pub(crate) fn set_value_color(on: bool) {
    VALUE_COLOR.with(|c| c.set(on));
}

/// 像集合の最後の成分を、点の色の値にする頼みか（[`set_value_color`]）
pub(crate) fn value_color() -> bool {
    VALUE_COLOR.with(|c| c.get())
}

fn constant(p: &Program) -> f64 {
    let mut out = [Complex64::default()];
    p.eval_batch(&[], &mut out);
    eval::as_real(out[0])
}

// 普通の座標名以外は、所属・不等式・等式で明示した名前を入力にできる（[`crate::bound::declared`]）。
pub(super) fn declared_inputs(formula: &Formula, params: &Params, inputs: &mut Vec<String>) {
    let known = |e: &Expr| crate::expand::expand(e, params).is_ok_and(|e| Program::compile_with(&e, &[], params).is_ok());
    crate::bound::declared(formula, &known, inputs);
}

/// $\{d\in\mathbb Z\mid\exists k\in\mathbb Z,\ 7=dk\}$: 要素も ∃ の文字も整数で、条件から全部の範囲が決まるもの（[`discrete`]）。ほかの集合は None
pub(crate) fn whole_numbers(formula: &Formula, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::parser::SetE;
    let mut set = match formula {
        Formula::Set(s) => s.clone(),
        _ => return Ok(None),
    };
    for _ in 0..8 {
        match &set {
            SetE::Named(n) => match crate::expand::set_def(n) {
                Some(s) => set = s,
                None => return Ok(None),
            },
            _ => break,
        }
    }
    let SetE::Builder { point, cond } = &set else { return Ok(None) };
    let names: Vec<&Expr> = match point {
        Expr::Tuple(v) => v.iter().collect(),
        e => vec![e],
    };
    // 要素が ℕ なら、今までの道（要素を並べる道）が全部を見つける
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let signed = |e: &Expr| parts.iter().any(|p| matches!(p, Formula::In(q, SetE::Numbers('ℤ')) if q == e));
    if !names.iter().all(|e| matches!(e, Expr::Var(_))) || !names.iter().any(|e| signed(e)) || !discrete::whole_exists(cond) {
        return Ok(None);
    }
    let items: Vec<Expr> = names.into_iter().cloned().collect();
    if let Some(cond) = discrete::without_trivial(&items, cond, params) {
        return compile(point, &cond, params, space).map(Some);
    }
    Ok(match discrete::find(&items, cond, false, params, space)? {
        discrete::Found::Plot(mut plot) => {
            // 全部の番号を調べたので、要素も全部: 説明は、ほかの有限集合と同じ「有限集合（4 個: −7, −1, 1, 7）」
            if let Some(text) = whole_elements(&set, params).and_then(|v| crate::views::set_size::listed(&v)) {
                crate::expand::set_kind(text);
            }
            ends::join_images(&mut plot, params, space);
            Some(*plot)
        }
        _ => None,
    })
}

/// [`whole_numbers`] の集合の、要素の全部（小さい順）
pub(crate) fn whole_elements(set: &crate::parser::SetE, params: &Params) -> Option<Vec<Vec<f64>>> {
    let crate::parser::SetE::Builder { point, cond } = set else { return None };
    if !discrete::whole_exists(cond) {
        return None;
    }
    let items: Vec<Expr> = match point {
        Expr::Tuple(v) => v.clone(),
        e => vec![e.clone()],
    };
    if !items.iter().all(|e| matches!(e, Expr::Var(_))) {
        return None;
    }
    discrete::all_points(&items, cond, params)
}

/// 条件で書いた集合の、有限個と示せた要素の全部（複素数は (Re, Im)）。無限か、範囲が決まらない・時間で止めたなら None
pub(crate) fn finite_elements(point: &Expr, cond: &Formula, params: &Params) -> Option<Vec<Vec<f64>>> {
    let point = crate::expand::expand(point, params).ok()?;
    let items = match point {
        Expr::Tuple(items) => items,
        e => vec![e],
    };
    match complex::real(&items, cond, params) {
        Some(r) => discrete::listed_points(&r.items, &r.cond, params),
        None => discrete::listed_points(&items, cond, params),
    }
}

pub fn compile(point: &Expr, cond: &Formula, params: &Params, space: &Space) -> Result<Plot, String> {
    // 束縛する名前（条件で範囲を決めていない {(s, t²) ∣ 0 ≤ t ≤ s} の s も）
    let own = crate::bound::names(point, cond, &|n| params.contains_key(n));
    let point = crate::expand::expand(point, params)?;
    let mut items = match point {
        Expr::Tuple(items) => items,
        e => vec![e],
    };
    // 色の値にする最後の成分（座標の数には数えない）
    let color_item = if VALUE_COLOR.with(|c| c.get()) && items.len() >= 2 { items.pop() } else { None };
    // 要素が複素数の式なら (Re, Im) の 2 成分、z ∈ ℂ の入力は実部と虚部の 2 つの入力（文書 26 の SN9）
    let complex = if color_item.is_none() { complex::real(&items, cond, params) } else { None };
    let plane = complex.as_ref().is_some_and(|c| c.plane);
    let opened = complex.map(|c| (items = c.items, c.cond).1);
    let cond = opened.as_ref().unwrap_or(cond);
    if items.len() > space.dims {
        return Err(format!("像集合の要素は {} 成分までです（次元を増やしてください）", space.dims));
    }
    let input_space = Space::standard();
    let coords = input_space.shown();
    let cond = crate::expand::expand_big(cond, params)?;
    // 有理数を動かす像 {(f(t), g(t)) | t ∈ ℚ}（文書 27 の NQ5）
    if color_item.is_none() {
        if let Some(plot) = rational::find(&items, &cond, params, space)? {
            return Ok(plot);
        }
    }
    // 有限集合・有限の整数の範囲の入力は、数え上げるか、組ごとに枝を分ける（文書 26 の SN9）
    let found = if color_item.is_none() { discrete::find(&items, &cond, plane, params, space)? } else { discrete::Found::No };
    if let discrete::Found::Plot(mut plot) = found {
        ends::join_images(&mut plot, params, space);
        return Ok(*plot);
    }
    if plane {
        crate::expand::add_note("要素は複素数: 複素平面の点（横が実部・縦が虚部）");
    }
    let mut clauses = match found {
        discrete::Found::Branches(clauses) => clauses,
        _ => crate::logic::clauses(&cond, &coords, &crate::expand::set_def)?,
    };
    for lit in clauses.iter_mut().flatten() {
        lit.l = crate::expand::expand(&lit.l, params)?;
        lit.r = crate::expand::expand(&lit.r, params)?;
    }
    let mut names = Vec::new();
    for expr in items.iter().chain(color_item.iter()).chain(clauses.iter().flatten().flat_map(|l| [&l.l, &l.r])) {
        expr.collect_vars(&mut names);
    }
    names.retain(|n| !params.contains_key(n));
    let mut declared = Vec::new();
    declared_inputs(&cond, params, &mut declared);
    declared.extend(own);
    if let Some(name) = names.iter().find(|n| {
        equation::coord_index(n).is_none()
            && !equation::is_param_var(n)
            && !space.coord_names.as_ref().is_some_and(|names| names.contains(n))
            && !declared.contains(n)
    }) {
        return Err(format!(
            "変数 '{name}' はここでは使えません（パラメータとして定義するか、条件で入力変数の範囲を指定してください）"
        ));
    }
    if names.len() > coords.len() {
        return Err("像集合の入力変数は 3 つまでです".into());
    }
    let rename = |expr: &Expr| expr.substitute(&|n| names.iter().position(|p| p == n).map(|i| Expr::Var(coords[i].clone())));
    let refs = coords.each_ref().map(String::as_str);
    // 入力変数の付け替え先とスライダー名が衝突しないよう、式中のスライダーを先に別名にする。
    let mut consts = Params::new();
    let mut aliases = Vec::new();
    for (i, (name, value)) in params.iter().enumerate() {
        // 複素数のスライダーの実部・虚部は、実数の値のまま使う（式の全体が実数の計算で済むように）
        if value.im != 0.0 {
            for (part, v) in [("Re", value.re), ("Im", value.im)] {
                let alias = format!(" set image parameter {i} {part}");
                aliases.push((alias.clone(), name.clone()));
                consts.insert(alias, num_complex::Complex64::new(v, 0.0));
            }
        }
        let alias = format!(" set image parameter {i}");
        aliases.push((alias.clone(), name.clone()));
        consts.insert(alias, *value);
    }
    let halves = |expr: &Expr| {
        expr.rewrite(&|e| {
            let Expr::Call(f @ (Func::Re | Func::Im), args) = e else { return None };
            let [Expr::Var(n)] = args.as_slice() else { return None };
            let part = if *f == Func::Re { " Re" } else { " Im" };
            aliases.iter().find(|(alias, name)| name == n && alias.ends_with(part)).map(|(alias, _)| Expr::Var(alias.clone()))
        })
    };
    let prepare = |expr: &Expr| {
        rename(&halves(expr).substitute(&|n| {
            aliases
                .iter()
                .find(|(alias, name)| name == n && !alias.ends_with(" Re") && !alias.ends_with(" Im"))
                .map(|(alias, _)| Expr::Var(alias.clone()))
        }))
    };
    let maps = items
        .iter()
        .map(|e| Program::compile_with(&prepare(e), &refs, &consts))
        .collect::<Result<Vec<_>, _>>()?;
    let color = color_item
        .iter()
        .map(|e| Program::compile_with(&prepare(e), &refs, &consts))
        .collect::<Result<Vec<_>, _>>()?;
    let mut uses = Vec::new();
    let mut record = |n: &str| {
        if let Some((_, name)) = aliases.iter().find(|(alias, _)| alias == n) {
            if !uses.contains(name) {
                uses.push(name.clone());
            }
        }
    };
    maps.iter().chain(&color).flat_map(Program::used_params).for_each(|n| record(n));
    let ends = ends::Ends::new(if color_item.is_none() { ends::parts(&items, &clauses, params) } else { None });
    let boundary = boundary_of(&items, &clauses, names.len(), color_item.is_some(), &prepare, &coords, &consts);
    let bent = if boundary.is_none() && names.len() == 2 && color_item.is_none() {
        let refs = coords.each_ref().map(String::as_str);
        let items: Vec<Expr> = items.iter().map(&prepare).collect();
        let clauses: Vec<Vec<_>> = clauses.iter().map(|c| c.iter().map(|l| crate::logic::Lit { l: prepare(&l.l), op: l.op, r: prepare(&l.r) }).collect()).collect();
        bent::of(&items, &clauses, &|e| Program::compile_with(e, &refs, &consts), &coords)
    } else {
        None
    };
    // 入力が 1 つで条件が「かつ」1 つ: 入力の条件を持っておく（点の列・曲線の閉包。文書 11 の PT3）
    let single = if names.len() == 1 && clauses.len() == 1 && color_item.is_none() {
        let mut conds = Vec::new();
        let mut linear = Vec::new();
        let (mut integer, mut filtered, mut ok) = (false, false, true);
        for lit in &clauses[0] {
            let (l, r) = (prepare(&lit.l), prepare(&lit.r));
            if lit.op == Op::Eq && matches!(r, Expr::Num(v) if v == 0.0) && integer_coord(&l, &coords) == Some(0) {
                integer = true;
                continue;
            }
            match (Program::compile_with(&l, &refs, &consts), Program::compile_with(&r, &refs, &consts)) {
                (Ok(a), Ok(b)) => {
                    a.used_params().iter().chain(b.used_params()).for_each(|n| record(n));
                    let rel = match lit.op {
                        Op::Eq => Some(Rel::Eq),
                        Op::Lt => Some(Rel::Lt),
                        Op::Le => Some(Rel::Le),
                        Op::Ne => None,
                    };
                    match rel {
                        Some(rel) if affine(&l, &coords, &consts).is_some() && affine(&r, &coords, &consts).is_some() => linear.push(chain(l, rel, r)),
                        _ => filtered = true,
                    }
                    conds.push((a, b, lit.op));
                }
                _ => ok = false,
            }
        }
        let (lo, hi) = linear_bounds(&linear, &coords, &consts)[0];
        // 数直線の {x² ∣ x ∈ ℤ} は、座標の名前でも点の列（名前で図を変えない）
        let sequence = integer && (equation::coord_index(&names[0]).is_none() || items.len() == 1);
        (ok && (sequence || !integer)).then(|| Box::new(Single { conds, lo, hi, sequence, filtered }))
    } else {
        None
    };
    let endless = single.as_ref().is_some_and(|s| s.sequence && (s.lo.is_none() || s.hi.is_none()) && !s.filtered);
    let scattered = !endless && clauses.iter().all(|c| c.iter().any(|l| l.op == Op::Eq));
    let line = if names.len() == 1 && color_item.is_none() {
        let sequence = single.as_ref().is_some_and(|s| s.sequence);
        line_of(&items, &names[0], &clauses, sequence, &prepare, &coords, &consts, &mut record)?
    } else {
        None
    };
    let mut parts = Vec::new();
    let mut contradictory = false;
    // 入力 1 つの条件を数直線の上で解いたものは、点・区間を [`build`] で作る
    let clauses = if line.is_some() { Vec::new() } else { clauses };
    // 点の列は、項を添字の順に [`build`] で計算する（枝を作らない）
    let clauses = if single.as_ref().is_some_and(|s| s.sequence) { Vec::new() } else { clauses };
    'clause: for clause in clauses {
        let mut chains = Vec::new();
        let mut excluded = Vec::new();
        // x ∈ ℤ（logic.rs が sin(π x) = 0 に書き直したもの）の x の番号と、元の式
        let mut integers: Vec<(usize, Chain)> = Vec::new();
        for lit in clause {
            let (l, r) = (prepare(&lit.l), prepare(&lit.r));
            if lit.op == Op::Eq && matches!(r, Expr::Num(v) if v == 0.0) {
                if let Some(i) = integer_coord(&l, &coords) {
                    integers.push((i, chain(l.clone(), Rel::Eq, r.clone())));
                    continue;
                }
            }
            let value = |e: &Expr| Program::compile_with(e, &[], &consts);
            let (lc, rc) = (value(&l).ok(), value(&r).ok());
            if let (Some(a), Some(b)) = (&lc, &rc) {
                a.used_params().iter().chain(b.used_params()).for_each(|n| record(n));
                let (a, b) = (constant(a), constant(b));
                let holds = !a.is_nan()
                    && !b.is_nan()
                    && match lit.op {
                        Op::Eq => a == b,
                        Op::Ne => a != b,
                        Op::Lt => a < b,
                        Op::Le => a <= b,
                    };
                if !holds {
                    continue 'clause;
                }
                continue;
            }
            if lit.op == Op::Ne {
                // 分割後の各枝は既存の不等式メッシュで描く。
                excluded.push((l, r));
                continue;
            }
            let rel = match lit.op {
                Op::Eq => Rel::Eq,
                Op::Lt => Rel::Lt,
                _ => Rel::Le,
            };
            chains.push(chain(l, rel, r));
        }
        if names.is_empty() {
            parts.push(Part {
                source: None,
                bounds: [(None, None); 3],
                spans: Vec::new(),
            });
            break;
        }
        if names.len() == 1 {
            chains.push(chain(Expr::Var(coords[1].clone()), Rel::Eq, Expr::Num(0.0)));
        } else if chains.is_empty() && excluded.is_empty() {
            // 全入力空間を描く。既存の領域コンパイラには座標を含む条件を渡す。
            let x = Expr::Var(coords[0].clone());
            chains.push(chain(x.clone(), Rel::Le, x));
        }
        let mut branches = vec![chains];
        if !integers.is_empty() {
            // 整数の座標は、範囲の中の整数 k ごとの x = k の枝にする（#146 #147）。sin(π x) = 0 の曲線の交わりでは、
            // 開区間の端の整数が切り取られず、格子に乗る y = 0 との交点が消えた。範囲が分からなければ、今までの sin(π x) = 0 のまま
            match integer_branches(&branches[0], &integers, &mut excluded, &coords, &consts) {
                Some(b) => branches = b,
                None => branches[0].extend(integers.into_iter().map(|(_, c)| c)),
            }
            if branches.is_empty() {
                continue 'clause;
            }
        }
        let total = excluded.len();
        for (k, (l, r)) in excluded.into_iter().enumerate() {
            if branches.len() * 2 + parts.len() > crate::logic::MAX_CLAUSES {
                // ≠ 1 つごとに枝が 2 倍になる（残りの ≠ の分も入れた目安）
                let about = (branches.len() as u64).saturating_mul(1u64.checked_shl((total - k) as u32).unwrap_or(u64::MAX)).saturating_add(parts.len() as u64);
                return Err(format!("像集合の条件の分岐が多すぎます（約 {about} 個。{} 個まで）", crate::logic::MAX_CLAUSES));
            }
            let mut reverse = branches.clone();
            branches.iter_mut().for_each(|cs| cs.push(chain(l.clone(), Rel::Lt, r.clone())));
            reverse.iter_mut().for_each(|cs| cs.push(chain(r.clone(), Rel::Lt, l.clone())));
            branches.extend(reverse);
        }
        for chains in branches {
            let bounds = linear_bounds(&chains, &coords, &consts);
            // 矛盾する枝 x = 0 ∧ x = 1 には、点が無い
            let Some(source) = equation::unless_contradictory(equation::compile_chains(chains, &consts, &input_space))? else {
                contradictory = true;
                continue;
            };
            for n in source.used_params() {
                record(&n);
            }
            parts.push(Part {
                source: Some(source),
                bounds,
                spans: Vec::new(),
            });
        }
    }
    if contradictory && parts.is_empty() {
        crate::expand::add_note("空集合");
        return Ok(Plot::Multi(Vec::new()));
    }
    let arity = maps.len();
    Ok(Plot::SetImage(Box::new(Image {
        maps,
        color,
        parts,
        arity,
        inputs: names.len(),
        uses,
        boundary,
        bent,
        single,
        line,
        closure: false,
        ends,
        scattered,
    })))
}

/// 入力 1 つの条件を数直線の上で解く形にする（文書 26 の SN4）。None は今までの道:
/// 点の列（要素が入力そのもののときを除く）と、1 次の不等式・≠ だけの条件の曲線（範囲の端がそのまま分かる）
#[allow(clippy::too_many_arguments)]
fn line_of(
    items: &[Expr],
    name: &str,
    clauses: &[Vec<crate::logic::Lit>],
    sequence: bool,
    prepare: &dyn Fn(&Expr) -> Expr,
    coords: &[String; 3],
    consts: &Params,
    record: &mut dyn FnMut(&str),
) -> Result<Option<Box<Line>>, String> {
    let itself = matches!(items, [Expr::Var(v)] if v == name);
    // 複素数のスライダーは、数直線の条件にならない
    if (sequence && !itself) || consts.values().any(|v| v.im != 0.0) {
        return Ok(None);
    }
    let number = |e: &Expr| prepare(e).substitute(&|n| consts.get(n).map(|v| Expr::Num(v.re)));
    let refs = coords.each_ref().map(String::as_str);
    let mut out = Vec::new();
    let mut bounds = Vec::new();
    let mut exact = Vec::new();
    let mut uses = Vec::new();
    for c in clauses {
        let mut linear = Vec::new();
        let mut all = true;
        for l in c {
            for e in [&l.l, &l.r] {
                uses.extend(Program::compile_with(&prepare(e), &refs, consts)?.used_params().iter().cloned());
            }
            let (a, b) = (number(&l.l), number(&l.r));
            let one = affine(&a, coords, consts).is_some() && affine(&b, coords, consts).is_some();
            all &= one;
            if one && l.op != Op::Ne {
                let rel = if l.op == Op::Eq { Rel::Eq } else if l.op == Op::Lt { Rel::Lt } else { Rel::Le };
                linear.push(chain(a, rel, b));
            }
        }
        out.push(c.iter().map(|l| crate::logic::Lit { l: number(&l.l), op: l.op, r: number(&l.r) }).collect());
        bounds.push(linear_bounds(&linear, coords, consts)[0]);
        exact.push(all);
    }
    let count = |op: Op| clauses.iter().map(|c| c.iter().filter(|l| l.op == op).count()).max().unwrap_or(0);
    if items.len() > 1 && exact.iter().all(|&e| e) && count(Op::Eq) == 0 && count(Op::Ne) <= 3 {
        return Ok(None);
    }
    uses.iter().for_each(|n| record(n));
    let map = (items.len() == 1 && !itself).then(|| number(&items[0]));
    Ok(Some(Box::new(Line { clauses: out, bounds, linear: exact, map, var: coords[0].clone() })))
}

/// 1 対 1 のアフィン写像の像なら、入力側の所属の式（[`Image::boundary`]）。等式を含む条件（曲線・点）は、
/// 領域との和のときだけ作る（文書 26 の SN11）
fn boundary_of(
    items: &[Expr],
    clauses: &[Vec<crate::logic::Lit>],
    inputs: usize,
    colored: bool,
    prepare: &dyn Fn(&Expr) -> Expr,
    coords: &[String; 3],
    consts: &Params,
) -> Option<Box<Boundary>> {
    if colored || !(1..=2).contains(&inputs) || items.len() != inputs {
        return None;
    }
    let curves = clauses.iter().filter(|c| c.iter().any(|l| l.op == Op::Eq)).count();
    let mixed = curves > 0;
    if curves == clauses.len() && mixed {
        return None;
    }
    let affine: Vec<[f64; 4]> = items.iter().map(|e| affine(&prepare(e), coords, consts)).collect::<Option<_>>()?;
    let det = if inputs == 1 { affine[0][0] } else { affine[0][0] * affine[1][1] - affine[0][1] * affine[1][0] };
    if !(det.abs() > 1e-12 && det.is_finite()) || affine.iter().any(|a| a[2] != 0.0) {
        return None;
    }
    let refs = coords.each_ref().map(String::as_str);
    // 線の候補（等式の零点の線）では描けない、整数の点・面積のある等式は、縁の所属に入れない（○ は、和の全体で調べ直す）
    let wide = |l: &crate::logic::Lit| {
        let g = Expr::Bin(BinOp::Sub, Box::new(prepare(&l.l)), Box::new(prepare(&l.r)));
        l.op == Op::Eq && (ends::is_integer(l) || Program::compile_with(&g, &refs, consts).map_or(true, |g| ends::has_area(&g)))
    };
    let prepared: Vec<Vec<crate::logic::Lit>> = clauses
        .iter()
        .filter(|c| !mixed || !c.iter().any(wide))
        .map(|c| c.iter().map(|l| crate::logic::Lit { l: prepare(&l.l), op: l.op, r: prepare(&l.r) }).collect())
        .collect();
    let scene = crate::boundary::SetScene::from_lits(&prepared, inputs, &|e: &Expr| Program::compile_with(e, &refs, consts)).ok()?;
    Some(Box::new(Boundary { scene, affine, mixed }))
}

/// 曲がった写像の像の縁の線と印（[`bent`]）。戻り値は [`boundary_lines`] と同じ
#[allow(clippy::type_complexity)]
fn bent_lines(image: &Image, ctx: &Ctx) -> Option<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)> {
    let b = image.bent.as_deref()?;
    // 全部の枝の元の箱を合わせたもの
    let boxes: Vec<Domain> = image.parts.iter().filter_map(|p| source_domain(&p.bounds, ctx.dom)).collect();
    let mut dom = *boxes.first()?;
    for d in &boxes {
        for a in 0..2 {
            dom.lo[a] = dom.lo[a].min(d.lo[a]);
            dom.hi[a] = dom.hi[a].max(d.hi[a]);
        }
    }
    let e = bent::edges(b, dom, [ctx.dom.lo[0], ctx.dom.hi[0], ctx.dom.lo[1], ctx.dom.hi[1]], ctx.implicit_resolution, ctx.refine)?;
    let put = |v: &[f64]| project(v, 2, ctx);
    Some((put(&e.solid), put(&e.dashed), put(&e.holes), put(&e.marks)))
}

/// 入力側の境界の線・印を作って写す（[`Image::boundary`]）。戻り値は (実線, 破線, 白丸, 黒丸)（表示の座標）。
/// 曲線の混ざるとき（[`Boundary::mixed`]）の白丸は、`candidates` に像の成分のまま入れる（和の全体で調べ直す）
#[allow(clippy::type_complexity)]
fn boundary_lines(bd: &Boundary, set: &ProgramSet, arity: usize, ctx: &Ctx, candidates: &mut Vec<f64>) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) {
    let a = &bd.affine;
    let map = |pts: &[f32]| -> Vec<f32> { project(&evaluate_map(set, pts), arity, ctx) };
    // 表示範囲の、入力側の範囲（アフィン写像の逆で角を戻した箱）
    let (lo, hi) = (ctx.dom.lo, ctx.dom.hi);
    let corners: Vec<[f64; 2]> = if arity == 1 {
        vec![[(lo[0] - a[0][3]) / a[0][0], 0.0], [(hi[0] - a[0][3]) / a[0][0], 0.0]]
    } else {
        let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
        [[lo[0], lo[1]], [hi[0], lo[1]], [lo[0], hi[1]], [hi[0], hi[1]]]
            .iter()
            .map(|q| {
                let (u, v) = (q[0] - a[0][3], q[1] - a[1][3]);
                [(a[1][1] * u - a[0][1] * v) / det, (a[0][0] * v - a[1][0] * u) / det]
            })
            .collect()
    };
    let mut dom = ctx.dom;
    for c in 0..arity {
        dom.lo[c] = corners.iter().map(|p| p[c]).fold(f64::INFINITY, f64::min);
        dom.hi[c] = corners.iter().map(|p| p[c]).fold(f64::NEG_INFINITY, f64::max);
    }
    let mut scene = bd.scene.clone();
    scene.set_view(&dom);
    if arity == 2 {
        let res = (ctx.implicit_resolution * 4).clamp(8, 1200);
        let mut o = crate::boundary::outline_2d(&scene, dom, res);
        if bd.mixed {
            candidates.extend(evaluate_map(set, &std::mem::take(&mut o.holes)));
            crate::split_thin_parts(&scene, &mut o, dom, res);
        }
        return (map(&o.solid), map(&o.dashed), map(&o.holes), map(&o.marks));
    }
    // 数直線: 原子の符号・定義されるかが変わる所（4096 等分と二分法 64 回。いちばん短い小数に寄せる）で、中心と両隣の所属を見る
    let n = 4096;
    let (x0, x1) = (dom.lo[0], dom.hi[0]);
    let xs: Vec<[f64; 3]> = (0..=n).map(|i| [x0 + (x1 - x0) * i as f64 / n as f64, 0.0, 0.0]).collect();
    let class = |v: f64| if !v.is_finite() { 3u8 } else if v < 0.0 { 0 } else if v == 0.0 { 1 } else { 2 };
    let mut points: Vec<f64> = Vec::new();
    for k in 0..scene.atoms.len() {
        let v = crate::boundary::atom_values_at(&scene, k, &xs);
        for i in 0..n {
            if class(v[i]) == 1 {
                points.push(xs[i][0]);
            }
            if class(v[i]) == class(v[i + 1]) || class(v[i]) == 1 || class(v[i + 1]) == 1 {
                continue;
            }
            let (mut l, mut r) = (xs[i][0], xs[i + 1][0]);
            let left = class(v[i]);
            for _ in 0..64 {
                let m = 0.5 * (l + r);
                if class(crate::boundary::atom_values_at(&scene, k, &[[m, 0.0, 0.0]])[0]) == left {
                    l = m;
                } else {
                    r = m;
                }
            }
            points.push(crate::boundary::shortest(l, r));
        }
    }
    points.sort_by(f64::total_cmp);
    points.dedup_by(|p, q| (*p - *q).abs() <= 1e-9 * scene.size);
    let delta = 1e-4 * scene.size;
    let (mut holes, mut marks) = (Vec::new(), Vec::new());
    for x in points {
        let p = [x, 0.0, 0.0];
        let pt = scene.point_type_at(p, &scene.atoms_zero_at(p), &[], &[], delta);
        // まわりの 16 方向は、偶数番目が +δ、奇数番目が −δ
        let (right, left) = (pt.ring[0], pt.ring[1]);
        let at = crate::origin::p32([x, 0.0, 0.0]);
        if !pt.center && (left || right) {
            holes.extend_from_slice(&at);
        } else if pt.center && !left && !right {
            marks.extend_from_slice(&at);
        }
    }
    (Vec::new(), Vec::new(), map(&holes), map(&marks))
}

/// sin(π x)（x ∈ ℤ を書き直した式の左辺）の x が座標なら、その番号
fn integer_coord(e: &Expr, coords: &[String; 3]) -> Option<usize> {
    use crate::functions::Func;
    use crate::parser::Constant;
    let Expr::Call(Func::Sin, args) = e else { return None };
    let [Expr::Bin(BinOp::Mul, a, b)] = args.as_slice() else { return None };
    let v = match (&**a, &**b) {
        (Expr::Const(Constant::Pi), Expr::Var(v)) | (Expr::Var(v), Expr::Const(Constant::Pi)) => v,
        _ => return None,
    };
    coords.iter().position(|c| c == v)
}

/// 整数の座標ごとに、範囲（ほかの 1 次の条件）の中の整数 k の枝 {x = k, 残りの条件に x = k を入れたもの} を作る。
/// 数だけになった条件はその場で確かめる（−3 < x の x = −3 は捨てる）。範囲が分からない・枝が 2,000 を超えるなら None。
/// `excluded`（左 ≠ 右）のうち整数の座標だけのものも、ここで確かめて取り除く（枝を < と > に分けると、x = 1 と x ≠ 1 の枝が残った）
fn integer_branches(
    chains: &[Chain],
    integers: &[(usize, Chain)],
    excluded: &mut Vec<(Expr, Expr)>,
    coords: &[String; 3],
    consts: &Params,
) -> Option<Vec<Vec<Chain>>> {
    const MAX_BRANCHES: usize = 2000;
    let whole: Vec<&String> = integers.iter().map(|(i, _)| &coords[*i]).collect();
    let known = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().all(|n| whole.contains(&n) || consts.contains_key(n))
    };
    let (points, rest): (Vec<_>, Vec<_>) = std::mem::take(excluded).into_iter().partition(|(l, r)| known(l) && known(r));
    let mut branches = vec![chains.to_vec()];
    let mut done: Vec<usize> = Vec::new();
    for &(i, _) in integers {
        if done.contains(&i) {
            continue;
        }
        done.push(i);
        let mut next = Vec::new();
        for chains in &branches {
            let (Some(lo), Some(hi)) = linear_bounds(chains, coords, consts)[i] else { return None };
            let (from, to) = ((lo - 1e-9 * lo.abs().max(1.0)).ceil(), (hi + 1e-9 * hi.abs().max(1.0)).floor());
            if to - from + 1.0 > MAX_BRANCHES as f64 {
                return None;
            }
            let mut k = from;
            'k: while k <= to {
                let put = |e: &Expr| e.substitute(&|n| (n == coords[i]).then_some(Expr::Num(k)));
                let mut out = vec![chain(Expr::Var(coords[i].clone()), Rel::Eq, Expr::Num(k))];
                for c in chains {
                    let (l, r) = (put(&c.exprs[0]), put(&c.exprs[1]));
                    let value = |e: &Expr| Program::compile_with(e, &[], consts).ok().map(|p| constant(&p));
                    match (value(&l), value(&r)) {
                        (Some(a), Some(b)) => {
                            let holds = match c.rels[0] {
                                Rel::Eq => a == b,
                                Rel::Lt => a < b,
                                _ => a <= b,
                            };
                            if !holds {
                                k += 1.0;
                                continue 'k;
                            }
                        }
                        _ => out.push(chain(l, c.rels[0], r)),
                    }
                }
                next.push(out);
                if next.len() > MAX_BRANCHES {
                    return None;
                }
                k += 1.0;
            }
        }
        branches = next;
    }
    *excluded = rest;
    branches.retain(|chains| {
        // 枝の x = k（整数の座標ごとに 1 つある）
        let at = |n: &str| {
            chains.iter().find_map(|c| match (c.exprs.as_slice(), c.rels.as_slice()) {
                ([Expr::Var(v), Expr::Num(k)], [Rel::Eq]) if v == n && whole.contains(&v) => Some(Expr::Num(*k)),
                _ => None,
            })
        };
        let value = |e: &Expr| Program::compile_with(&e.substitute(&at), &[], consts).ok().map(|p| constant(&p));
        points.iter().all(|(l, r)| matches!((value(l), value(r)), (Some(a), Some(b)) if a != b && !a.is_nan() && !b.is_nan()))
    });
    Some(branches)
}

// [x, y, z, 1] の係数。疎な単項の展開をせず、一次であることを式の構造から確かめる。
fn affine(e: &Expr, coords: &[String; 3], params: &Params) -> Option<[f64; 4]> {
    let value = |e| {
        Program::compile_with(e, &[], params)
            .ok()
            .map(|p| constant(&p))
            .filter(|v| v.is_finite())
    };
    let coefs = |e| affine(e, coords, params);
    Some(match e {
        Expr::Var(name) if coords.contains(name) => [
            f64::from(name == &coords[0]),
            f64::from(name == &coords[1]),
            f64::from(name == &coords[2]),
            0.0,
        ],
        Expr::Neg(inner) => coefs(inner)?.map(|v| -v),
        Expr::Bin(BinOp::Add | BinOp::Sub, l, r) => {
            let a = coefs(l)?;
            let b = coefs(r)?;
            let sign = if matches!(e, Expr::Bin(BinOp::Add, ..)) { 1.0 } else { -1.0 };
            [0, 1, 2, 3].map(|i| a[i] + sign * b[i])
        }
        Expr::Bin(BinOp::Mul, l, r) => {
            if let Some(k) = value(l) {
                coefs(r)?.map(|v| k * v)
            } else {
                let k = value(r)?;
                coefs(l)?.map(|v| k * v)
            }
        }
        Expr::Bin(BinOp::Div, l, r) => {
            let k = value(r).filter(|&k| k != 0.0)?;
            coefs(l)?.map(|v| v / k)
        }
        _ => [0.0, 0.0, 0.0, value(e)?],
    })
}

type Bounds = [(Option<f64>, Option<f64>); 3];

// u ≤ v, v ≤ 50 などでは、v の上限を u の探索範囲にも反映する。
fn linear_bounds(chains: &[Chain], coords: &[String; 3], params: &Params) -> Bounds {
    let mut rows = Vec::new();
    for chain in chains {
        let [l, r] = chain.exprs.as_slice() else { continue };
        if let (Some(l), Some(r)) = (affine(l, coords, params), affine(r, coords, params)) {
            let row = [0, 1, 2, 3].map(|i| l[i] - r[i]);
            if row.iter().all(|v| v.is_finite()) {
                rows.push(row);
                if chain.rels == [Rel::Eq] {
                    rows.push(row.map(|v| -v));
                }
            }
        }
    }
    let mut bounds: Bounds = [(None, None); 3];
    for _ in 0..6 {
        let previous = bounds;
        for row in &rows {
            for axis in (0..3).filter(|&i| row[i] != 0.0) {
                let rest = (0..3).filter(|&i| i != axis && row[i] != 0.0).try_fold(row[3], |sum, i| {
                    let (lo, hi) = bounds[i];
                    let end = if row[i] > 0.0 { lo } else { hi };
                    end.map(|v| sum + row[i] * v)
                });
                if let Some(end) = rest.map(|v| -v / row[axis]) {
                    if row[axis] > 0.0 {
                        bound(&mut bounds[axis].1, end, f64::min);
                    } else {
                        bound(&mut bounds[axis].0, end, f64::max);
                    }
                }
            }
        }
        if bounds == previous {
            break;
        }
    }
    bounds
}

fn bound(end: &mut Option<f64>, value: f64, combine: fn(f64, f64) -> f64) {
    if value.is_finite() {
        *end = Some(end.map_or(value, |old| combine(old, value)));
    }
}

fn chain(l: Expr, rel: Rel, r: Expr) -> Chain {
    Chain {
        exprs: vec![l, r],
        rels: vec![rel],
        pos: vec![0; 2],
    }
}

fn source_domain(bounds: &[(Option<f64>, Option<f64>); 3], view: Domain) -> Option<Domain> {
    let mut domain = view;
    for (axis, &(lo, hi)) in bounds.iter().enumerate() {
        let radius = view.lo[axis].abs().max(view.hi[axis].abs()).max(4.0);
        let (lo, hi) = match (lo, hi) {
            (Some(a), Some(b)) if a > b => return None,
            (Some(a), Some(b)) => (a, b),
            (Some(a), None) => (a, radius.max(a + radius)),
            (None, Some(b)) => ((-radius).min(b - radius), b),
            (None, None) => (-radius, radius),
        };
        let pad = (hi - lo).max(radius * 1e-3) * 0.02;
        domain.lo[axis] = lo - pad;
        domain.hi[axis] = hi + pad;
    }
    Some(domain)
}

/// 入力の区間の点の列（陰関数の細かさで等分。曲がる所は [`refine_mapped`] が足す）。点は同じ点 2 つ
fn line_mesh(spans: &[Span], n: usize) -> Mesh {
    let mut positions = Vec::new();
    let mut put = |x: f64| positions.extend_from_slice(&crate::origin::p32([x, 0.0, 0.0]));
    for s in spans {
        let n = if s.is_point() { 1 } else { n.max(8) };
        (0..=n).for_each(|k| put(if k == n { s.hi } else { s.lo + (s.hi - s.lo) * k as f64 / n as f64 }));
        put(f64::NAN);
    }
    Mesh { positions, ..Default::default() }
}

/// 表示範囲の対角線（像の成分の数の次元で）
fn diagonal(arity: usize, ctx: &Ctx) -> f64 {
    (0..arity.min(3)).map(|a| (ctx.dom.hi[a] - ctx.dom.lo[a]).powi(2)).sum::<f64>().sqrt()
}

/// 入力 t の並びでの像の点（成分の数より後ろは 0。定義されない・条件を満たさない所は NaN）
fn image_points(set: &ProgramSet, arity: usize, ts: &[f64], single: Option<&Single>) -> Vec<[f64; 3]> {
    let zeros = vec![0.0; ts.len()];
    let mut v = Vec::new();
    set.eval_points(&[ts, &zeros, &zeros], ts.len(), &mut v);
    let ok = single.map(|s| s.holds(ts));
    v.chunks_exact(arity)
        .enumerate()
        .map(|(i, p)| {
            let mut q = [0.0; 3];
            q[..arity].copy_from_slice(p);
            if ok.as_ref().is_some_and(|ok| !ok[i]) || p.iter().any(|v| !v.is_finite()) {
                [f64::NAN; 3]
            } else {
                q
            }
        })
        .collect()
}

/// 点の列（[`Single::sequence`]）の点と、集積点・孤立点（文書 11 の PT3）。
/// 項は、条件の 1 次の範囲の中で、上の端（ℤ で両方の端が無ければ 0 のまわり）が無ければ `ctx.set_terms` 個（既定 2,000）
fn build_sequence(image: &Image, s: &Single, ctx: &Ctx) -> Result<Built, String> {
    use crate::boundary::accumulation::{sequence_tail, Tail};
    let set = ProgramSet::new(&image.maps);
    let arity = image.arity;
    let n_max = ctx.set_terms.clamp(10, 100_000) as f64;
    let lo = s.lo.map(|v| (v - 1e-9 * v.abs().max(1.0)).ceil());
    let hi = s.hi.map(|v| (v + 1e-9 * v.abs().max(1.0)).floor());
    // (最初の添字, 最後の添字, 向きごとの後ろの項の (始め, 向き))
    let (first, last, tails, capped): (f64, f64, Vec<(f64, f64)>, bool) = match (lo, hi) {
        (Some(a), Some(b)) => (a, b.min(a + n_max - 1.0), Vec::new(), b - a + 1.0 > n_max),
        (Some(a), None) => (a, a + n_max - 1.0, vec![(a, 1.0)], false),
        (None, Some(b)) => (b - n_max + 1.0, b, vec![(b, -1.0)], false),
        (None, None) => {
            let h = (n_max / 2.0).floor();
            (-h, h, vec![(0.0, 1.0), (0.0, -1.0)], false)
        }
    };
    let ns: Vec<f64> = if last >= first { (0..=(last - first) as usize).map(|k| first + k as f64).collect() } else { Vec::new() };
    let pts = image_points(&set, arity, &ns, Some(s));
    let finite = |p: &[f64; 3]| p[0].is_finite();
    let mut values: Vec<f64> = Vec::with_capacity(ns.len() * arity * 3);
    for p in pts.iter().filter(|p| finite(p)) {
        values.extend_from_slice(&p[..arity]);
        values.extend_from_slice(&p[..arity]);
        values.extend(std::iter::repeat_n(f64::NAN, arity));
    }
    let count = pts.iter().filter(|p| finite(p)).count();
    let diag = diagonal(arity, ctx);
    let cell = 1e-3 * diag;
    // 集積点（向きごと）
    let map = |ts: &[f64]| image_points(&set, arity, ts, None);
    let mut found: Vec<[f64; 3]> = Vec::new();
    let (mut unknown, mut escapes, mut repeats) = (false, 0usize, 0usize);
    for &(start, dir) in &tails {
        // この向きの項（添字の向きに並べる）
        let mut tail: Vec<(f64, [f64; 3])> = ns.iter().copied().zip(pts.iter().copied()).filter(|(n, p)| (n - start) * dir >= 0.0 && finite(p)).collect();
        if dir < 0.0 {
            tail.reverse();
        }
        let k = tail.len();
        let a: Vec<[f64; 3]> = tail[k / 4..k / 2].iter().map(|t| t.1).collect();
        let b: Vec<[f64; 3]> = tail[k / 2..].iter().map(|t| t.1).collect();
        // 条件で間引いた列は、後ろの項が全部残るときだけ極限を使う
        let limits = !s.filtered || {
            let back: Vec<f64> = (0..4096).map(|m| start + dir * f64::from(m)).collect();
            s.holds(&back).iter().skip(k / 4).all(|&ok| ok)
        };
        match sequence_tail(&map, arity, start, dir, limits, &a, &b, cell) {
            Tail::Found(p) => found.extend(p),
            Tail::Partial(p) => {
                found.extend(p);
                unknown = true;
            }
            Tail::Escapes => escapes += 1,
            Tail::Repeats => repeats += 1,
            Tail::Unknown => unknown = true,
        }
    }
    // 両方の向きで同じ点はまとめる。0 にとても近い成分（対角線の 10⁻⁹ 倍以下。外挿の丸め）は 0 にする
    let mut points: Vec<[f64; 3]> = Vec::new();
    for p in found.into_iter().map(|p| snap_zero(p, diag)) {
        if !points.iter().any(|q| (0..arity).map(|c| (p[c] - q[c]).powi(2)).sum::<f64>().sqrt() <= cell) {
            points.push(p);
        }
    }
    let status = if tails.is_empty() {
        0.0
    } else if unknown {
        if points.is_empty() { 4.0 } else { 5.0 }
    } else if !points.is_empty() {
        1.0
    } else if escapes == tails.len() {
        2.0
    } else if repeats == tails.len() {
        3.0
    } else {
        6.0
    };
    // 集積点が集合に入るか: 描いた項のどれかと（対角線の 10⁻⁹ 倍で）同じ点
    let member: Vec<bool> = points
        .iter()
        .map(|q| pts.iter().filter(|p| finite(p)).any(|p| (0..arity).map(|c| (p[c] - q[c]).powi(2)).sum::<f64>().sqrt() <= 1e-9 * diag))
        .collect();
    let mut info = vec![if image.closure { 2.0 } else { 1.0 }, status, count as f64, f64::from(u8::from(capped)), arity as f64, points.len() as f64];
    for (p, &m) in points.iter().zip(&member) {
        info.extend_from_slice(p);
        info.push(f64::from(u8::from(m)));
    }
    let flat_points = |sel: &dyn Fn(bool) -> bool| -> Vec<f32> {
        let v: Vec<f64> = points.iter().zip(&member).filter(|(_, &m)| sel(m)).flat_map(|(p, _)| p[..arity].to_vec()).collect();
        project(&v, arity, ctx)
    };
    // 閉包の行は集積点を塗った丸で足す。集合の行は、集合に入らない集積点を白丸で（入る点は、2D では画面が二重の丸にし、3D では塗った丸）
    let (holes, marks) = if image.closure {
        (Vec::new(), flat_points(&|_| true))
    } else {
        (flat_points(&|m| !m), if ctx.flat { Vec::new() } else { flat_points(&|m| m) })
    };
    let mut inner = Mesh { positions: project(&values, arity, ctx), ..Default::default() };
    if ctx.flat {
        inner = crate::flat_finish(inner, true, false, ctx.flat_pos());
    }
    let kind = match (image.closure, arity) {
        (true, _) => "点の列の閉包",
        (false, 1) => "点の列の像集合（数直線）",
        _ => "点の列の像集合",
    };
    Ok(Built {
        inner,
        curve: true,
        kind: kind.into(),
        holes,
        marks: (marks.clone(), marks),
        set_accumulation: info,
        ..Default::default()
    })
}

/// 0 にとても近い成分（`diag` の 10⁻⁹ 倍以下）を 0 にする（極限の外挿・端に近い標本の丸め。文の「(0, 0)」）
fn snap_zero(p: [f64; 3], diag: f64) -> [f64; 3] {
    p.map(|v| if v.abs() <= 1e-9 * diag { 0.0 } else { v })
}

/// 推定の誤差（`tol`）より細かい桁を丸める（-1 ± 10⁻⁶ のような推定を、−1 と出す。推定は tol ほどの精度しかない）
fn round_to_tol(p: [f64; 3], tol: f64) -> [f64; 3] {
    let step = 10f64.powf(tol.log10().floor());
    p.map(|v| if v.is_finite() && step > 0.0 { (v / step).round() * step + 0.0 } else { v })
}

/// 媒介変数 1 つの曲線の閉包に加わる点・線分（文書 11 の PT3 の 4）。戻り値は (足す線分の折れ線, 足す点, 説明の並び)
fn curve_closure(image: &Image, s: &Single, set: &ProgramSet, ctx: &Ctx) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    use crate::boundary::accumulation::{curve_end, EndLimit};
    let arity = image.arity;
    let diag = diagonal(arity, ctx);
    let tol = 1e-4 * diag;
    let map = |ts: &[f64]| image_points(set, arity, ts, Some(s));
    let continuous = |lo: f64, hi: f64| {
        let boxes = [Interval::new(lo, hi), Interval::new(0.0, 0.0), Interval::new(0.0, 0.0)];
        image.maps.iter().all(|p| p.supports_interval() && p.eval_interval_dec(&boxes).dec >= Dec::Dac)
    };
    let (mut segments, mut dots) = (Vec::new(), Vec::new());
    // [種類 (1 点 / 2 線分 / 3 求められない / 4 遠くへ行く / 5 途中が求められない), 点 1, 点 2]
    let mut ends: Vec<[f64; 7]> = Vec::new();
    let unknown = [3.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN];
    // 条件が 1 次でない（≠ で抜いた点・途中の抜け）: どこに何が加わるかは求められない
    if s.filtered {
        ends.push([5.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]);
    }
    let (lo, hi) = (s.lo.unwrap_or(f64::NEG_INFINITY), s.hi.unwrap_or(f64::INFINITY));
    // 端ごと: (端, もう一方の端)。端が集合に入り、そこで式が定義されるなら、何も足さない
    let mut inner = [lo, hi];
    for (k, (end, other)) in [(lo, hi), (hi, lo)].into_iter().enumerate() {
        if end.is_finite() && map(&[end])[0][0].is_finite() {
            continue;
        }
        // 途中の連続性を見る区間は、端の判定に使った区間の外側から
        if end.is_finite() {
            let span = if other.is_finite() { (other - end).abs().min(1.0) } else { 1.0 };
            inner[k] = end + (other - end).signum() * span * 0.5_f64.powi(41);
        } else {
            inner[k] = if end > 0.0 { f64::MAX } else { f64::MIN };
        }
        match curve_end(&map, arity, end, other, &continuous, tol) {
            EndLimit::Point(p) => {
                let p = round_to_tol(snap_zero(p, diag), tol);
                dots.extend_from_slice(&p[..arity]);
                ends.push([1.0, p[0], p[1], p[2], f64::NAN, f64::NAN, f64::NAN]);
            }
            EndLimit::Segment(p, q) => {
                let (p, q) = (round_to_tol(snap_zero(p, diag), tol), round_to_tol(snap_zero(q, diag), tol));
                segments.extend_from_slice(&p[..arity]);
                segments.extend_from_slice(&q[..arity]);
                segments.extend(std::iter::repeat_n(f64::NAN, arity));
                ends.push([2.0, p[0], p[1], p[2], q[0], q[1], q[2]]);
            }
            EndLimit::Escapes => ends.push([4.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
            EndLimit::Unknown => ends.push(unknown),
        }
    }
    // 途中で式が連続と言えない（定義されない点がある）: そこに加わるものは求められない
    if !s.filtered && inner[0] < inner[1] && !continuous(inner[0], inner[1]) {
        ends.push([5.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]);
    }
    let mut info = vec![3.0, 0.0, 0.0, 0.0, arity as f64, ends.len() as f64];
    for e in &ends {
        info.extend_from_slice(e);
    }
    (segments, dots, info)
}

pub(super) fn build(image: &Image, ctx: &Ctx) -> Result<Built, String> {
    // 元の集合（入力側）は媒介変数の空間で作る: f32 の座標から基準点を引かない。画面に描く像は screen32 で画面の基準点を引く（文書 3 の K0）
    let _param = crate::origin::Scope::param();
    if let Some(s) = image.single.as_deref().filter(|s| s.sequence && (image.line.is_none() || image.closure)) {
        return build_sequence(image, s, ctx);
    }
    let source_space = Space::standard();
    let set = ProgramSet::new(&image.maps);
    let color_set = (!image.color.is_empty()).then(|| ProgramSet::new(&image.color));
    // 色の値（全部の部分の、求められた値。色の範囲を決める）
    let mut color_values: Vec<f64> = Vec::new();
    let mut meshes = Vec::new();
    let mut intervals = Vec::new();
    let mut outline = Vec::new();
    // 重なりの回数（文書 13 の MP0）: 2D 表示で、入力 2 つ・出力 2 つの像集合の、写した三角形（写した先の平面の点・元の点・頂点の番号）
    let count_style = ctx.multiplicity.filter(|_| ctx.flat && image.inputs == 2 && image.arity == 2 && color_set.is_none());
    let mut counted: (Vec<f64>, Vec<f64>, Vec<u32>) = Default::default();
    // 数直線の上で解いた条件: 要素が数 1 つなら、点・区間・○ がそのまま答え。曲線なら、区間ごとに入力の点の列を作って写す
    let mut line_holes: Vec<f64> = Vec::new();
    let mut solved = Vec::new();
    if let Some(line) = &image.line {
        let terms = ctx.set_terms.clamp(10, 100_000);
        let complete = if image.arity == 1 {
            let set = line.visible((ctx.dom.lo[0], ctx.dom.hi[0]), terms);
            for s in &set.spans {
                intervals.push((s.lo, s.hi));
                line_holes.extend([(s.lo, s.lo_open), (s.hi, s.hi_open)].into_iter().filter(|e| e.1).map(|e| e.0));
            }
            line_holes.dedup();
            set.complete
        } else {
            let params = Params::new();
            let reach = |b: (Option<f64>, Option<f64>)| source_domain(&[b, (None, None), (None, None)], ctx.dom).map(|d| (d.lo[0], d.hi[0]));
            let size = reach((None, None)).map_or(10.0, |(a, b)| b - a);
            let solver = crate::line_set::signs::Solver::new(&line.var, &params, size);
            let (set, _) = line.solve(&solver, &|k| reach(line.bounds[k]), terms);
            solved.extend(set.spans.iter().map(|s| Part { source: None, bounds: [(Some(s.lo), Some(s.hi)), (None, None), (None, None)], spans: vec![*s] }));
            set.complete
        };
        if !complete {
            crate::expand::add_note("調べきれなかった範囲があるので、描いた点・区間のほかにもあるかもしれません");
        }
    }
    let parts = if image.line.is_some() { &solved } else { &image.parts };
    for part in parts {
        let Some(dom) = source_domain(&part.bounds, ctx.dom) else {
            continue;
        };
        let flat = image.inputs <= 2;
        let source_ctx = Ctx {
            space: &source_space,
            dom,
            view: source_space.view(0.0),
            flat,
            flat_slice: flat,
            size: (0..3).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt(),
            local: false,
            region_fog: false,
            complex_mode: mesh::ComplexMode::Off,
            keep_source: false,
            ..ctx.clone()
        };
        let source = match &part.source {
            Some(Plot::System { base: None, eqs, cuts, .. }) if flat && eqs.is_empty() && !cuts.is_empty() => {
                let field = mesh::Field::region(cuts);
                let n = (ctx.implicit_resolution * 4).clamp(8, 1200) / 2;
                let make = |d| field.cap(d, 2, 0.0, true, n);
                let inner = if ctx.refine { crate::fit_to_shape(dom, n, &[], make) } else { make(dom) };
                Built {
                    inner,
                    ..Default::default()
                }
            }
            Some(plot) => crate::build(plot, &source_ctx)?,
            None if !part.spans.is_empty() => Built { inner: line_mesh(&part.spans, ctx.implicit_resolution), curve: true, ..Default::default() },
            None => Built {
                inner: crate::system::points_mesh(&[[0.0; 3]]),
                curve: true,
                ..Default::default()
            },
        };
        let mut inner = match &source.shape {
            Some(sh) => mesh::project(sh, &source_ctx.view, dom),
            None => source.inner,
        };
        // 枝の添えの線・点（2D の陰関数の点 (x − 3)² + y² = 0 など）も、曲線として写す
        if !source.extra.is_empty() && image.arity > 1 {
            let values = evaluate_map(&set, &source.extra);
            let bounds = [0, 1, 2].map(|axis| Interval::new(dom.lo[axis], dom.hi[axis]));
            let guards: Vec<_> = image
                .maps
                .iter()
                .enumerate()
                .filter(|(_, p)| p.supports_interval() && p.eval_interval_dec(&bounds).dec < Dec::Dac)
                .collect();
            let mapped = project(&values, image.arity, ctx);
            let (positions, complex) = mapped_curve(mapped, &source.extra, &values, image.arity, &guards, None);
            outline.push(Mesh { positions, complex, ..Default::default() });
        }
        if inner.positions.is_empty() {
            continue;
        }
        // 平面内の三角形の辺は、そのまま分割しても入力領域の近似から外れない。
        if flat && !source.curve && !inner.indices.is_empty() {
            weld_planar_vertices(&mut inner);
        }
        // 立体の像: 平らな面だけの立体（箱・単体）は頂点が角にしか無いので、面を分けてから写す・色の値を求める
        if !flat && !source.curve {
            crate::coords::split_flat_faces(&mut inner, 48);
        }
        // 式で決めた表示範囲: 写した先が範囲に入る所だけを残す（元の側で切るので、4 次元以上でも縁がなめらか）
        if ctx.view.region.is_some() && image.arity > 1 {
            let boxes = |b: &[Interval]| -> Option<Vec<Interval>> {
                (!crate::origin::active()).then_some(())?;
                image.maps.iter().map(|p| p.supports_interval().then(|| p.eval_interval_dec(b)).filter(|r| !r.is_empty() && r.dec > Dec::Trv).map(|r| r.interval())).collect()
            };
            crate::clip_region::clip_source(&mut inner, source.curve, &ctx.view, ctx.space.dims, image.arity, &|p| evaluate_map(&set, p), &boxes);
        }
        let mut values = evaluate_map(&set, &inner.positions);
        if source.curve && image.inputs == 1 && image.arity > 1 && rims::reach(&mut inner, &values, &set) {
            values = evaluate_map(&set, &inner.positions);
        }
        let can_split = if source.curve { image.inputs == 1 } else { flat };
        if ctx.refine && image.arity > 1 && can_split {
            // 対数の軸（文書 25 の FV23b）では、写した先の長さで分ける。小さい側の線分は何桁も伸びるので、くり返す
            let logs = ctx.logs;
            for _ in 0..if logs.any() { 3 } else { 1 } {
                let bent = logs.any().then(|| values.iter().enumerate().map(|(i, &v)| if logs.on(i % image.arity) { v.log10() } else { v }).collect::<Vec<_>>());
                if !refine_mapped(&mut inner, bent.as_ref().unwrap_or(&values), image.arity, source.curve, image.arity) {
                    break;
                }
                values = evaluate_map(&set, &inner.positions);
            }
        }
        let bounds = [0, 1, 2].map(|axis| Interval::new(dom.lo[axis], dom.hi[axis]));
        let guards: Vec<_> = image
            .maps
            .iter()
            .enumerate()
            .filter(|(_, p)| p.supports_interval() && p.eval_interval_dec(&bounds).dec < Dec::Dac)
            .collect();
        if image.arity == 1 {
            scalar_intervals(&inner, &values, &guards, &mut intervals);
            // 立体の場合は境界の像だけでなく、内部の断面の像も採る。
            if let Some(Plot::System { eqs, cuts, .. }) = &part.source {
                if image.inputs == 3 && eqs.is_empty() {
                    let region = mesh::Field::region(cuts);
                    let n = ctx.implicit_resolution.clamp(12, 48);
                    for k in 1..n {
                        let z = dom.lo[2] + (dom.hi[2] - dom.lo[2]) * k as f64 / n as f64;
                        let slice = region.cap(dom, 2, z, true, n);
                        scalar_intervals(&slice, &evaluate_map(&set, &slice.positions), &guards, &mut intervals);
                    }
                }
            }
        } else {
            // 立体の像の面を外向きに
            if !source.curve && !flat && !ctx.flat && image.arity >= 3 {
                orient_image(&mut inner, &set, image.arity, dom, ctx);
            }
            let mapped = project(&values, image.arity, ctx);
            let colors = color_set.as_ref().map(|c| evaluate_map(c, &inner.positions));
            if let Some(c) = &colors {
                color_values.extend(c.iter().copied().filter(|v| v.is_finite()));
            }
            if source.curve {
                let (positions, complex) = mapped_curve(mapped, &inner.positions, &values, image.arity, &guards, colors.as_deref());
                outline.push(Mesh {
                    positions,
                    complex,
                    ..Default::default()
                });
            } else {
                let mut indices = inner.indices;
                if !guards.is_empty() {
                    indices = indices
                        .chunks_exact(3)
                        .filter(|tri| {
                            join_vertices(
                                &[tri[0] as usize, tri[1] as usize, tri[2] as usize],
                                &inner.positions,
                                &values,
                                image.arity,
                                &guards,
                            )
                        })
                        .flatten()
                        .copied()
                        .collect();
                }
                if count_style.is_some_and(|st| st.mode >= 1) {
                    let base = (counted.0.len() / 2) as u32;
                    let mut point = vec![0.0; ctx.space.dims];
                    for p in values.chunks_exact(2) {
                        point[..2].copy_from_slice(p);
                        let q = if p.iter().all(|v| v.is_finite()) { ctx.view.apply(&point) } else { [f64::NAN; 3] };
                        counted.0.extend([q[0], q[1]]);
                    }
                    counted.1.extend(inner.positions.chunks_exact(3).flat_map(|s| [s[0] as f64, s[1] as f64]));
                    counted.2.extend(indices.iter().map(|&k| k + base));
                }
                // 曲面を (u, v) の平面へ広げる（文書 12 の IV8）: 頂点ごとの入力側の位置 (u, v, 0) を移した先に入れる
                let source = (ctx.keep_source && image.inputs == 2 && flat).then_some(inner.positions.as_slice());
                let mut mapped = finite_triangles(mapped, indices, colors.as_deref(), source);
                if let Some(curves) = mesh::collapsed_triangles(&mapped) {
                    outline.push(curves);
                } else {
                    mesh::compute_normals(&mut mapped);
                    meshes.push(mapped);
                }
            }
        }
    }
    if image.arity == 1 {
        intervals.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (lo, hi) in intervals {
            // 数直線の上で解いたものは、もうまとめてある（[0, 1) と (1, 2] をつながない）
            if let Some(last) = merged.last_mut().filter(|last| lo <= last.1 && image.line.is_none()) {
                last.1 = last.1.max(hi);
            } else {
                merged.push((lo, hi));
            }
        }
        let values: Vec<_> = merged.into_iter().flat_map(|(lo, hi)| [lo, hi, f64::NAN]).collect();
        outline.push(Mesh {
            positions: project(&values, 1, ctx),
            ..Default::default()
        });
    }
    // 曲線の閉包（文書 11 の PT3 の 4）: 開いた端に加わる線分は曲線と同じ線で、点は塗った丸で足す
    let mut closure_dots = Vec::new();
    let mut set_accumulation = Vec::new();
    if let Some(s) = image.single.as_deref().filter(|_| image.closure && image.inputs == 1 && image.arity >= 2 && meshes.is_empty()) {
        let (segments, dots, info) = curve_closure(image, s, &set, ctx);
        if !segments.is_empty() {
            outline.push(Mesh { positions: project(&segments, image.arity, ctx), ..Default::default() });
        }
        closure_dots = project(&dots, image.arity, ctx);
        set_accumulation = info;
    }
    let surface = !meshes.is_empty();
    let mut inner = if surface {
        // 入力側の位置（IV8）: merge は頂点を順につなぐだけなので、同じ順につなぐ（merge は移した先を持ち越さない）
        let target: Vec<f32> = if meshes.iter().all(|m| m.target.len() == m.positions.len()) {
            meshes.iter().flat_map(|m| m.target.iter().copied()).collect()
        } else {
            Vec::new()
        };
        let mut m = mesh::merge(meshes, false);
        if target.len() == m.positions.len() {
            m.target = target;
        }
        m
    } else {
        mesh::merge(std::mem::take(&mut outline), true)
    };
    let lines = mesh::merge(outline, true);
    let mut curve = !surface;
    let mut uses_vertical = false;
    if ctx.flat {
        // 切り口の平面（縦 = 位置 c）の上にちょうど乗った平らな像は、切らずに押しつぶす
        let pos = ctx.flat_pos();
        let slice = ctx.flat_slice && inner.positions.chunks_exact(3).any(|p| (p[2] - pos as f32).abs() > 1e-7);
        inner = crate::flat_finish(inner, curve, slice, pos);
        curve |= slice;
        uses_vertical = slice;
    }
    let lines = if ctx.flat { crate::flat_finish(lines, true, false, 0.0) } else { lines };
    // 境界の線・白丸・黒丸（文書 11 の BD2。1 対 1 のアフィン写像の像だけ）
    let mut candidates = Vec::new();
    let (solid, dashed, mut holes, marks) = match &image.boundary {
        _ if image.line.is_some() => (Vec::new(), Vec::new(), project(&ends::free(&image.ends, line_holes, ctx), 1, ctx), Vec::new()),
        Some(bd) if image.arity == image.inputs => boundary_lines(bd, &set, image.arity, ctx, &mut candidates),
        _ if image.arity == 1 && image.inputs > 1 => {
            let open = ends::line_holes(&image.ends, (ctx.dom.lo[0], ctx.dom.hi[0]), ctx.set_terms.clamp(10, 100_000));
            (Vec::new(), Vec::new(), project(&open, 1, ctx), Vec::new())
        }
        _ if surface && image.bent.is_some() => bent_lines(image, ctx).unwrap_or_default(),
        _ => Default::default(),
    };
    // 曲線の開いた端の ○（文書 26 の SN11）。切り口では、切る平面の上の点だけ
    if image.arity >= 2 && !image.closure && image.color.is_empty() {
        let mut open = project(&ends::holes(&image.ends, image.arity, &candidates, ctx), image.arity, ctx);
        if ctx.flat {
            let pos = ctx.flat_pos() as f32;
            open = open.chunks_exact(3).filter(|p| !ctx.flat_slice || (p[2] - pos).abs() <= 1e-7).flat_map(|p| [p[0], p[1], 0.0]).collect();
        }
        holes.extend(open);
    }
    let marks = if closure_dots.is_empty() { marks } else { closure_dots };
    // 点の色の値: 0 を中心にした発散型の色（青 −q 〜 白 0 〜 赤 q。q は |値| の 95 % の点が入る値）
    let value_range = color_set.as_ref().map(|_| {
        let q = crate::curvature::color_range(&color_values);
        crate::expand::add_note(&format!("色は値: 青 −{} 〜 白 0 〜 赤 {}", crate::sig3(q), crate::sig3(q)));
        (-q, q)
    });
    // 重なりの回数（MP0・D9）: 表示範囲を画面の大きさで決めた画素で数える。自動なら、重なりがあるときだけ画像を返す
    let (multiplicity, count_raster) = match count_style {
        Some(st) if st.mode >= 1 && !counted.2.is_empty() => {
            let rect = [ctx.dom.lo[0], ctx.dom.hi[0], ctx.dom.lo[1], ctx.dom.hi[1]];
            let (w, h) = crate::raster::raster_size(rect, st.px, !ctx.refine);
            let c = crate::multiplicity::count_triangles(&counted.0, &counted.1, &counted.2, rect, w, h);
            let show = st.mode == 2 || c.overlapping();
            let info = c.flatten();
            (info, show.then_some(c.raster))
        }
        _ => (Vec::new(), None),
    };
    // 面積の無い枝（点・線）は、領域と一緒に添えの線・点として描く（#121。点は長さの無い線分のままだと描かれなかった）
    Ok(Built {
        multiplicity,
        multiplicity_available: count_style.is_some() && surface,
        set_raster: count_raster,
        inner,
        curve,
        // 値の色で塗った面には、媒介変数の範囲の縁を写した線（球面の継ぎ目の経線など）を重ねない（色の上で灰色の線に見える）
        extra: if surface && value_range.is_none() { lines.positions } else { Vec::new() },
        kind: if image.closure { "曲線の閉包".into() } else { image.label().into() },
        diverging: value_range.is_some(),
        value_range,
        uses_vertical,
        outline: if surface { (solid, dashed) } else { Default::default() },
        holes,
        marks: (marks.clone(), marks),
        set_accumulation,
        ..Default::default()
    })
}

pub(super) fn merge_union(parts: Vec<Built>, ctx: &Ctx) -> Built {
    let mut out = Built {
        kind: "集合の和".into(),
        ..Default::default()
    };
    let mut surfaces = Vec::new();
    let mut curves = Vec::new();
    for mut part in parts {
        out.uses_vertical |= part.uses_vertical || (ctx.flat_slice && part.shape.is_some() && !part.curve);
        let mut line = part.curve;
        let inner = if let Some(shape) = &part.shape {
            let projected = mesh::project(shape, &ctx.view, ctx.dom);
            let result = if ctx.flat {
                crate::flat_finish(projected, line, ctx.flat_slice, ctx.flat_pos())
            } else {
                projected
            };
            line |= ctx.flat_slice;
            result
        } else {
            part.inner
        };
        if !inner.positions.is_empty() {
            if line {
                curves.push(inner);
            } else {
                surfaces.push(inner);
            }
        }
        out.outline.0.append(&mut part.outline.0);
        out.outline.1.append(&mut part.outline.1);
        if !out.extra.is_empty() && !part.extra.is_empty() {
            out.extra.extend_from_slice(&[f32::NAN; 3]);
        }
        out.extra.append(&mut part.extra);
        out.holes.append(&mut part.holes);
        out.source_holes.append(&mut part.source_holes);
        out.source_dashed.append(&mut part.source_dashed);
        out.fields.append(&mut part.fields);
    }
    out.curve = surfaces.is_empty();
    if out.curve {
        out.inner = mesh::merge(curves, true);
    } else {
        out.inner = mesh::merge(surfaces, false);
        // 曲線・点の部分は、添えの線・点にする（#121）
        out.extra = mesh::merge(
            std::iter::once(Mesh {
                positions: std::mem::take(&mut out.extra),
                ..Default::default()
            })
            .chain(curves)
            .collect(),
            true,
        )
        .positions;
    }
    out
}

/// 頂点の色の値を、メッシュの `complex` の形（頂点ごとに 3 つ。1 つ目が値。求められなかった点は 0 = 中央の色）にする
fn color_triple(v: f64) -> [f32; 3] {
    [if v.is_finite() { v as f32 } else { 0.0 }, 0.0, 0.0]
}

/// 位置が有限な頂点と、その頂点だけでできた三角形を残す（`colors` は頂点ごとの色の値）。
/// `source` があれば、残した頂点ごとの入力側の位置 (u, v, 0) を [`Mesh::target`] に入れる（IV8。長さは位置と同じ）
fn finite_triangles(positions: Vec<f32>, indices: Vec<u32>, colors: Option<&[f64]>, source: Option<&[f32]>) -> Mesh {
    let flat_source = |k: usize, out: &mut Vec<f32>| {
        if let Some(src) = source {
            // 入力側の位置（媒介変数の空間。基準点を引いていない）を、画面の位置として送る
            out.extend_from_slice(&crate::origin::screen32([f64::from(src[3 * k]), f64::from(src[3 * k + 1]), 0.0]));
        }
    };
    if positions.iter().all(|v| v.is_finite()) {
        let mut target = Vec::new();
        if source.is_some() {
            target.reserve(positions.len());
            (0..positions.len() / 3).for_each(|k| flat_source(k, &mut target));
        }
        return Mesh {
            positions,
            indices,
            complex: colors.map_or_else(Vec::new, |c| c.iter().flat_map(|&v| color_triple(v)).collect()),
            target,
            ..Default::default()
        };
    }
    let mut out = Mesh::default();
    let mut remap = Vec::with_capacity(positions.len() / 3);
    for (k, p) in positions.chunks_exact(3).enumerate() {
        let index = p.iter().all(|v| v.is_finite()).then(|| {
            let i = (out.positions.len() / 3) as u32;
            out.positions.extend_from_slice(p);
            if let Some(c) = colors {
                out.complex.extend(color_triple(c[k]));
            }
            flat_source(k, &mut out.target);
            i
        });
        remap.push(index);
    }
    for tri in indices.chunks_exact(3) {
        if let (Some(a), Some(b), Some(c)) = (remap[tri[0] as usize], remap[tri[1] as usize], remap[tri[2] as usize]) {
            out.indices.extend([a, b, c]);
        }
    }
    out
}

/// 立体の像の面の三角形を、像の外側から見て反時計回りにする。元の立体の面は外向きなので、画面までの写像（文字の並びは式に出る順）の
/// ヤコビ行列式が負の所だけ裏返す。三角形ごとに見るので、折れ返る写像（$(x,y,z^2)$）や、離れたかたまりごとに向きの違う写像でもよい
fn orient_image(m: &mut Mesh, set: &ProgramSet, arity: usize, dom: mesh::Domain, ctx: &Ctx) {
    let step: [f64; 3] = std::array::from_fn(|a| 1e-5 * (dom.hi[a] - dom.lo[a]).abs().max(1e-9));
    let count = m.positions.len() / 3;
    let cols: [Vec<f64>; 3] = std::array::from_fn(|c| m.positions.chunks_exact(3).map(|p| crate::origin::abs64(p[c], c)).collect());
    let mut point = vec![0.0; ctx.space.dims];
    // 画面の座標の、元の座標 a での差分
    let mut slope = |a: usize| -> Vec<[f64; 3]> {
        let mut side = |h: f64| -> Vec<[f64; 3]> {
            let moved: Vec<f64> = cols[a].iter().map(|v| v + h).collect();
            let inputs: [&[f64]; 3] = std::array::from_fn(|c| if c == a { moved.as_slice() } else { cols[c].as_slice() });
            let mut out = Vec::with_capacity(count * arity);
            set.eval_points(&inputs, count, &mut out);
            out.chunks_exact(arity)
                .map(|p| {
                    point[..arity].copy_from_slice(p);
                    ctx.view.apply(&point)
                })
                .collect()
        };
        let (up, down) = (side(step[a]), side(-step[a]));
        up.iter().zip(&down).map(|(u, d)| std::array::from_fn(|k| (u[k] - d[k]) / (2.0 * step[a]))).collect()
    };
    let (x, y, z) = (slope(0), slope(1), slope(2));
    let det: Vec<f64> = (0..count)
        .map(|k| {
            let (a, b, c) = (x[k], y[k], z[k]);
            let d = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
            if d.is_finite() { d } else { 0.0 }
        })
        .collect();
    for t in m.indices.chunks_exact_mut(3) {
        if t.iter().map(|&k| det[k as usize]).sum::<f64>() < 0.0 {
            t.swap(1, 2);
        }
    }
}

/// 平面領域の切り出しで複製された頂点をまとめる。像の法線はこの頂点を共有して計算する。
fn weld_planar_vertices(mesh: &mut Mesh) {
    let mut by_position = crate::adaptive::HashMap::default();
    let mut positions = Vec::new();
    let remap: Vec<u32> = mesh
        .positions
        .chunks_exact(3)
        .map(|p| {
            let key = [0, 1, 2].map(|i| if p[i] == 0.0 { 0 } else { p[i].to_bits() });
            *by_position.entry(key).or_insert_with(|| {
                let i = positions.len() as u32 / 3;
                positions.extend_from_slice(p);
                i
            })
        })
        .collect();
    for index in &mut mesh.indices {
        *index = remap[*index as usize];
    }
    mesh.positions = positions;
}

// 区間演算が飛びや極を示すとき、離れた像の点の間に辺を張らない。
fn join_vertices(indices: &[usize], positions: &[f32], values: &[f64], arity: usize, guards: &[(usize, &Program)]) -> bool {
    if guards.is_empty() {
        return true;
    }
    let point = |i: usize| [0, 1, 2].map(|a| crate::origin::abs64(positions[3 * i + a], a));
    let points = indices.iter().map(|&i| point(i));
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in points {
        if p.iter().any(|v| !v.is_finite()) {
            return false;
        }
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    let bounds = [0, 1, 2].map(|a| Interval::new(lo[a], hi[a]));
    guards.iter().all(|&(component, program)| {
        let first = values[arity * indices[0] + component];
        if indices.iter().all(|&i| values[arity * i + component] == first) {
            return true;
        }
        let range = program.eval_interval_dec(&bounds);
        match range.dec {
            Dec::Def => false,
            Dec::Trv if !range.bounded() => !indices.iter().any(|&i| {
                let sample = point(i).map(|x| Interval::new(x, x));
                program.eval_interval_dec(&sample).dec >= Dec::Dac
            }),
            _ => true,
        }
    })
}

/// 写した曲線の点の列（飛びや極の所で切る）と、`colors` があれば点ごとの色の値（メッシュの `complex` の形）
fn mapped_curve(mapped: Vec<f32>, source: &[f32], values: &[f64], arity: usize, guards: &[(usize, &Program)], colors: Option<&[f64]>) -> (Vec<f32>, Vec<f32>) {
    if guards.is_empty() {
        let complex = colors.map_or_else(Vec::new, |c| c.iter().flat_map(|&v| color_triple(v)).collect());
        return (mapped, complex);
    }
    let mut out = Vec::with_capacity(mapped.len());
    let mut complex = Vec::new();
    let mut connected = false;
    for (i, p) in mapped.chunks_exact(3).enumerate() {
        if connected && p[0].is_finite() && !join_vertices(&[i - 1, i], source, values, arity, guards) {
            out.extend([f32::NAN; 3]);
            if colors.is_some() {
                complex.extend([0.0; 3]);
            }
        }
        out.extend_from_slice(p);
        if let Some(c) = colors {
            complex.extend(color_triple(c[i]));
        }
        connected = p[0].is_finite();
    }
    (out, complex)
}

fn scalar_intervals(mesh: &Mesh, values: &[f64], guards: &[(usize, &Program)], out: &mut Vec<(f64, f64)>) {
    // 連結でない入力の像を、ひとつの最小値・最大値でつながない。
    let mut add = |values: &[f64]| {
        let finite = values.iter().copied().filter(|v| v.is_finite());
        let lo = finite.clone().fold(f64::INFINITY, f64::min);
        let hi = finite.fold(f64::NEG_INFINITY, f64::max);
        if lo <= hi {
            out.push((lo, hi));
        }
    };
    if mesh.indices.is_empty() {
        let mut previous = f64::NAN;
        for (i, &v) in values.iter().enumerate() {
            if v.is_finite() {
                if previous.is_finite() && join_vertices(&[i - 1, i], &mesh.positions, values, 1, guards) {
                    add(&[previous, v]);
                } else {
                    add(&[v]);
                }
            }
            previous = v;
        }
    } else {
        for tri in mesh.indices.chunks_exact(3) {
            let indices = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let vals = indices.map(|i| values[i]);
            if join_vertices(&indices, &mesh.positions, values, 1, guards) {
                add(&vals);
            } else {
                for value in vals {
                    add(&[value]);
                }
            }
        }
    }
}

fn project(values: &[f64], arity: usize, ctx: &Ctx) -> Vec<f32> {
    crate::mesh::note_placed(&ctx.view);
    let outside = crate::clip_region::mapped_outside(&ctx.view, values, arity);
    let mut point = vec![0.0; ctx.space.dims];
    values
        .chunks_exact(arity)
        .enumerate()
        .flat_map(|(k, p)| {
            if p.iter().all(|v| v.is_finite()) && !outside.get(k).copied().unwrap_or(false) {
                point[..arity].copy_from_slice(p);
                let q = crate::origin::screen32(ctx.view.apply(&point));
                if q.iter().all(|v| v.is_finite()) {
                    return q;
                }
            }
            [f32::NAN; 3]
        })
        .collect()
}
