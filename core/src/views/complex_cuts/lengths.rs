//! 写像 $\varphi$ から引き戻した計量 $g_{ij}=\partial_i\varphi\cdot\partial_j\varphi$ の長さ・等式・両端を結ぶ測地線。
//!
//! | 書き方 | 中身 |
//! |---|---|
//! | $\int_a^b\sqrt{\sum_{i,j}g_{ij}\dot x^i\dot x^j}\,dt$（和の記号の無い書き方・$g_{ij}(x(t))\dot x^i(t)\dot x^j(t)$ も） | $\dot x^\top g\,\dot x$ を成分で書いた積分に直す |
//! | $\lVert dF\rVert^2=(1+4\lvert z\rvert^2)\lvert dz\rvert^2$・$F^*g=\dots$・$ds^2=\dots$ | $\sum_k\lvert F_k'(z)\rvert^2$ と $\lvert dz\rvert^2$ の係数の恒等式に直す |
//! | $\operatorname{geodesic}(\varphi,p,q)$・$\nabla_{\dot c}\dot c=0,\ c(0)=p,\ c(1)=q$ | 両端を決めた測地線の数値の解と、媒介平面の線分の長さ |
//!
//! 測地線は、点の列のエネルギー $\sum\lVert\varphi(p_{k+1})-\varphi(p_k)\rVert^2$ の停留点を、線分から始めるガウス・ニュートン法で求める。
//! 点の数を変えた 3 つの長さが合うときだけ答え、近似と書く。始めの線分の近くの解なので、最短とは言わない

use super::{keep, Drawn, Picture};
use crate::complex_rows::{Page, Told};
use crate::eval::{Params, Program};
use crate::parser::{BinOp, Constant, Expr};
use crate::views::set_of_sets::{matching, name_of, split};
use crate::views::written;
use num_complex::Complex64 as C;

type Row = Option<(String, Told)>;

fn inner(t: &str) -> Option<(&str, &str)> {
    let e = matching(t).filter(|_| t.starts_with('('))?;
    Some((&t[1..e], &t[e + 1..]))
}

/// 組 `(a,b)` の成分の文
fn parts(t: &str) -> Option<Vec<String>> {
    let (a, rest) = inner(t.trim())?;
    let v: Vec<String> = split(a, |c| c == ',').into_iter().map(str::to_string).collect();
    (rest.trim().is_empty() && v.len() > 1).then_some(v)
}

/// 文の中の文字 `from` を、式の文に（同時に）
pub(crate) fn put(text: &str, from: &[(String, String)]) -> Option<String> {
    let s = crate::generic::Scan::new(text)?;
    let mut out = String::new();
    for k in 0..s.len_tokens() {
        let own = match s.tok(k) {
            Some(crate::parser::Tok::Var(v)) => from.iter().find(|x| x.0 == *v).map(|x| format!("({})", x.1)),
            _ => None,
        };
        out.push_str(&own.unwrap_or_else(|| s.chars(s.start(k), s.end(k))));
        // 字句の間の空白は残す
        let next = if k + 1 < s.len_tokens() { s.start(k + 1) } else { s.len() };
        out.push_str(&s.chars(s.end(k), next));
    }
    Some(out)
}

pub(super) fn row(page: &Page, line: &str) -> Result<Row, String> {
    if line.contains("eodesic") || line.starts_with("@bdiff(") || line.contains("{Gamma}_(") && line.contains("(0)=") {
        if let Some(r) = shortest(page, line) {
            return r.map(Some);
        }
    }
    if line.contains("@int(") && line.contains("g_(") {
        return Ok(length(page, line));
    }
    if line.contains("abs(d") || line.contains(" d conj(") {
        return Ok(metric(page, line));
    }
    Ok(None)
}

// ---------------------------------------------------------------------------
// 計量の等式
// ---------------------------------------------------------------------------

