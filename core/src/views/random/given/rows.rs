//! 分布を決める行・確かめる行の絵と、文字の残った分布の量だけの行（$F_X(t)$・$G_X(s)$・$p_X(k)$）の曲線・点

use super::reading::renamed;
use super::*;
use crate::views::unwritten;

thread_local! {
    /// 食い違いを調べている間（調べる中で同じ名前を使っても、もう一度は調べない）
    static CHECKING: Cell<bool> = const { Cell::new(false) };
    /// 量だけの行の式を調べている間、その式の文を集める所
    static TELLING: RefCell<Option<Option<String>>> = const { RefCell::new(None) };
    /// 調べた結果（図の行とスライダーの指紋, 名前, 食い違いの文）
    static KEPT: RefCell<Vec<(String, String, Option<String>)>> = const { RefCell::new(Vec::new()) };
}

/// 式の文を集めているか
pub(super) fn telling() -> bool {
    TELLING.with(|t| t.borrow().is_some())
}

/// 集めている式の文（いちばん後のものを残す。`None` は、書けない式）
pub(super) fn told(text: Option<String>) {
    TELLING.with(|t| *t.borrow_mut() = Some(text));
}

/// 量だけの行（`y=`・`z=` の後ろでもよい）の、残った文字の式を注にする
fn formula_note(source: &str, params: &Params) {
    let text = source.trim();
    let text = ["y=", "z="].iter().find_map(|h| text.strip_prefix(h)).unwrap_or(text);
    let defs = current_defs();
    if !mentions(text, &defs.views) {
        return;
    }
    let taken = |n: &str| defs.get(n).is_some() || words::taken(n, source, params, &defs.views, &defs.views.lines());
    let text = words::rewritten(text, &defs.views, &taken).unwrap_or_else(|| text.into());
    let Ok(e) = crate::parser::parse_with(&text, &crate::expand::names()) else { return };
    if !matches!(&e, Expr::Op { op, .. } if ["pdf", "pdfgiven", "prob", "mean"].contains(&op.as_str())) {
        return;
    }
    // 自分で決めた分布の乱数の量だけ
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.retain(|v| random_claim(&defs.views, v));
    let mut x = Expander::new(&defs, params);
    let own = names.iter().any(|n| inner(&mut x, &[&Expr::Var(n.clone())]).is_ok_and(|v| involved(&v[0])));
    if !own {
        return;
    }
    TELLING.with(|t| *t.borrow_mut() = Some(None));
    let done = crate::expand::isolated(|| crate::expand::expand(&e, params).is_ok());
    let found = TELLING.with(|t| t.borrow_mut().take()).flatten();
    if let Some(t) = found.filter(|_| done) {
        crate::expand::add_note(&format!("式にすると {t}"));
    }
}

/// 座標の文字に替えた右辺
fn placed(g: &Given, params: &Params) -> String {
    let to: Vec<(String, String)> = g.letters.iter().cloned().zip(["x", "y", "z"].map(String::from)).collect();
    renamed(&spoken(&g.body, &g.body, params).unwrap_or_else(|| g.body.clone()), &to)
}

pub(in crate::views::random) fn row(row: &Row) -> Result<Option<Shaped>, String> {
    if let Some(g) = Given::parse(row.source, LAW) {
        if let Some(n) = g.names.iter().find(|n| row.params.contains_key(&unwritten(n))) {
            return Err(format!("{n} という名前のスライダーがあるので、乱数の名前に使えません（スライダーの行を消すか、別の文字にしてください）"));
        }
        return law_row(row, &g).map(Some);
    }
    if let Some(g) = Given::parse(row.source, CHECK) {
        return check_row(row, &g).map(Some);
    }
    formula_note(row.source, row.params);
    if let Some(shaped) = claim_row(row)? {
        return Ok(Some(shaped));
    }
    lettered_row(row)
}

