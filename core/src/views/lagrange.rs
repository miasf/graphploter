//! 未定乗数の行 $\nabla f=\lambda\nabla g,\ g(x,y)=0$（文書 36 の RG2）: 条件の曲線・曲面の上で、$\nabla f$ が $\nabla g$ と平行になる点と $\lambda$。
//!
//! - 乗数はスライダーでも決めた数でもない文字（$\lambda$・$\mu$）。スライダーなら、行は今までどおり $\nabla f=\lambda\nabla g$ の連立方程式
//! - $\nabla f-\lambda\nabla g=0$ の形・条件 2 つの $\nabla f=\lambda\nabla g+\mu\nabla h$ も読む。条件は `g=0`（関数の名前だけ）・`g(x,y)=1`・`x^2+y^2=1`
//! - 乗数を消した式（∇f と ∇g の 2 次の小行列式 = 0。条件 2 つなら 3 次）と条件の連立方程式を解く。多項式ならグレブナー基底で実数の解の全体
//!   （[`crate::groebner::solve_exact`]・[`crate::groebner::solve`]）、ほかは表示範囲の中から始めるニュートン法で、全部とは言わない
//! - ∇g = 0 の点では $\lambda$ が決まらない。そういう点は数えず、あることを注に書く
//! - 図: 条件の曲線は今までの道、上に点・点を通る f の等高線・点での ∇f と ∇g の矢印

use num_complex::Complex64;

use super::{split_args, Row, Shaped};
use crate::diff::{diff, mul, sub};
use crate::eval::{as_real, Program};
use crate::exact::term::Term;
use crate::forms::{self, Book};
use crate::parser::{tokenize, Expr, Tok};
use crate::scene::{Arrow, Layer, Role, Scene, BREAK, P3};

const NAMES: [&str; 3] = ["x", "y", "z"];
/// ニュートン法の始めの点の、1 つの向きの数（2 変数・3 変数）
const STARTS: [usize; 2] = [24, 9];

/// ∇ の項 1 つ: 乗数の文字（無ければ ∇f）・係数の文・関数の名前
struct Grad {
    multiplier: Option<String>,
    coef: String,
    of: String,
}

struct Problem {
    f: Grad,
    gs: Vec<Grad>,
    /// 条件の「左 − 右」の文
    conditions: Vec<String>,
    dims: usize,
}

/// 点 1 つ
struct Found {
    at: Vec<f64>,
    exact: Option<Vec<Term>>,
    /// 乗数の文（根号で書けるものは、その形）
    shown: Vec<String>,
    /// f の値の文
    value: String,
}

/// 等式の片側の、∇ の項の並び。`0` なら空。∇ の無い項があれば None
fn gradients(text: &str, sign: f64, book: &Book, row: &Row) -> Option<Vec<Grad>> {
    let toks: Vec<(Tok, usize)> = tokenize(text).ok()?.into_iter().map(|t| (t.tok, t.pos)).filter(|t| t.0 != Tok::Eof).collect();
    if matches!(toks.as_slice(), [(Tok::Num(z), _)] if *z == 0.0) {
        return Some(Vec::new());
    }
    let chars: Vec<char> = text.chars().collect();
    let slice = |k: usize| -> String { chars[toks[k].1..toks.get(k + 1).map_or(chars.len(), |t| t.1)].iter().collect::<String>() };
    let mut out = Vec::new();
    let mut k = 0;
    while k < toks.len() {
        let mut s = sign;
        while let Some((Tok::Plus | Tok::Minus, _)) = toks.get(k) {
            if toks[k].0 == Tok::Minus {
                s = -s;
            }
            k += 1;
        }
        let (mut multiplier, mut coef) = (None, vec![format!("({s})")]);
        let mut depth = 0;
        loop {
            match &toks.get(k)?.0 {
                Tok::Op(o) if o == "grad" && depth == 0 => break,
                Tok::Var(v) if depth == 0 && free(v, book, row) => {
                    if multiplier.replace(v.clone()).is_some() {
                        return None;
                    }
                }
                Tok::Star if depth == 0 => {}
                Tok::Plus | Tok::Minus | Tok::Op(_) | Tok::Rel(_) if depth == 0 => return None,
                t => {
                    depth += i32::from(*t == Tok::LParen) - i32::from(*t == Tok::RParen);
                    coef.push(slice(k));
                }
            }
            k += 1;
        }
        let Some((Tok::Var(of), _)) = toks.get(k + 1) else { return None };
        let args = book.sides(of)?.0;
        k += 2;
        // ∇f(x,y) と、引数を書いてもよい
        if toks.get(k).is_some_and(|t| t.0 == Tok::LParen) {
            let n = args.len();
            let same = (0..n).all(|i| toks.get(k + 1 + 2 * i).is_some_and(|t| t.0 == Tok::Var(args[i].into()))) && toks.get(k + 2 * n).is_some_and(|t| t.0 == Tok::RParen);
            if !same {
                return None;
            }
            k += 2 * n + 1;
        }
        if !matches!(toks.get(k).map(|t| &t.0), None | Some(Tok::Plus | Tok::Minus)) {
            return None;
        }
        out.push(Grad { multiplier, coef: coef.join(" "), of: of.clone() });
    }
    Some(out)
}