/// `|dF|²=K|dz|²` を `∀z∈ℂ, |F′(z)|²=K` に
fn metric(page: &Page, line: &str) -> Row {
    let sides = split(line, |c| c == '=');
    let [left, right] = sides[..] else { return None };
    if line.contains(['<', '>', '≠', '∧', '⇒']) {
        return None;
    }
    // 1 つの複素数から組への写像
    let maps: Vec<(String, String, Vec<String>)> = page.lines.iter().filter_map(|l| {
        let (head, body) = l.split_once('=')?;
        let (name, args) = crate::parser::definition_head(&format!("{head}=0"))?;
        let [a] = &args[..] else { return None };
        Some((name, a.clone(), parts(body)?))
    }).collect();
    let tight: String = left.chars().filter(|c| !c.is_whitespace()).collect();
    // 2 乗しない書き方 |dF|=K|dz|・ds=K|dz|
    let single = tight == "ds" || !tight.ends_with(")^(2)") && ["abs(d", "@norm(d"].iter().any(|h| tight.starts_with(h));
    let tight = if single { format!("{tight}^(2)") } else { tight };
    let named = |n: &str| maps.iter().find(|m| m.0 == n).cloned();
    let mut note = String::new();
    let (f, z, comps) = if tight == "ds^(2)" {
        let [one] = &maps[..] else { return None };
        note = format!("ds² は、{} で写した先の長さの要素の 2 乗と読みました", crate::expand::screen_name(&one.0));
        one.clone()
    } else if let Some(n) = ["abs(d", "@norm(d"].iter().find_map(|h| tight.strip_prefix(h)).and_then(|r| r.strip_suffix(")^(2)")) {
        named(&name_of(n)?)?
    } else {
        let (n, r) = tight.split_once("^(∗)")?;
        let own = named(&name_of(n)?)?;
        let plain = |t: &str| t.split('+').all(|x| x.strip_prefix("abs(d").and_then(|x| x.strip_suffix(")^(2)")).is_some_and(|v| name_of(v).is_some()));
        if r == "g" && !page.taken("g") {
            note = "g は ℂⁿ の標準の計量（|dz₁|² + … + |dzₙ|²）と読みました".into();
        } else if !inner(r).is_some_and(|x| x.1.is_empty() && plain(x.0)) {
            return None;
        }
        own
    };
    // 右辺の |dz|²
    let v = written(&z);
    let list = if single { vec![format!("abs(d{v})"), format!("abs(d {v})")] } else { vec![format!("abs(d{v})^(2)"), format!("abs(d {v})^(2)"), format!("d{v} d conj({v})")] };
    let k = list.iter().find_map(|t| right.trim().strip_suffix(t.as_str()).map(str::trim))?.trim_end_matches('*').trim();
    let k = if k.is_empty() { "1" } else { k };
    if k.contains("abs(d") {
        return None;
    }
    let mut told = Told::default();
    if !note.is_empty() {
        told.note(note);
    }
    told.note(format!("引き戻した計量は (Σ|{0}ₖ′({1})|²)|d{1}|²。|d{1}|² の係数どうしを、どの {1} でも等しいかで比べました", crate::expand::screen_name(&f), crate::expand::screen_name(&z)));
    told.uses(super::planes::uses(page, line).into_iter().chain([f.clone()]));
    // 指数などの成分は、組の微分のままでは比べられないので、成分ごとに
    let left = if comps.iter().any(|c| ["e^", "exp", "sin", "cos"].iter().any(|w| c.contains(w))) {
        comps.iter().map(|c| {
            let t = page.term(c, &[(z.as_str(), crate::complex_rows::sym(&z), Default::default())]).ok()?;
            let d = crate::exact::diff::diff(&t, &z).ok()?;
            Some(format!("abs({})^(2)", crate::complex_rows::text(&crate::complex_rows::neat(&d))))
        }).collect::<Option<Vec<_>>>()?.join("+")
    } else {
        format!("abs({}'({v}))^(2)", written(&f))
    };
    let left = if single { format!("sqrt({left})") } else { left };
    Some((format!("@forall({v}∈ℂ) {left}={k}"), told))
}