/// 分布の量の式の主張 $f_{Y\mid X}(y\mid x)=\frac{x+y}{x+1/2}$・$G_X(s)=\dots$・$E[Y\mid X=x]=\dots$: 両辺を、残った文字の値をいくつも入れて比べる。
/// 右辺が左辺の文字を使わない行（等高線など）は、今までの読みのまま
fn claim_row(row: &Row) -> Result<Option<Shaped>, String> {
    let defs = current_defs();
    let split = row.source.strip_prefix(CLAIM).and_then(|t| t.strip_suffix(')')).and_then(|t| crate::views::split_outside(t, ','));
    let own = split.as_ref().and_then(|v| if let [a, b] = v.as_slice() { Some((a.text.as_str(), b.text.as_str())) } else { None });
    let Some((left, right)) = own.or_else(|| super::reading::equal(row.source)) else { return Ok(None) };
    if defs.views.is_empty() || !mentions(left, &defs.views) || right.contains(['=', '<', '>', '∼', '∈']) && !right.contains('@') {
        return Ok(None);
    }
    let taken = |n: &str| defs.get(n).is_some() || words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    let open = |t: &str| words::rewritten(t, &defs.views, &taken).unwrap_or_else(|| t.into());
    let read = |t: &str| crate::parser::parse_with(&open(t), &crate::expand::names()).ok();
    let (Some(a), Some(b)) = (read(left), read(right)) else { return Ok(None) };
    if !matches!(&a, Expr::Op { op, .. } if ["pdf", "pdfgiven", "pdfwithin", "prob", "mean", "var"].contains(&op.as_str())) {
        return Ok(None);
    }
    let free = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|v| !random_claim(&defs.views, v) && !row.params.contains_key(v) && defs.get(v).is_none());
        v
    };
    let (vars, other) = (free(&a), free(&b));
    let mut names = Vec::new();
    a.collect_vars(&mut names);
    names.retain(|v| random_claim(&defs.views, v));
    if vars.is_empty() || names.is_empty() || !other.iter().any(|v| vars.contains(v)) || !other.iter().all(|v| vars.contains(v)) {
        return Ok(None);
    }
    let mut x = Expander::new(&defs, row.params);
    let nodes = names.iter().map(|n| inner(&mut x, &[&Expr::Var(n.clone())]).map(|mut v| v.remove(0))).collect::<Result<Vec<_>, _>>()?;
    // 名前のある分布の f_X(x)=… の行（確かめる行にならなかったもの）は、今までの道
    let function = left.trim_start().starts_with(['G', 'M', '@']) || left.contains('∣');
    if !function && !nodes.iter().any(involved) {
        return Ok(None);
    }
    let (sides, sampled) = crate::expand::isolated(|| {
        let sides = all(|| Ok::<_, String>([x.scalar(&a)?, x.scalar(&b)?]))?;
        Ok::<_, String>((sides, crate::expand::notes().iter().any(|n| n.contains("標本") && !n.contains("標本でなく"))))
    })?;
    if sampled {
        return Err("片方の辺が標本からの平均なので、等しいかは決められません（値が有限個の乱数か、自分で決めた分布なら、式で比べられます）".into());
    }
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let progs = sides.iter().map(|e| Program::compile_with(e, &refs, row.params)).collect::<Result<Vec<_>, _>>()?;
    progs.iter().for_each(|p| crate::expand::note_params(p.used_params()));
    // 標本に出る値の範囲の、むらの無い点
    let (cols, _) = columns(&nodes, row.params, 400)?;
    let seen = cols.iter().flatten().filter(|v| v.is_finite());
    let (lo, hi) = seen.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
    let (lo, hi) = (lo.max(-20.0), hi.min(20.0));
    let points = if row.source.contains("@int") { 30 } else { 300 };
    let steps = [0.754_877_666, 0.569_840_291, 0.430_159_709, 0.324_717_957];
    let grid: Vec<Vec<f64>> = (0..vars.len()).map(|i| (0..points).map(|k| lo + (hi - lo) * ((k as f64 + 0.5) * steps[i % 4]).fract()).collect()).collect();
    let cols: Vec<&[f64]> = grid.iter().map(Vec::as_slice).collect();
    let values: Vec<Vec<f64>> = progs.iter().map(|p| {
        let mut out = vec![0.0; points];
        p.eval_batch_real(&cols, &mut out);
        out
    }).collect();
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1e-6);
    let met: Vec<usize> = (0..points).filter(|k| values[0][*k].is_finite() && values[1][*k].is_finite()).collect();
    if met.is_empty() {
        return Err("両辺に値のある点が見つからないので、比べられません".into());
    }
    let at = |k: usize| vars.iter().zip(&grid).map(|(v, g)| format!("{} = {}", crate::expand::pretty_name(v), short(g[k]))).collect::<Vec<_>>().join(", ");
    let wrong = met.iter().find(|k| !near(values[0][**k], values[1][**k]));
    // 密度の範囲の外（左辺が 0）だけで違うなら、範囲を書いていない式
    let inside = met.iter().find(|k| !near(values[0][**k], values[1][**k]) && values[0][**k] != 0.0);
    let mut s = Scene::new(match (inside, wrong) {
        (Some(k), _) => format!("両辺は等しくありません（偽）: {} で、左辺は {}、右辺は {}", at(*k), short(values[0][*k]), short(values[1][*k])),
        (None, Some(_)) => "両辺は、値のある範囲の調べた点で等しい（範囲の外では、左辺は 0）".into(),
        (None, None) if proved(&sides, &vars, row.params) => "両辺は、値のあるどの所でも等しい（真）。両辺を計算した式が同じです".into(),
        (None, None) => format!("両辺は、調べた {} 個の点で等しい", met.len()),
    });
    if !s.kind.contains("（真）") {
        s.note("文字に値を入れて比べました（証明ではありません）");
    }
    Ok(Some(Shaped::Scene(s)))
}