/// 乗数になる文字: スライダー・定義・座標でない名前
fn free(v: &str, book: &Book, row: &Row) -> bool {
    !row.params.contains_key(v) && book.sides(v).is_none() && crate::equation::coord_index(v).is_none() && !crate::expand::is_defined(v)
}

fn read(row: &Row, book: &Book) -> Result<Option<Problem>, String> {
    let Some(parts) = split_args(row.source) else { return Ok(None) };
    let (mut main, mut rest) = (Vec::new(), Vec::new());
    for p in &parts {
        if p.text.contains("@grad") { main.push(&p.text) } else { rest.push(&p.text) }
    }
    let [main] = main[..] else { return Ok(None) };
    let halves: Vec<&str> = main.split('=').collect();
    let [l, r] = halves[..] else { return Ok(None) };
    let (Some(mut all), Some(right)) = (gradients(l, 1.0, book, row), gradients(r, -1.0, book, row)) else { return Ok(None) };
    all.extend(right);
    let (fs, gs): (Vec<Grad>, Vec<Grad>) = all.into_iter().partition(|g| g.multiplier.is_none());
    let Ok([f]) = <[Grad; 1]>::try_from(fs) else { return Ok(None) };
    if gs.is_empty() {
        return Ok(None);
    }
    let args = |g: &Grad| book.sides(&g.of).map_or(Vec::new(), |s| s.0);
    let dims = args(&f).len();
    if !(2..=3).contains(&dims) || std::iter::once(&f).chain(&gs).any(|g| args(g) != NAMES[..dims]) {
        return Ok(None);
    }
    let multiplier = gs[0].multiplier.as_deref().map(crate::expand::screen_name).unwrap_or_default();
    if rest.is_empty() {
        let g = &gs[0].of;
        return Err(format!("未定乗数の点には、条件の式も並べてください（例: ∇{} = {multiplier}∇{g}, {g} = 0）", f.of));
    }
    if gs.len() >= dims || rest.len() != gs.len() {
        return Err(format!("∇ の式の乗数（{} 個）と、条件の式（{} 個）を同じ数にしてください", gs.len(), rest.len()));
    }
    let mut conditions = Vec::new();
    for c in rest {
        let halves: Vec<&str> = c.split('=').collect();
        let [l, r] = halves[..] else { return Ok(None) };
        if c.contains(['<', '>', '≠', '∈', '∧']) {
            return Ok(None);
        }
        // 関数の名前だけの `g=0` は g(x,y)=0
        let open = |s: &str| {
            let name = super::unwritten(s.trim());
            match book.sides(&name) {
                Some((a, _)) if a.len() == dims && super::written(&name) == s.trim() => format!("{}({})", s.trim(), a.join(",")),
                _ => s.trim().to_string(),
            }
        };
        conditions.push(format!("{}-({})", open(l), open(r)));
    }
    Ok(Some(Problem { f, gs, conditions, dims }))
}