// ---------------------------------------------------------------------------
// 長さの積分
// ---------------------------------------------------------------------------

/// `x'^(i)`・`x'^(i)(t)`・`x_(i)'(t)` の、曲線の名前と番号。残りの文も
fn velocity<'t>(t: &'t str, var: &str) -> Option<(String, String, &'t str)> {
    let end = if t.starts_with('{') { t.find('}')? + 1 } else { t.chars().next().filter(|c| c.is_alphabetic())?.len_utf8() };
    let name = name_of(&t[..end])?;
    let rest = &t[end..];
    let (index, mut rest) = if let Some(r) = rest.strip_prefix("'^") {
        inner(r)?
    } else {
        let (a, r) = inner(rest.strip_prefix('_')?)?;
        (a, r.strip_prefix('\'')?)
    };
    if let Some((a, r)) = inner(rest) {
        if name_of(a).as_deref() == Some(var) {
            rest = r;
        }
    }
    Some((name, index.to_string(), rest))
}

/// 和の中身 `g_(ij)x'^(i)x'^(j)` の、計量と曲線の名前
fn quadratic(t: &str, var: &str) -> Option<(String, String)> {
    let mut t: &str = &t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    // 和の記号
    if let Some(r) = t.strip_prefix("@sumset") {
        t = inner(r)?.1;
    }
    while let Some(r) = t.strip_prefix("@sum(") {
        let (_, rest) = inner(&t[4..]).filter(|_| !r.is_empty())?;
        t = rest;
    }
    let (g, rest) = t.split_once("_(")?;
    let g = name_of(g)?;
    let e = rest.find(')')?;
    let index: Vec<char> = rest[..e].chars().filter(|c| c.is_alphabetic()).collect();
    let mut rest = &rest[e + 1..];
    if let Some((_, r)) = inner(rest) {
        rest = r;
    }
    let (a, i, rest) = velocity(rest.trim_start_matches('*'), var)?;
    let (b, j, rest) = velocity(rest.trim_start_matches('*'), var)?;
    let own = [i, j].iter().map(|k| k.chars().next()).collect::<Option<Vec<char>>>()?;
    (rest.is_empty() && a == b && index.len() == 2 && index[0] != index[1] && (own == index || own.iter().rev().eq(index.iter()))).then_some((g, a))
}

/// 1 つの写像 φ(u,v) か、関数 f(x,y)（グラフ）の、名前・引数・グラフか
fn surface(page: &Page) -> Option<(String, Vec<String>, bool)> {
    let mut found = Vec::new();
    for l in &page.lines {
        let Some((head, body)) = l.split_once('=') else { continue };
        let Some((name, args)) = crate::parser::definition_head(&format!("{head}=0")) else { continue };
        if args.len() < 2 || body.contains('⟦') || page.lines.iter().any(|m| *m != *l && m.split_once('=').is_some_and(|(h, _)| h.trim() == head.trim())) {
            continue;
        }
        found.push((name, args, parts(body).is_none()));
    }
    // 写像があれば写像、無ければ関数
    let maps: Vec<_> = found.iter().filter(|f| !f.2).cloned().collect();
    match (&maps[..], &found[..]) {
        ([one], _) | ([], [one]) => Some(one.clone()),
        _ => None,
    }
}