/// 文字の残った両辺が、式の計算だけで同じか（分布の母数が、書いたとおりの数のときだけ）
fn proved(sides: &[Expr; 2], vars: &[String], params: &Params) -> bool {
    if !sides.iter().all(crate::judge::literal::faithful) {
        return false;
    }
    let free: Vec<String> = (0..vars.len()).map(|k| format!("ϑ{k}")).collect();
    let put = |e: &Expr| e.substitute(&|n: &str| vars.iter().position(|v| v == n).map(|k| Expr::Var(free[k].clone())));
    let (a, b) = (put(&sides[0]), put(&sides[1]));
    crate::expand::isolated(|| crate::discrete::complex_letters::same(&a, &b, &free, params) || crate::discrete::letters::proved(&a, &b, &free, &[], params))
}

fn law_row(row: &Row, g: &Given) -> Result<Shaped, String> {
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    let names = g.names.iter().map(|n| crate::expand::pretty_name(n)).collect::<Vec<_>>().join(", ");
    if g.kind == Kind::Mass {
        let (atoms, whole) = listed(&mut x, g)?;
        let mut s = Scene::new(if whole == Whole::One { format!("{names} の確率の分布（{}）", if atoms.endless { "値は限りなく続く".to_string() } else { format!("値は {} 個", atoms.at.len()) }) } else { format!("{} の点", g.title()) });
        s.note(if whole == Whole::One { "確率の合計は 1".into() } else { refusal(g, &whole) });
        points(row, &mut s, &atoms.at, &atoms.p);
        return Ok(Shaped::Scene(s));
    }
    let made = smooth(&mut x, g)?;
    let mut s = Scene::default();
    s.note(match (&made.whole, g.kind) {
        (Whole::One, Kind::Below) => format!("{names} の分布関数。微分した密度の、全体の積分は 1"),
        (Whole::One, _) => format!("{names} の{}。全体の積分は 1", if g.names.len() > 1 { "同時密度" } else { "密度" }),
        (w, _) => refusal(g, w),
    });
    let body = placed(g, row.params);
    // 面と塗りは、範囲の中だけ（外の 0 で画面の全部を塗らない）。条件で切り取る形 z=x+y,0<=x<=1,0<=y<=1 なら、縁まで描ける
    let cut = || -> Option<String> {
        let inner = body.strip_prefix("@cases(")?.strip_suffix(";0)")?;
        (row.space.dims >= 3 && crate::views::split_outside(inner, ';')?.len() == 1 && g.names.len() == 2).then(|| format!("z={inner}"))
    };
    let inside = cut().unwrap_or_else(|| body.strip_suffix(";0)").map_or(body.clone(), |b| format!("{b})")));
    Ok(match g.names.len() {
        // 分布関数は、範囲の右で 1
        1 if g.kind == Kind::Below => {
            let half = made.id.and_then(table).and_then(|t| if let Table::Density(d, _) = &*t { Some(d.quantile(0.5)) } else { None });
            let whole = half.and_then(|m| Some(format!("{}; 1,x>={m}; 0)", body.strip_suffix(";0)")?)));
            Shaped::Recast(format!("y= {}", whole.unwrap_or(body)), s)
        }
        1 => Shaped::Recast(format!("y= {body}"), s),
        2 | 3 => Shaped::Recast(inside, s),
        n => {
            let mut own = Scene::new(format!("{n} 個の乱数の同時密度"));
            own.notes = s.notes;
            Shaped::Scene(own)
        }
    })
}

