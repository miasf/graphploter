//! 座標に ∧・∨・⊕・¬ を使う行の絵（文書 32 の BA1）: 値があるのは座標が 0・1 の所だけなので、その点を全部調べて点で描く。
//!
//! - `x⊕y=1`: 式に合う点。`z=x∧y`・`y=¬x`: 残りの座標が値になる点
//! - 値の行（`z = f(x, y)`）は、値が 1 の点を ●、0 の点を ○ にして、値の札を付ける（色だけで分けない）
//! - 立方体の形の絵は、文書 32 の BA3（`views/cube.rs`）が受け持つ

use crate::equation::{coord_index, Plot, Space};
use crate::eval::{Params, Program};
use crate::exact::num::Rat;
use crate::parser::{Chain, Expr, Formula, Rel};
use crate::scene::{Label, Layer, Role, Scene, P3};

/// 1 行で調べる座標の数の上限（座標は x, y, z, w, w₂, … の 8 個まで）
const AXES: usize = 16;

/// 値の演算の引数に出る座標（元の座標の番号の順）
fn bits(exprs: &[&Expr], params: &Params, space: &Space) -> Vec<usize> {
    let out = std::cell::RefCell::new(Vec::new());
    for e in exprs {
        e.rewrite(&|x| {
            if super::is_boolean(x) {
                let mut vars = Vec::new();
                x.collect_vars(&mut vars);
                let mut out = out.borrow_mut();
                for k in vars.iter().filter(|v| !params.contains_key(*v)).filter_map(|v| coord_index(v)).filter(|k| *k < space.dims) {
                    if !out.contains(&k) {
                        out.push(k);
                    }
                }
                return Some(x.clone());
            }
            None
        });
    }
    let mut out = out.into_inner();
    out.sort_unstable();
    out
}