fn length(page: &Page, line: &str) -> Row {
    let a = line.find("@int(")?;
    let (head, _) = inner(&line[a + 4..])?;
    let var = name_of(split(head, |c| c == ',').first()?)?;
    let s = a + line[a..].find("sqrt(")? + 4;
    let (body, rest) = inner(&line[s..])?;
    let (g, c) = quadratic(body, &var)?;
    let (own, curve) = page.function(&c)?;
    let [t] = &own[..] else { return None };
    let comps: Vec<String> = parts(&curve)?.iter().map(|x| put(x, &[(t.clone(), written(&var))])).collect::<Option<_>>()?;
    let v = written(&var);
    let mut told = Told::default();
    let text = if let Some((args, m)) = page.function(&g).filter(|x| x.1.starts_with('⟦')) {
        let cells: Vec<&str> = m.trim_matches(['⟦', '⟧']).split(';').flat_map(|r| split(r, |c| c == ',')).collect();
        let n = args.len();
        if cells.len() != n * n || comps.len() != n {
            return None;
        }
        let at: Vec<(String, String)> = args.iter().cloned().zip(comps.iter().cloned()).collect();
        let mut sum = Vec::new();
        for i in 0..n {
            for j in 0..n {
                sum.push(format!("({})*(@diff({v}) ({}))*(@diff({v}) ({}))", put(cells[i * n + j], &at)?, comps[i], comps[j]));
            }
        }
        told.uses([g.clone()]);
        sum.join("+")
    } else {
        let (f, args, graph) = surface(page).filter(|_| !page.taken(&g))?;
        if args.len() != comps.len() {
            return None;
        }
        told.uses([f.clone()]);
        told.note(format!("{} は、{} から決まる計量（∂ᵢφ·∂ⱼφ）と読みました", crate::expand::screen_name(&g), if graph { format!("グラフ z = {}({})", crate::expand::screen_name(&f), args.join(", ")) } else { crate::expand::screen_name(&f) }));
        let list = comps.join(",");
        let mut of: Vec<String> = if graph { comps.clone() } else { Vec::new() };
        if graph {
            of.push(format!("{}({list})", written(&f)));
            of.iter().map(|x| format!("(@diff({v}) ({x}))^(2)")).collect::<Vec<_>>().join("+")
        } else {
            format!("(@norm(@diff({v}) {}({list})))^(2)", written(&f))
        }
    };
    told.uses([c.clone()]);
    told.note(format!("Σ gᵢⱼẋⁱẋʲ に、曲線 {}({}) の位置での計量と速度を入れました", crate::expand::screen_name(&c), crate::expand::screen_name(&var)));
    Some((format!("{}({text}){rest}", &line[..s]), told))
}

// ---------------------------------------------------------------------------
// 両端を結ぶ測地線
// ---------------------------------------------------------------------------

/// 長さを決める物: 写像の成分か、計量の行列
struct Shape {
    m: usize,
    map: Vec<Program>,
    metric: Vec<Program>,
}

impl Shape {
    fn values(p: &[Program], at: &[f64]) -> Vec<f64> {
        p.iter().map(|q| {
            let list: Vec<[f64; 1]> = at.iter().map(|x| [*x]).collect();
            let args: Vec<&[f64]> = list.iter().map(|x| &x[..]).collect();
            let mut out = [C::new(0.0, 0.0)];
            q.eval_batch(&args, &mut out);
            if out[0].im.abs() <= 1e-9 * (1.0 + out[0].re.abs()) { out[0].re } else { f64::NAN }
        }).collect()
    }

    fn place(&self, at: &[f64]) -> Vec<f64> {
        if self.map.is_empty() { at.to_vec() } else { Shape::values(&self.map, at) }
    }

    /// 2 点の間のずれ（2 乗の和が、長さの 2 乗の近似）
    fn gap(&self, p: &[f64], q: &[f64]) -> Vec<f64> {
        if !self.map.is_empty() {
            return self.place(q).iter().zip(self.place(p)).map(|(a, b)| a - b).collect();
        }
        let middle: Vec<f64> = p.iter().zip(q).map(|(a, b)| 0.5 * (a + b)).collect();
        let g = Shape::values(&self.metric, &middle);
        // g = LLᵀ とし、Lᵀ(q − p)
        let m = self.m;
        let mut l = vec![0.0; m * m];
        for i in 0..m {
            for j in 0..=i {
                let s: f64 = (0..j).map(|k| l[i * m + k] * l[j * m + k]).sum();
                l[i * m + j] = if i == j { (g[i * m + i] - s).sqrt() } else { (g[i * m + j] - s) / l[j * m + j] };
            }
        }
        (0..m).map(|j| (j..m).map(|i| l[i * m + j] * (q[i] - p[i])).sum()).collect()
    }