fn det3(m: [[&Expr; 3]; 3]) -> Expr {
    let two = |a: usize, b: usize| sub(mul(m[1][a].clone(), m[2][b].clone()), mul(m[1][b].clone(), m[2][a].clone()));
    crate::diff::add(sub(mul(m[0][0].clone(), two(1, 2)), mul(m[0][1].clone(), two(0, 2))), mul(m[0][2].clone(), two(0, 1)))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains("@grad") || !row.source.contains('=') {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let book = Book::new(defs.views.lines(), row.params);
    let Some(p) = read(row, &book)? else { return Ok(Shaped::No) };
    forms::note_names(row.source, &defs.views.lines(), row.params);
    let vars = &NAMES[..p.dims];
    let call = |g: &Grad| format!("{}*{}({})", g.coef, super::written(&g.of), vars.join(","));
    let one = |text: &str| -> Result<Expr, String> { row.exprs(text)?.into_iter().next().ok_or_else(|| "式を読めません".into()) };
    let grad = |e: &Expr| vars.iter().map(|v| diff(e, v)).collect::<Result<Vec<_>, _>>();
    let f = one(&call(&p.f))?;
    let plain_f = one(&format!("{}({})", super::written(&p.f.of), vars.join(",")))?;
    let df = grad(&f)?;
    let dgs = p.gs.iter().map(|g| grad(&one(&call(g))?)).collect::<Result<Vec<_>, String>>()?;
    let conditions = p.conditions.iter().map(|c| one(c)).collect::<Result<Vec<_>, _>>()?;
    // 乗数を消した式
    let mut eqs: Vec<Expr> = Vec::new();
    match (dgs.as_slice(), p.dims) {
        ([g], d) => {
            for i in 0..d {
                for j in i + 1..d {
                    eqs.push(sub(mul(df[i].clone(), g[j].clone()), mul(df[j].clone(), g[i].clone())));
                }
            }
        }
        ([g, h], 3) => eqs.push(det3([[&df[0], &df[1], &df[2]], [&g[0], &g[1], &g[2]], [&h[0], &h[1], &h[2]]])),
        _ => return Ok(Shaped::No),
    }
    let names: Vec<String> = p.gs.iter().filter_map(|g| g.multiplier.as_deref().map(crate::expand::screen_name)).collect();
    let g_names = p.gs.iter().map(|g| crate::expand::screen_name(&g.of)).collect::<Vec<_>>().join("・∇");
    let f_name = crate::expand::screen_name(&p.f.of);
    let shown = if p.conditions.len() == 1 { format!("{}=0", p.conditions[0]) } else { p.conditions.iter().map(|c| format!("{c}=0")).collect::<Vec<_>>().join(",") };
    // どの点でも平行（f が条件の式だけで決まる）
    if eqs.iter().all(crate::exact_zero::is_zero) {
        crate::expand::add_note(&format!("未定乗数: どの点でも ∇{f_name} と ∇{g_names} が平行なので、条件の上のすべての点が候補です（1 点には決まりません）"));
        return Ok(Shaped::Rewrite(shown));
    }
    eqs.extend(conditions.iter().cloned());
    let budget = crate::exact::Budget::new(2_000_000);
    let value = |t: &Term| crate::exact::ball::value(t, 64).map(|b| b.to_f64().0).ok();
    let exact = crate::groebner::solve_exact(&eqs, vars, row.params, &budget).and_then(|v| v.into_iter().map(|t| Some((t.iter().map(value).collect::<Option<Vec<f64>>>()?, Some(t)))).collect::<Option<Vec<_>>>());
    let whole = exact.or_else(|| crate::groebner::solve(&eqs, vars, row.params).map(|v| v.into_iter().map(|q| (q[..p.dims].to_vec(), None)).collect()));
    let all = whole.is_some();
    let program = |e: &Expr| row.compile(e, vars);
    let compile = |es: &[Expr]| es.iter().map(program).collect::<Result<Vec<_>, _>>();
    let points: Vec<(Vec<f64>, Option<Vec<Term>>)> = match whole {
        Some(v) => v,
        None => newton(&compile(&eqs)?, &eqs.iter().map(|e| grad(e).and_then(|g| compile(&g))).collect::<Result<Vec<_>, _>>()?, &row.view, p.dims).into_iter().map(|q| (q, None)).collect(),
    };
    let f_p = program(&plain_f)?;
    let (df_p, dg_p) = (compile(&df)?, dgs.iter().map(|g| compile(g)).collect::<Result<Vec<_>, _>>()?);
    let mut found: Vec<Found> = Vec::new();
    let mut singular: Vec<Vec<f64>> = Vec::new();
    for (at, exact) in points {
        let a: Vec<f64> = df_p.iter().map(|q| eval(q, &at)).collect();
        let bs: Vec<Vec<f64>> = dg_p.iter().map(|g| g.iter().map(|q| eval(q, &at)).collect()).collect();
        let lambda = multipliers(&a, &bs);
        if let (false, Some(l)) = (all, &lambda) {
            if !balanced(&df_p, &at, &a, &bs, l) {
                continue;
            }
        }
        match lambda {
            Some(lambda) => {
                let mut shown: Vec<String> = lambda.iter().map(|v| number(*v)).collect();
                if let ([g], Some(t)) = (dgs.as_slice(), &exact) {
                    let k = (0..p.dims).max_by(|i, j| bs[0][*i].abs().total_cmp(&bs[0][*j].abs())).unwrap_or(0);
                    let ratio = value_at(&df[k], vars, t, row.params).zip(value_at(&g[k], vars, t, row.params)).map(|(a, b)| crate::exact::term::neg(crate::exact::term::div(a, b)));
                    if let Some(s) = ratio.and_then(|r| written(&r, lambda[0])) {
                        shown[0] = s;
                    }
                }
                let v = eval(&f_p, &at);
                let value = exact.as_ref().and_then(|t| value_at(&plain_f, vars, t, row.params)).and_then(|t| written(&t, v)).unwrap_or_else(|| number(v));
                found.push(Found { at, exact, shown, value });
            }
            None => singular.push(at),
        }
    }
    let kind = scene_kind(&p, &found, all, &names, &f_name);
    let mut s = Scene::new(kind);
    if !singular.is_empty() {
        let at = singular.iter().map(|q| text_of(q, None)).collect::<Vec<_>>().join("、");
        s.note(format!("{at} では ∇{g_names} が 0 か平行で、乗数が決まりません。{f_name} の最大・最小を探すときは、この点も別に比べてください"));
    }
    crate::expand::add_note(&s.kind);
    if row.draw {
        draw(row, &mut s, &p, &found, &f_p, &grad(&plain_f).and_then(|g| compile(&g))?, &p.gs.iter().map(|g| grad(&one(&format!("{}({})", super::written(&g.of), vars.join(",")))?).and_then(|g| compile(&g))).collect::<Result<Vec<_>, String>>()?);
    }
    Ok(Shaped::Recast(shown, s))
}

fn eval(p: &Program, at: &[f64]) -> f64 {
    let cols: Vec<[f64; 1]> = at.iter().map(|v| [*v]).collect();
    let refs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = [Complex64::new(0.0, 0.0)];
    p.eval_batch(&refs, &mut out);
    as_real(out[0])
}

/// 式に点の厳密な値を入れた値
fn value_at(e: &Expr, vars: &[&str], at: &[Term], params: &crate::eval::Params) -> Option<Term> {
    let defs = crate::expand::current_defs();
    let mut c = crate::exact::convert::Converter::new(&defs, params);
    c.term_with(vars.iter().map(|v| v.to_string()).zip(at.iter().cloned()).collect(), e).ok()
}

/// 厳密な値の、文の中の形（小数の値 `v` と合うことを確かめてから）
fn written(t: &Term, v: f64) -> Option<String> {
    let t = crate::exact::vanish::simple(t, &Default::default());
    let b = crate::exact::ball::value(&t, 64).ok()?.to_f64().0;
    ((b - v).abs() <= 1e-9 * (1.0 + v.abs())).then(|| crate::exact::plain::text(&t)).flatten()
}

fn number(v: f64) -> String {
    crate::critical::num_text(v)
}

fn text_of(at: &[f64], exact: Option<&[Term]>) -> String {
    let parts: Vec<String> = at.iter().enumerate().map(|(k, v)| exact.and_then(|t| crate::exact::plain::text(&t[k])).unwrap_or_else(|| number(*v))).collect();
    format!("({})", parts.join(", "))
}

/// a + Σ λ_i b_i = 0 の λ（b が 0 か平行なら None）
fn multipliers(a: &[f64], bs: &[Vec<f64>]) -> Option<Vec<f64>> {
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>();
    let size = |x: &[f64]| dot(x, x);
    let big = 1e-9 * (1.0 + size(a)).sqrt();
    match bs {
        [b] => (size(b).sqrt() > big).then(|| vec![-dot(a, b) / size(b)]),
        [b, c] => {
            let (bb, bc, cc) = (size(b), dot(b, c), size(c));
            let d = bb * cc - bc * bc;
            (d > 1e-12 * (1.0 + bb * cc)).then(|| {
                let (p, q) = (-dot(a, b), -dot(a, c));
                vec![(p * cc - q * bc) / d, (q * bb - p * bc) / d]
            })
        }
        _ => None,
    }
}

/// ニュートン法で見つけた点で、本当に $\nabla f=\sum\lambda_i\nabla g_i$ か。$f=e^{xy}$ の遠くのように $\nabla f$ がとても小さいだけの所でも、
/// 差は 0 に見える。残りを $\nabla f$ の大きさと比べ、$\nabla f=0$ の点は、近くの点より桁違いに小さいことで見分ける
fn balanced(df: &[Program], at: &[f64], a: &[f64], bs: &[Vec<f64>], lambda: &[f64]) -> bool {
    let size = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let rest: Vec<f64> = (0..a.len()).map(|k| a[k] + bs.iter().zip(lambda).map(|(b, l)| l * b[k]).sum::<f64>()).collect();
    if size(&rest) <= 1e-6 * size(a) {
        return true;
    }
    let near = (0..at.len()).flat_map(|k| [-1.0, 1.0].map(|way| (k, way))).map(|(k, way)| {
        let mut q = at.to_vec();
        q[k] += way * 1e-3 * (1.0 + q[k].abs());
        size(&df.iter().map(|p| eval(p, &q)).collect::<Vec<_>>())
    });
    size(a) <= 1e-6 * near.filter(|v| v.is_finite()).fold(0.0, f64::max)
}

/// 表示範囲の格子の点から始めるニュートン法（最小二乗の歩み）で、eqs = 0 の点を探す
fn newton(eqs: &[Program], jac: &[Vec<Program>], view: &[f64; 6], dims: usize) -> Vec<Vec<f64>> {
    let n = STARTS[dims - 2];
    let mut out: Vec<Vec<f64>> = Vec::new();
    let size = (view[1] - view[0]).abs().max(1e-300);
    for start in 0..n.pow(dims as u32) {
        let mut q: Vec<f64> = (0..dims).map(|k| view[2 * k] + (view[2 * k + 1] - view[2 * k]) * ((start / n.pow(k as u32) % n) as f64 + 0.437) / n as f64).collect();
        let mut done = false;
        for _ in 0..40 {
            let r: Vec<f64> = eqs.iter().map(|e| eval(e, &q)).collect();
            let j: Vec<Vec<f64>> = jac.iter().map(|g| g.iter().map(|e| eval(e, &q)).collect()).collect();
            let mut a = vec![vec![0.0; dims + 1]; dims];
            for (g, v) in j.iter().zip(&r) {
                for x in 0..dims {
                    for y in 0..dims {
                        a[x][y] += g[x] * g[y];
                    }
                    a[x][dims] -= g[x] * v;
                }
            }
            let Some(d) = solve(a) else { break };
            q.iter_mut().zip(&d).for_each(|(q, d)| *q += d);
            let step = d.iter().map(|d| d * d).sum::<f64>().sqrt();
            if !step.is_finite() || q.iter().any(|v| !v.is_finite() || v.abs() > 1e6) {
                break;
            }
            if step < 1e-12 * (1.0 + q.iter().map(|v| v.abs()).fold(0.0, f64::max)) {
                done = true;
                break;
            }
        }
        let inside = (0..dims).all(|k| q[k] >= view[2 * k] && q[k] <= view[2 * k + 1]);
        if !done || !inside || eqs.iter().any(|e| eval(e, &q).abs() > 1e-8 || eval(e, &q).is_nan()) {
            continue;
        }
        if !out.iter().any(|o| o.iter().zip(&q).all(|(a, b)| (a - b).abs() < 1e-6 * size)) {
            out.push(q);
        }
    }
    out.sort_by(|a, b| a.iter().zip(b).map(|(x, y)| if (x - y).abs() < 1e-9 { std::cmp::Ordering::Equal } else { x.total_cmp(y) }).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// 拡大係数行列の掃き出し
fn solve(mut a: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = a.len();
    for c in 0..n {
        let p = (c..n).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs()))?;
        if !(a[p][c].abs() > 1e-14) {
            return None;
        }
        a.swap(c, p);
        for r in 0..n {
            if r != c {
                let k = a[r][c] / a[c][c];
                for j in c..=n {
                    a[r][j] -= k * a[c][j];
                }
            }
        }
    }
    Some((0..n).map(|k| a[k][n] / a[k][k]).collect())
}

fn scene_kind(p: &Problem, found: &[Found], all: bool, names: &[String], f: &str) -> String {
    let what = if p.dims == 2 { "条件の曲線" } else if p.gs.len() == 2 { "条件の曲線（空間）" } else { "条件の曲面" };
    if found.is_empty() {
        return if all { format!("未定乗数: {what}に、{} の決まる点はありません", names.join("・")) } else { format!("未定乗数: 表示範囲の中では、{} の決まる点が見つかりませんでした（無いとは言い切れません）", names.join("・")) };
    }
    let list = found
        .iter()
        .take(6)
        .map(|q| {
            let l = names.iter().zip(&q.shown).map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join(", ");
            format!("{} で {l}、{f} = {}", text_of(&q.at, q.exact.as_deref()), q.value)
        })
        .collect::<Vec<_>>()
        .join("／");
    let more = if found.len() > 6 { format!("／ほか {} 点", found.len() - 6) } else { String::new() };
    let level = if p.dims == 2 { "等高線" } else { "等位面" };
    if all {
        format!("未定乗数: {what}に {f} の{level}が接する {} 点: {list}{more}", found.len())
    } else {
        format!("未定乗数: {what}に {f} の{level}が接する点を、表示範囲の中で {} 点見つけました（ほかにもあるかもしれません）: {list}{more}", found.len())
    }
}

fn draw(row: &Row, s: &mut Scene, p: &Problem, found: &[Found], f: &Program, df: &[Program], dgs: &[Vec<Program>]) {
    if p.dims == 2 {
        let (m, [x0, x1, y0, y1, ..]) = (if row.coarse { 60 } else { 200 }, row.view);
        let line = |a: f64, b: f64| -> Vec<f64> { (0..=m).map(|k| a + (b - a) * k as f64 / m as f64).collect() };
        let (xs, ys) = (line(x0, x1), line(y0, y1));
        let mut grid = Vec::with_capacity(xs.len() * ys.len());
        for y in &ys {
            let mut out = vec![0.0; xs.len()];
            f.eval_batch_real(&[&xs, &vec![*y; xs.len()]], &mut out);
            grid.extend(out);
        }
        let mut levels: Vec<f64> = Vec::new();
        for q in found {
            let v = eval(f, &q.at);
            if v.is_finite() && !levels.iter().any(|l| (l - v).abs() <= 1e-9 * (1.0 + v.abs())) {
                levels.push(v);
            }
        }
        for level in levels.iter().take(8) {
            let mut points: Vec<P3> = Vec::new();
            for q in super::steps::contour(&xs, &ys, &grid, *level) {
                points.push(row.place(&q));
                if points.len() % 3 == 2 {
                    points.push(BREAK);
                }
            }
            if !points.is_empty() {
                s.line(Layer::new(Role::Aux, &points).named(&format!("{} = {}", crate::expand::screen_name(&p.f.of), number(*level))));
            }
        }
    }
    let points: Vec<P3> = found.iter().map(|q| row.place(&q.at)).collect();
    if points.is_empty() {
        return;
    }
    s.point(Layer::new(Role::Result, &points).named("∇ が平行な点"));
    // 矢印の長さ: いちばん長いものを、画面の 1/8 に（∇f と ∇g は別々の縮尺）
    let gradient = |g: &[Program], at: &[f64]| -> Vec<f64> { g.iter().map(|p| eval(p, at)).collect() };
    let length = |v: &[f64]| v.iter().map(|c| c * c).sum::<f64>().sqrt();
    let wide = (row.view[1] - row.view[0]) / 8.0;
    for (tone, (g, name, scale)) in std::iter::once((df, &p.f.of, 1.0)).chain(dgs.iter().zip(&p.gs).map(|(g, n)| (g.as_slice(), &n.of, 0.62))).enumerate() {
        let vs: Vec<Vec<f64>> = found.iter().map(|q| gradient(g, &q.at)).collect();
        let longest = vs.iter().map(|v| length(v)).filter(|l| l.is_finite()).fold(0.0, f64::max);
        if longest <= 0.0 {
            continue;
        }
        for (k, (q, v)) in found.iter().zip(&vs).enumerate() {
            if !(length(v) > 1e-9 * longest) {
                continue;
            }
            let to: Vec<f64> = q.at.iter().zip(v).map(|(a, c)| a + c / longest * wide * scale).collect();
            let tag = if k == 0 { format!("∇{}", crate::expand::screen_name(name)) } else { String::new() };
            s.arrows.push(Arrow { role: Role::Main, tone: tone as u8 + 1, from: row.place(&q.at), to: row.place(&to), tag });
        }
    }
}