fn coordinates(exprs: &[&Expr], params: &Params, space: &Space) -> Vec<usize> {
    let mut vars = Vec::new();
    exprs.iter().for_each(|e| e.collect_vars(&mut vars));
    let mut out: Vec<usize> = vars.iter().filter(|v| !params.contains_key(*v)).filter_map(|v| coord_index(v)).filter(|k| *k < space.dims).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// 座標 k で調べる値: 演算の引数が k の 1 次式だけなら、それが 0・1 になる所（`x` は 0 と 1、`x−1` は 1 と 2）
fn candidates(exprs: &[&Expr], k: usize, params: &Params, space: &Space) -> Vec<f64> {
    let name = crate::equation::coord_name(k);
    let out = std::cell::RefCell::new(Vec::new());
    let add = |v: f64| {
        let v = crate::relation::order::snap(v);
        if v.is_finite() && !out.borrow().contains(&v) {
            out.borrow_mut().push(v);
        }
    };
    let arguments = |x: &Expr| {
        let Expr::Call(f, args) = x else { return None };
        if !super::is_op(*f) {
            return None;
        }
        for a in args {
            if a.uses_var(&name) && !super::uses(a) {
                let line = (coordinates(&[a], params, space) == [k]).then(|| Program::compile_with(a, &[&name], params).ok()).flatten().and_then(|p| {
                    let mut v = [0.0; 3];
                    p.eval_batch_real(&[&[0.0, 1.0, 2.0]], &mut v);
                    let slope = v[1] - v[0];
                    (slope != 0.0 && (v[2] - v[1] - slope).abs() < 1e-12).then_some((v[0], slope))
                });
                match line {
                    Some((b, a)) => [0.0, 1.0].iter().for_each(|t| add((t - b) / a)),
                    None => [0.0, 1.0].into_iter().for_each(add),
                }
            }
        }
        None
    };
    exprs.iter().for_each(|e| {
        e.rewrite(&arguments);
    });
    let mut out = out.into_inner();
    out.sort_by(f64::total_cmp);
    if out.is_empty() { vec![0.0, 1.0] } else { out }
}

/// 展開した関係の行（連立も）。座標に値の演算を使わなければ None
pub(crate) fn chains(chains: &[Chain], params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let exprs: Vec<&Expr> = chains.iter().flat_map(|c| &c.exprs).collect();
    if !exprs.iter().any(|e| super::uses(e)) {
        return Ok(None);
    }
    let free = bits(&exprs, params, space);
    // 組（媒介変数の点・ベクトル場）と、パラメータの定義は、今までの道
    if free.is_empty() || free.len() > AXES || exprs.iter().any(|e| matches!(e, Expr::Tuple(_) | Expr::List(..))) {
        return Ok(None);
    }
    let names: Vec<String> = (0..space.dims).map(crate::equation::coord_name).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let compile = |e: &Expr| -> Result<Program, String> {
        let p = Program::compile_with(e, &refs, params)?;
        crate::expand::note_params(p.used_params());
        Ok(p)
    };
    // 式だけの行は z = 式、`y = 式(x)` の形は残りの座標を式の値で決める
    let mut solved: Vec<(usize, Program)> = Vec::new();
    let mut checks: Vec<(Vec<Program>, Vec<Rel>)> = Vec::new();
    // z = 式 の行（式だけの行も）は、床の正方形の全部の点で: 式に出てこない横・奥の座標も 0・1 を調べる
    let vertical = crate::equation::coord_name(space.axes[2]);
    let mut free = free;
    if !free.contains(&space.axes[2]) && chains.iter().any(|c| c.rels.is_empty() || c.rels == [Rel::Eq] && c.exprs.iter().any(|e| matches!(e, Expr::Var(v) if *v == vertical))) {
        for k in &space.axes[..2] {
            if !free.contains(k) {
                free.push(*k);
            }
        }
        free.sort_unstable();
    }
    let mut known = free.clone();
    let mut height = None;
    for c in chains {
        if c.rels.is_empty() {
            if chains.len() > 1 {
                return Ok(None);
            }
            height = Some(space.axes[2]);
            if known.contains(&space.axes[2]) {
                return Ok(None);
            }
            solved.push((space.axes[2], compile(&c.exprs[0])?));
            continue;
        }
        let alone = |e: &Expr| if let Expr::Var(v) = e { coord_index(v).filter(|k| *k < space.dims && !known.contains(k)) } else { None };
        let explicit = match (c.exprs.as_slice(), c.rels.as_slice()) {
            ([l, r], [Rel::Eq]) => [(l, r), (r, l)].into_iter().find_map(|(a, b)| alone(a).filter(|_| coordinates(&[b], params, space).iter().all(|k| known.contains(k))).map(|k| (k, b))),
            _ => None,
        };
        match explicit {
            Some((k, e)) => {
                if k == space.axes[2] {
                    height = Some(k);
                }
                solved.push((k, compile(e)?));
                known.push(k);
            }
            None => checks.push((c.exprs.iter().map(&compile).collect::<Result<_, _>>()?, c.rels.clone())),
        }
    }
    if coordinates(&exprs, params, space).iter().any(|k| !known.contains(k)) {
        return Err("∧・∨・⊕・¬ の値の式と、ほかの座標の式が混ざった行は、z = … の形にするか、行を分けてください（値があるのは座標が 0・1 の点だけです）".into());
    }
    let tried: Vec<Vec<f64>> = free.iter().map(|k| candidates(&exprs, *k, params, space)).collect();
    let mut points = Vec::new();
    for code in 0..tried.iter().map(Vec::len).product::<usize>() {
        let mut p = vec![0.0; space.dims];
        let mut rest = code;
        for (i, k) in free.iter().enumerate().rev() {
            p[*k] = tried[i][rest % tried[i].len()];
            rest /= tried[i].len();
        }
        let eval = |prog: &Program, p: &[f64]| {
            let mut out = [f64::NAN];
            let at: Vec<[f64; 1]> = p.iter().map(|v| [*v]).collect();
            prog.eval_batch_real(&at.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), &mut out);
            out[0]
        };
        for (k, prog) in &solved {
            p[*k] = eval(prog, &p);
        }
        let holds = checks.iter().all(|(progs, rels)| {
            let v: Vec<f64> = progs.iter().map(|q| eval(q, &p)).collect();
            rels.iter().enumerate().all(|(i, r)| {
                let (a, b) = (v[i], v[i + 1]);
                let near = (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()));
                match r {
                    Rel::Eq => near,
                    Rel::Lt => a < b && !near,
                    Rel::Le => a < b || near,
                    Rel::Gt => a > b && !near,
                    Rel::Ge => a > b || near,
                }
            })
        });
        if holds && p.iter().all(|v| v.is_finite()) {
            points.push(p);
        }
    }
    Ok(Some(scene(points, height, space)))
}