    fn long(&self, path: &[Vec<f64>]) -> f64 {
        path.windows(2).map(|w| self.gap(&w[0], &w[1]).iter().map(|x| x * x).sum::<f64>().sqrt()).sum()
    }

    /// 点の列を、両端を止めたエネルギーの停留点へ。落ち着かなければ None
    fn settle(&self, path: &mut [Vec<f64>]) -> Option<()> {
        let (m, n) = (self.m, path.len() - 2);
        let size = n * m;
        // 帯の幅（同じ点と、隣の点の成分）
        let band = 2 * m;
        let energy = |p: &[Vec<f64>]| p.windows(2).map(|w| self.gap(&w[0], &w[1]).iter().map(|x| x * x).sum::<f64>()).sum::<f64>();
        let mut now = energy(path);
        let mut damp = 1e-9;
        for _ in 0..200 {
            if !now.is_finite() {
                return None;
            }
            let mut h = vec![0.0; size * band];
            let mut b = vec![0.0; size];
            for k in 0..path.len() - 1 {
                let r = self.gap(&path[k], &path[k + 1]);
                // 両端の点の成分ごとの傾き（中心差分）
                let mut slopes: Vec<(usize, Vec<f64>)> = Vec::new();
                for (side, at) in [(0, k), (1, k + 1)] {
                    if at == 0 || at == n + 1 {
                        continue;
                    }
                    for a in 0..m {
                        let step = 1e-6 * (1.0 + path[at][a].abs());
                        let moved = |s: f64| {
                            let mut p = path[at].clone();
                            p[a] += s;
                            if side == 0 { self.gap(&p, &path[k + 1]) } else { self.gap(&path[k], &p) }
                        };
                        let (u, d) = (moved(step), moved(-step));
                        slopes.push(((at - 1) * m + a, u.iter().zip(&d).map(|(x, y)| (x - y) / (2.0 * step)).collect()));
                    }
                }
                for (i, si) in &slopes {
                    b[*i] -= si.iter().zip(&r).map(|(x, y)| x * y).sum::<f64>();
                    for (j, sj) in slopes.iter().filter(|s| s.0 <= *i) {
                        h[i * band + (i - j)] += si.iter().zip(sj).map(|(x, y)| x * y).sum::<f64>();
                    }
                }
            }
            let slope = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            // 帯のコレスキー分解
            let moved = loop {
                let mut l = h.clone();
                for i in 0..size {
                    l[i * band] *= 1.0 + damp;
                }
                let mut good = true;
                'all: for i in 0..size {
                    for d in (0..band.min(i + 1)).rev() {
                        let j = i - d;
                        let mut s = l[i * band + d];
                        for k in i.saturating_sub(band - 1)..j {
                            if j - k < band {
                                s -= l[i * band + (i - k)] * l[j * band + (j - k)];
                            }
                        }
                        if d == 0 {
                            if s.is_nan() || s <= 0.0 {
                                good = false;
                                break 'all;
                            }
                            l[i * band] = s.sqrt();
                        } else {
                            l[i * band + d] = s / l[j * band];
                        }
                    }
                }
                if good {
                    let mut x = b.clone();
                    for i in 0..size {
                        for d in 1..band.min(i + 1) {
                            x[i] -= l[i * band + d] * x[i - d];
                        }
                        x[i] /= l[i * band];
                    }
                    for i in (0..size).rev() {
                        for d in 1..band.min(size - i) {
                            x[i] -= l[(i + d) * band + d] * x[i + d];
                        }
                        x[i] /= l[i * band];
                    }
                    let mut next = path.to_vec();
                    x.iter().enumerate().for_each(|(k, v)| next[k / m + 1][k % m] += v);
                    let e = energy(&next);
                    if e <= now * (1.0 + 1e-14) {
                        let far = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                        path.clone_from_slice(&next);
                        now = e;
                        damp = (damp * 0.1).max(1e-12);
                        break Some(far);
                    }
                }
                damp = (damp * 10.0).max(1e-9);
                if damp > 1e12 {
                    break None;
                }
            };
            let scale = path.iter().flatten().fold(1.0f64, |m, x| m.max(x.abs()));
            match moved {
                Some(far) if far > 1e-10 * scale => {}
                Some(_) => return Some(()),
                // 丸めで下がらなくなった所
                None => return (slope < 1e-7 * (now + 1e-300).sqrt()).then_some(()),
            }
        }
        None
    }
}