/// とびとびの値の点と、確率の高さの棒
fn points(row: &Row, s: &mut Scene, at: &[Vec<f64>], p: &[f64]) {
    if !row.draw {
        return;
    }
    let n = at.first().map_or(0, Vec::len);
    if !(1..=2).contains(&n) {
        return;
    }
    let (mut tops, mut stems) = (Vec::new(), Vec::new());
    for (v, p) in at.iter().zip(p) {
        let up = |h: f64| row.place(&[v.as_slice(), &[h]].concat());
        tops.push(up(*p));
        stems.extend([up(0.0), up(*p), BREAK]);
    }
    if !(n == 2 && row.flat) {
        s.line(Layer::new(Role::Aux, &stems).named("確率の高さ"));
    }
    s.point(Layer::new(Role::Main, &tops).named(if n == 2 && row.flat { "確率のある点" } else { "確率" }));
}

// ---------------------------------------------------------------------------
// 食い違い
// ---------------------------------------------------------------------------

/// 決めた分布と、確かめる行の比べ
enum Same {
    /// 式として同じ
    Formula,
    /// 調べた点の全部で同じ
    Points(usize),
    /// 範囲を書いていない式が、値のある所では同じ
    Inside,
    Differs(String),
}

fn compare(x: &mut Expander, g: &Given) -> Result<Same, String> {
    let names: Vec<Expr> = g.names.iter().map(|n| Expr::Var(unwritten(n))).collect();
    let nodes = inner(x, &names.iter().collect::<Vec<_>>())?;
    let vars = g.vars();
    let below = g.kind == Kind::Below;
    let own = if below { g.plain(x, &vars)? } else { g.value(x, &vars)? };
    if let Some(e) = g.missing(&own, x.params) {
        return Err(e);
    }
    let law = if below {
        // 分布関数は、P(X ≤ x) と比べる
        let e = crate::parser::parse_with(&format!("@prob(@cases(1,{}<=x;0))", g.names[0]), &crate::expand::names()).map_err(|e| e.to_string())?;
        crate::expand::isolated(|| x.scalar(&e.substitute(&|v| (v == "x").then(|| vars[0].clone()))))?
    } else {
        crate::expand::isolated(|| super::super::density::joint(x, &nodes, &vars))?
    };
    let keys: Vec<String> = (0..vars.len()).map(var).collect();
    let refs: Vec<&str> = keys.iter().map(String::as_str).collect();
    if let (Some(a), Some(b)) = (region::cells(&own, x.params), region::cells(&law, x.params)) {
        let sorted = |mut c: Vec<Zone>| {
            c.sort_by(|p, q| p.on.cmp(&q.on));
            c
        };
        let same = match keys.as_slice() {
            [v] => region::intervals(&a, v) == region::intervals(&b, v),
            _ => sorted(a) == sorted(b),
        };
        if same {
            return Ok(Same::Formula);
        }
    }
    // ∫ の入った右辺は、点の値を入れてから計算する（端が数なら、中の折れ目で区切れて速い）
    let direct = |x: &mut Expander, points: &[Vec<f64>]| -> Result<Vec<f64>, String> {
        points.iter().map(|p| {
            let at: Vec<Expr> = p.iter().map(|v| num(*v)).collect();
            let e = if below { g.plain(x, &at)? } else { g.value(x, &at)? };
            Ok(constant(&e, x.params).unwrap_or(0.0))
        }).collect()
    };
    let slow = g.body.contains("@int");
    let params = x.params;
    let run = |e: &Expr, points: &[Vec<f64>]| -> Result<Vec<f64>, String> {
        let p = Program::compile_with(e, &refs, params)?;
        crate::expand::note_params(p.used_params());
        let cols: Vec<Vec<f64>> = (0..refs.len()).map(|i| points.iter().map(|q| q[i]).collect()).collect();
        let mut out = vec![0.0; points.len()];
        p.eval_batch_real(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
        // 場合の外は 0
        Ok(out.into_iter().map(|v| if v.is_nan() { 0.0 } else { v }).collect())
    };
    // 点ごとに積分する式は、点を減らす
    let (cols, n) = columns(&nodes, x.params, if slow { 40 } else { 200 })?;
    let mut inside: Vec<Vec<f64>> = (0..n).map(|k| cols.iter().map(|c| c[k]).collect()).collect();
    inside.retain(|p| p.iter().all(|v| v.is_finite()));
    let differs = |at: &Vec<f64>, a: f64, b: f64| Same::Differs(format!("{} では、この行は {}、決めた分布は {} です", place(g, at), short(a), short(b)));
    let far = |a: f64, b: f64| (a - b).abs() > 1e-6 * a.abs().max(b.abs()).max(1e-9);
    let mine = |x: &mut Expander, points: &[Vec<f64>]| if slow { crate::expand::isolated(|| direct(x, points)) } else { run(&own, points) };
    let (a, b) = (mine(x, &inside)?, run(&law, &inside)?);
    if let Some(k) = (0..inside.len()).find(|k| far(a[*k], b[*k])) {
        return Ok(differs(&inside[k], a[k], b[k]));
    }
    // 値の出ない所: 標本の範囲の外
    let discrete = nodes.iter().all(|q| super::super::expect::nodes(q).is_some_and(|n| n.iter().all(|n| atoms_of(n).is_some())));
    let mut outside = Vec::new();
    for i in 0..refs.len() {
        let (lo, hi) = inside.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[i]), h.max(p[i])));
        for d in [0.313, 1.271] {
            for v in [lo - d * (hi - lo).max(1.0), hi + d * (hi - lo).max(1.0)] {
                let mut p = inside.first().cloned().unwrap_or_default();
                if let Some(c) = p.get_mut(i) {
                    *c = if discrete { v.round() } else { v };
                    outside.push(p);
                }
            }
        }
    }
    let (a, b) = (mine(x, &outside)?, run(&law, &outside)?);
    match (0..outside.len()).find(|k| far(a[*k], b[*k])) {
        Some(_) if g.bare || below => Ok(Same::Inside),
        Some(k) => Ok(differs(&outside[k], a[k], b[k])),
        None => Ok(Same::Points(inside.len() + outside.len())),
    }
}