/// 論理式の行（`x⊕y=1 ∨ x=0`）。座標に値の演算を使い、出てくる座標が全部 0・1 の値のときだけ
pub(crate) fn formula(f: &Formula, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    // 名前だけの行は、その定義
    if let Formula::Set(crate::parser::SetE::Named(n)) = f {
        return match crate::expand::set_def(n) {
            Some(set @ crate::parser::SetE::Builder { .. }) => formula(&Formula::Set(set), params, space),
            _ => Ok(None),
        };
    }
    // 範囲を書いていない集合 {(x,y) ∣ x⊕y=1}（範囲のあるものは、今までの有限集合の道）
    if let Formula::Set(set @ crate::parser::SetE::Builder { point, cond }) = f {
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        let ranged = parts.iter().any(|p| matches!(p, Formula::In(e, _) if e == point));
        if !ranged && super::finite::uses_logic(f, params) {
            let Some(items) = super::finite::listed(set, params) else { return Ok(None) };
            return Ok(Some(scene(items.into_iter().map(|mut p| { p.resize(space.dims.max(p.len()), 0.0); p }).collect(), None, space)));
        }
        return Ok(None);
    }
    let exprs = std::cell::RefCell::new(Vec::new());
    f.rewrite_exprs(&|e| {
        if !matches!(e, Expr::Cond(_)) {
            exprs.borrow_mut().push(e.clone());
        }
        Some(e.clone())
    });
    let exprs: Vec<Expr> = exprs.into_inner().iter().filter_map(|e| crate::expand::expand(e, params).ok()).collect();
    let refs: Vec<&Expr> = exprs.iter().collect();
    if !refs.iter().any(|e| super::uses(e)) {
        return Ok(None);
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    let used: Vec<usize> = free.iter().filter(|v| !params.contains_key(*v)).filter_map(|v| coord_index(v)).filter(|k| *k < space.dims).collect();
    let mut on = bits(&refs, params, space);
    on.retain(|k| used.contains(k));
    if on.is_empty() || on.len() > AXES {
        return Ok(None);
    }
    // ほかの座標は、「かつ」でつないだ z = 式 で決まるときだけ（x∧y=1 ∧ z=0）
    let mut parts = Vec::new();
    crate::relation::conjuncts(f, &mut parts);
    let mut solved: Vec<(usize, Expr)> = Vec::new();
    for p in &parts {
        let Formula::Chain(c) = p else { continue };
        let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { continue };
        for (a, b) in [(l, r), (r, l)] {
            let Expr::Var(v) = a else { continue };
            let Some(k) = coord_index(v).filter(|k| used.contains(k) && !on.contains(k) && !solved.iter().any(|s| s.0 == *k)) else { continue };
            if coordinates(&[b], params, space).iter().all(|j| on.contains(j) || solved.iter().any(|s| s.0 == *j)) {
                solved.push((k, b.clone()));
                break;
            }
        }
    }
    if used.iter().any(|k| !on.contains(k) && !solved.iter().any(|s| s.0 == *k)) {
        return Err("∧・∨・⊕・¬ の値の式と、ほかの座標の条件が混ざった行は、行を分けてください（値があるのは座標が 0・1 の点だけです）".into());
    }
    let mut points = Vec::new();
    let mut t = super::finite::Truth::new(params);
    for code in 0..1usize << on.len() {
        let mut p = vec![0.0; space.dims];
        let mut env = Vec::new();
        for (i, k) in on.iter().enumerate() {
            let one = code >> (on.len() - 1 - i) & 1 == 1;
            p[*k] = f64::from(u8::from(one));
            env.push((crate::equation::coord_name(*k), if one { Rat::ONE } else { Rat::ZERO }));
        }
        let mut known = true;
        for (k, e) in &solved {
            match t.value_at(&env, e) {
                Some(v) => {
                    p[*k] = v.to_f64().value();
                    env.push((crate::equation::coord_name(*k), v));
                }
                None => known = false,
            }
        }
        if !known {
            return Ok(None);
        }
        match t.at(env, f) {
            Ok(true) => points.push(p),
            Ok(false) => {}
            // 分数で計算できない条件は、今までの道
            Err(_) => return Ok(None),
        }
    }
    crate::expand::note_params(&t.used);
    Ok(Some(scene(points, None, space)))
}

/// 点の絵。`height` は値を高さにした座標
fn scene(points: Vec<Vec<f64>>, height: Option<usize>, space: &Space) -> Plot {
    let place = |p: &[f64]| -> P3 {
        let mut out = space.view_rows().map(|(c, k)| c + k.iter().zip(p).map(|(k, v)| if *k == 0.0 { 0.0 } else { k * v }).sum::<f64>());
        if space.flat_slice || crate::equation::flat_view() {
            out[2] = 0.0;
        }
        out
    };
    let mut s = Scene::new(match points.len() {
        0 => "0・1 の値で調べた点に、合うものはありません".to_string(),
        n => format!("0・1 の値の {n} 点"),
    });
    // 代数の行が一覧にあれば、⚙「読む代数」を出す（文書 32 の BA2）
    if crate::algebra::listed() {
        s.feature = "algebra";
    }
    // 定義の行の種類の文は「f の定義」なので、点で描いたことを注に
    if crate::expand::def_line().is_some() {
        crate::expand::add_note(&s.kind);
    }
    match height {
        Some(k) => {
            for (role, zero) in [(Role::Closed, false), (Role::Open, true)] {
                let at: Vec<P3> = points.iter().filter(|p| (p[k] == 0.0) == zero).map(|p| place(p)).collect();
                if !at.is_empty() {
                    s.point(Layer::new(role, &at));
                }
            }
            s.labels = points.iter().map(|p| Label { at: place(p), text: crate::equation::format_number(p[k]), role: Role::Main }).collect();
        }
        None if !points.is_empty() => {
            s.point(Layer::new(Role::Main, &points.iter().map(|p| place(p)).collect::<Vec<_>>()));
        }
        None => {}
    }
    Plot::Scene(Box::new(s))
}