struct Ask {
    shape: Shape,
    /// 面・計量の名前の文
    name: String,
    ends: [Vec<f64>; 2],
    uses: Vec<String>,
    faces: [String; 2],
}

/// 点の文の成分（複素数 1 つの写像なら、実部と虚部）
fn numbers(page: &Page, text: &str, complex: bool) -> Option<Vec<f64>> {
    let value = |t: &str| page.with(t, |t| crate::equation::eval_constant_complex(t, page.params).map_err(|e| e.to_string())).ok().filter(|c| c.is_finite());
    let text = name_of(text).and_then(|n| page.value(&n)).unwrap_or_else(|| text.to_string());
    if complex {
        return value(&text).map(|c| vec![c.re, c.im]);
    }
    parts(&text)?.iter().map(|t| value(t).filter(|c| c.im == 0.0).map(|c| c.re)).collect()
}

fn compiled(page: &Page, comps: &[String], args: &[String], complex: bool, params: &Params) -> Option<Vec<Program>> {
    let text = format!("({})", comps.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join(","));
    page.with(&text, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let Expr::Tuple(v) = crate::expand::expand(&e, params)? else { return Err(String::new()) };
        let vars: Vec<&str> = if complex { vec!["#x", "#y"] } else { args.iter().map(String::as_str).collect() };
        let mut out = Vec::new();
        for e in v {
            if complex {
                let z = Expr::Bin(BinOp::Add, Box::new(Expr::Var("#x".into())), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var("#y".into())))));
                let e = e.substitute(&|n| (n == args[0]).then(|| z.clone()));
                for f in [crate::functions::Func::Re, crate::functions::Func::Im] {
                    out.push(Program::compile_with(&Expr::Call(f, vec![e.clone()]), &vars, params).map_err(|e| e.to_string())?);
                }
            } else {
                out.push(Program::compile_with(&e, &vars, params).map_err(|e| e.to_string())?);
            }
        }
        Ok(out)
    }).ok()
}