/// 名前 `name` の分布を決めた行どうしが食い違っていれば、その誤り
pub(in crate::views::random) fn clash(x: &mut Expander, name: &str) -> Result<(), String> {
    if CHECKING.get() {
        return Ok(());
    }
    let defs = current_defs();
    let lines = defs.views.lines();
    let mine: Vec<Given> = lines.iter().filter(|l| l.starts_with(CHECK)).filter_map(|l| Given::parse(l, CHECK)).filter(|g| g.names.iter().any(|n| unwritten(n) == name)).collect();
    if mine.is_empty() {
        return Ok(());
    }
    let key = timing::digest(&[&lines, &x.params]);
    let kept = KEPT.with(|k| k.borrow().iter().find(|e| e.0 == key && e.1 == name).map(|e| e.2.clone()));
    let why = kept.unwrap_or_else(|| {
        CHECKING.set(true);
        let why = mine.iter().find_map(|g| match crate::expand::isolated(|| all(|| compare(x, g))) {
            Ok(Same::Differs(t)) => Some(against(g, &t)),
            _ => None,
        });
        CHECKING.set(false);
        KEPT.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() > 64 {
                k.clear();
            }
            k.push((key, name.into(), why.clone()));
        });
        why
    });
    why.map_or(Ok(()), Err)
}

fn against(g: &Given, why: &str) -> String {
    let names = g.names.iter().map(|n| crate::expand::pretty_name(n)).collect::<Vec<_>>().join(", ");
    format!("{names} の分布を決める行が食い違っています: {why}。どちらが正しいかは決められないので、どちらかの行を消すか直してください")
}

fn check_row(row: &Row, g: &Given) -> Result<Shaped, String> {
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    CHECKING.set(true);
    let found = compare(&mut x, g);
    CHECKING.set(false);
    let mut s = Scene::default();
    let names = g.names.iter().map(|n| crate::expand::pretty_name(n)).collect::<Vec<_>>().join(", ");
    s.note(match found? {
        Same::Differs(why) => return Err(against(g, &why)),
        Same::Formula => format!("ほかの行で決めた {names} の分布と、同じ式です（真）"),
        Same::Points(n) => format!("ほかの行で決めた {names} の分布と、調べた {n} 個の点で同じ値です"),
        Same::Inside => format!("ほかの行で決めた {names} の分布と、値のある範囲では同じです（範囲の外では 0 なので、{} の範囲も書くと同じ式になります）", g.letters.join(", ")),
    });
    let body = placed(g, row.params);
    if g.kind == Kind::Mass {
        let (atoms, _) = listed(&mut x, g)?;
        let mut own = Scene::new(format!("{names} の確率"));
        own.notes = s.notes;
        points(row, &mut own, &atoms.at, &atoms.p);
        return Ok(Shaped::Scene(own));
    }
    Ok(match g.names.len() {
        1 => Shaped::Recast(format!("y= {body}"), s),
        2 => Shaped::Recast(body, s),
        _ => {
            let mut own = Scene::new(format!("{} の同時密度", names));
            own.notes = s.notes;
            Shaped::Scene(own)
        }
    })
}