/// 行の写像・計量と両端
fn asked(page: &Page, line: &str) -> Option<Result<Ask, String>> {
    let (name, ends): (Option<String>, Vec<String>) = if line.contains("eodesic") {
        let t = line.trim();
        let (head, args) = t.split_at(t.find('(')?);
        let head = head.trim().trim_start_matches('{').trim_end_matches('}').trim_start_matches('@').trim();
        let (args, rest) = inner(args)?;
        if !rest.trim().is_empty() {
            return None;
        }
        let v: Vec<String> = split(args, |c| c == ',').into_iter().map(str::to_string).collect();
        match (head.trim_start_matches(['g', 'G']), &v[..]) {
            ("eodesic", [f, p, q]) => (Some(name_of(f)?), vec![p.clone(), q.clone()]),
            ("eodesic", [p, q]) => (None, vec![p.clone(), q.clone()]),
            (h, [p, q]) => (Some(name_of(h.strip_prefix("eodesic_")?)?), vec![p.clone(), q.clone()]),
            _ => return Some(Err("両端を結ぶ測地線は geodesic(φ, (0,0), (1,1)) のように、写像か計量の名前と 2 点で書いてください".into())),
        }
    } else {
        // ∇_ċ ċ = 0, c(0)=p, c(1)=q
        let v = split(line, |c| c == ',');
        let [eq, a, b] = v[..] else { return None };
        let tight: String = eq.chars().filter(|c| !c.is_whitespace()).collect();
        let (l, r) = tight.split_once('=')?;
        let c = if let Some(r) = l.strip_prefix("@bdiff(") {
            let (c, d) = r.split_once("')")?;
            (d == format!("{c}'")).then(|| c.to_string())?
        } else {
            // c''^(k)+Γ_(ij)^(k)c'^(i)c'^(j)
            let (c, g) = l.split_once("''^(k)+")?;
            g.strip_prefix("{Gamma}_(ij)^(k)").filter(|g| *g == format!("{c}'^(i){c}'^(j)")).map(|_| c.to_string())?
        };
        if r != "0" {
            return None;
        }
        let end = |t: &str| {
            let (h, v) = t.split_once('=')?;
            let h: String = h.chars().filter(|c| !c.is_whitespace()).collect();
            h.strip_prefix(&format!("{c}("))?.strip_suffix(')')?.parse::<f64>().ok().map(|k| (k, v.trim().to_string()))
        };
        let (mut a, mut b) = (end(a)?, end(b)?);
        if a.0 > b.0 {
            std::mem::swap(&mut a, &mut b);
        }
        (None, vec![a.1, b.1])
    };
    // 名前の無い行は、計量の行・1 つだけの写像
    let metrics = || page.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        r.trim().starts_with('⟦').then(|| crate::parser::definition_head(&format!("{h}=0"))).flatten().map(|x| x.0)
    });
    let Some(name) = name.or_else(metrics).or_else(|| surface(page).map(|s| s.0)) else {
        return Some(Err("測地線には、写像 φ(u,v) = (u, v, u² + v²) か、計量 g_{ij} の行が要ります".into()));
    };
    let shown = crate::expand::screen_name(&name);
    // 文字だけの名前 g = ⟦…⟧ の成分の文字は、座標
    let plain = || {
        let v = page.value(&name).filter(|v| v.starts_with('⟦'))?;
        let used = crate::generic::Scan::new(&v)?.names();
        [["x", "y"], ["u", "v"]].iter().find(|c| used.iter().all(|n| page.params.contains_key(n) || c.contains(&n.as_str()))).map(|c| (c.map(str::to_string).to_vec(), v.clone()))
    };
    let Some((args, body)) = page.function(&name).or_else(plain) else { return Some(Err(format!("{shown} の行がありません（{shown}(u,v) = (u, v, u² + v²) のような行を足してください）"))) };
    let complex = args.len() == 1;
    let m = if complex { 2 } else { args.len() };
    let point = |t: &String| numbers(page, t, complex).filter(|p| p.len() == m);
    let (Some(p), Some(q)) = (point(&ends[0]), point(&ends[1])) else {
        return Some(Err(format!("測地線の両端は、{}の値の決まった点にしてください", if complex { "複素数 1 つ".to_string() } else { format!("座標 {m} つ") })));
    };
    let shape = if body.starts_with('⟦') {
        let cells: Vec<String> = body.trim_matches(['⟦', '⟧']).split(';').flat_map(|r| split(r, |c| c == ',')).map(str::to_string).collect();
        let g = compiled(page, &cells, &args, false, page.params).filter(|g| g.len() == m * m)?;
        Shape { m, map: Vec::new(), metric: g }
    } else {
        // 関数はグラフ
        let comps = parts(&body).unwrap_or_else(|| args.iter().map(|a| written(a)).chain([body.clone()]).collect());
        Shape { m, map: compiled(page, &comps, &args, complex, page.params)?, metric: Vec::new() }
    };
    let faces = [&p, &q].map(|p| if complex { crate::complex_rows::short(C::new(p[0], p[1])) } else { format!("({})", p.iter().map(|x| crate::complex_rows::short(C::new(*x, 0.0))).collect::<Vec<_>>().join(", ")) });
    let mut uses = super::planes::uses(page, line);
    uses.push(name.clone());
    uses.extend(super::planes::uses(page, &body));
    Some(Ok(Ask { shape, name: shown, ends: [p, q], uses, faces }))
}

fn shortest(page: &Page, line: &str) -> Option<Result<(String, Told), String>> {
    let a = match asked(page, line)? {
        Ok(a) => a,
        Err(e) => return Some(Err(e)),
    };
    let [p, q] = &a.ends;
    if p == q {
        return Some(Err("測地線の両端が同じ点です（違う 2 点にしてください）".into()));
    }
    let straight = |n: usize| -> Vec<Vec<f64>> { (0..=n).map(|k| { let u = k as f64 / n as f64; p.iter().zip(q).map(|(a, b)| a + u * (b - a)).collect() }).collect() };
    // 点の数を倍にして、折れ線の誤差（間隔の 2 乗）を消す
    let better = |a: f64, b: f64| (4.0 * b - a) / 3.0;
    let plain = better(a.shape.long(&straight(1024)), a.shape.long(&straight(2048)));
    if !plain.is_finite() {
        return Some(Err(format!("{} の値か計量が、2 点を結ぶ線分の途中で決まりません（計量は正の値でなければなりません）", a.name)));
    }
    let mut path = straight(32);
    let mut lengths = Vec::new();
    for _ in 0..4 {
        let fine: Vec<Vec<f64>> = path.windows(2).flat_map(|w| [w[0].clone(), w[0].iter().zip(&w[1]).map(|(a, b)| 0.5 * (a + b)).collect()]).chain(path.last().cloned()).collect();
        path = fine;
        if a.shape.settle(&mut path).is_none() {
            return Some(Err("線分から始めた計算では、両端を結ぶ測地線が見つかりませんでした（無いとは言えません）".into()));
        }
        lengths.push(a.shape.long(&path));
    }
    let found = [better(lengths[1], lengths[2]), better(lengths[2], lengths[3])];
    if (found[0] - found[1]).abs() > 1e-5 * found[1] {
        return Some(Err("点の数を変えると測地線の長さが合わないので、答えられません（両端を近づけてください）".into()));
    }
    let l = |v: f64| crate::complex_rows::short(C::new(v, 0.0));
    let same = plain - found[1] <= 2e-6 * plain;
    let kind = format!("{} と {} を結ぶ測地線（近似）: 長さ ≈ {}、媒介平面の線分の長さ ≈ {}", a.faces[0], a.faces[1], l(found[1]), l(plain));
    let mut notes = vec![
        if same { "線分に沿った長さとの差は、計算の誤差より小さいです".to_string() } else { format!("線分より ≈ {} 短い", l(plain - found[1])) },
        "測地線は、線分から始めて求めた数値の解です。局所的な解かもしれないので、最短とは言い切れません".into(),
    ];
    notes.push(if a.shape.map.is_empty() { "図は媒介平面の測地線と線分".into() } else { format!("図は、測地線と線分を {} で写した曲線", a.name) });
    let line = |v: &[Vec<f64>]| v.iter().map(|x| a.shape.place(x)).collect::<Vec<_>>();
    let picture = Picture {
        lines: vec![("測地線（近似）".into(), line(&path)), ("線分".into(), line(&straight(256)))],
        marks: vec![(a.faces[0].clone(), a.shape.place(p)), (a.faces[1].clone(), a.shape.place(q))],
        ..Picture::default()
    };
    let mut told = Told::default();
    told.uses(a.uses.clone());
    Some(Ok((keep(Drawn { kind, notes, uses: a.uses, picture }), told)))
}