// ---------------------------------------------------------------------------
// 文字の残った量だけの行
// ---------------------------------------------------------------------------

/// $F_X(t)$・$G_X(s)$・$M_X(t)$・$E[s^X]$ のように、決めていない文字が 1 つ残った量だけの行は、その文字を横軸にした曲線
fn lettered_row(row: &Row) -> Result<Option<Shaped>, String> {
    let defs = current_defs();
    if is_condition(row.source) || row.source.contains(['∼', '⇔']) || !mentions(row.source, &defs.views) {
        return Ok(None);
    }
    let taken = |n: &str| defs.get(n).is_some() || words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    let text = words::rewritten_row(row.source, &defs.views, &taken).unwrap_or_else(|| row.source.into());
    let Ok(e) = crate::parser::parse_with(&text, &crate::expand::names()) else { return Ok(None) };
    let Expr::Op { op, args } = &e else { return Ok(None) };
    if !matches!(op.as_str(), "pdf" | "pdfwithin" | "pdfgiven" | "prob" | "mean" | "var") {
        return Ok(None);
    }
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let names: Vec<String> = vars.iter().filter(|v| random_claim(&defs.views, v)).cloned().collect();
    vars.retain(|v| !names.contains(v) && !row.params.contains_key(v) && defs.get(v).is_none());
    let (v, second) = match vars.as_slice() {
        [v] => (v, None),
        // 2 つとも座標でない f_{U,V}(u,v) は、曲面
        [v, w] if [v, w].iter().all(|v| crate::equation::coord_index(v).is_none()) => (v, Some(w)),
        _ => return Ok(None),
    };
    let mut x = Expander::new(&defs, row.params);
    let values: Vec<Expr> = names.iter().map(|n| Expr::Var(n.clone())).collect();
    let Ok(nodes) = inner(&mut x, &values.iter().collect::<Vec<_>>()) else { return Ok(None) };
    let coordinate = crate::equation::coord_index(v).is_some();
    if nodes.is_empty() || coordinate && !nodes.iter().any(involved) {
        return Ok(None);
    }
    // とびとびの値の確率 p_X(k) は点
    if let ("pdf", [Expr::Num(1.0), Expr::Var(_), Expr::Var(_)], [node]) = (op.as_str(), args.as_slice(), nodes.as_slice()) {
        if super::super::expect::nodes(node).is_some_and(|n| !n.is_empty() && n.iter().all(|n| atoms_of(n).is_some())) {
            let mut found: Vec<(f64, f64)> = Vec::new();
            let own = super::super::expect::nodes(node).unwrap_or_default();
            if let [one] = own.as_slice() {
                for (a, p) in atoms_of(one).unwrap_or_default() {
                    let Some(v) = constant(&node.rewrite(&|n: &Expr| (n == one).then(|| num(a))), row.params) else { return Ok(None) };
                    match found.iter_mut().find(|f| (f.0 - v).abs() <= snap(v)) {
                        Some(f) => f.1 += p,
                        None => found.push((v, p)),
                    }
                }
                let (at, p): (Vec<Vec<f64>>, Vec<f64>) = found.into_iter().map(|(v, p)| (vec![v], p)).unzip();
                let mut s = Scene::new(format!("{} の確率（{} 個の値）", crate::expand::pretty_name(&names[0]), at.len()));
                points(row, &mut s, &at, &p);
                return Ok(Some(Shaped::Scene(s)));
            }
        }
    }
    let shown = crate::expand::pretty_name(v);
    let mut s = Scene::default();
    if let Some(w) = second {
        s.note(format!("x 軸は {shown}、y 軸は {}", crate::expand::pretty_name(w)));
        return Ok(Some(Shaped::Recast(renamed(&text, &[(v.clone(), "x".into()), (w.clone(), "y".into())]), s)));
    }
    if v != "x" {
        s.note(format!("横軸は {shown}"));
    }
    Ok(Some(Shaped::Recast(format!("y= {}", renamed(&text, &[(v.clone(), "x".into())])), s)))
}
