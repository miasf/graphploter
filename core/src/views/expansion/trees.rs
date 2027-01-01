//! 微分方程式 $y'=f(y)$ の解のべき級数を、根のある木で書く。
//!
//! - $y^{(n)}=\sum_{|\tau|=n}\frac{n!}{\sigma(\tau)\gamma(\tau)}F(\tau)$。$F(\tau)$ は $f'f$・$f''(f,f)$ などの、f の微分に枝の値を入れたもの、
//!   σ は同じ形の枝を入れ替える仕方の数、γ は点ごとの「その上の点の数」の積。係数で割る約束は、この σ と γ の 2 つに分けて書く
//! - [`made`]: ⚙ を入れた方程式の行（連立・右辺に t や x の入ったものは、時刻も状態に足す）。項は木 1 本ごと（点の数の順）
//! - [`claim_row`]: 決めていない f の $y''=f'f$・$y'''=f''(f,f)+f'f'f$ が、どの f でも成り立つか。$y'=y^2$ の行があるときの $y''=2y^3$ は、
//!   今までの図（その方程式の解曲線）に、$y'=y^2$ の解で成り立つかの注を付ける
//! - [`order_row`]: ルンゲ・クッタの表 $\operatorname{rkorder}(A,b)$ が、どの木まで合うか

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{above, dot, line, sized, vector, Choice, Made, Row, Shaped, Show};
use crate::equation::coord_index;
use crate::exact::matrix::EMat;
use crate::exact::num::Rat;
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::expand::screen_name;
use crate::parser::{Expr, Rel};
use crate::scene::{Act, Action, Follow, Knob, MiniSeries, Role, Scene, Series, BREAK, P3};
use fieldnum::expansion::{elementary, tree_text, trees, weight, Tree};

/// 選ばなくても出す木の点の数
const USUAL: usize = 4;
/// 片側の曲線の点の数
const HALF: usize = 80;

/// 読んだ方程式
struct System {
    /// 画面に出す名前
    names: Vec<String>,
    /// 式の中の文字（時刻を足したときは、最後が時刻）
    slots: Vec<String>,
    f: Vec<Expr>,
    /// 時刻の文字と、始めの時刻
    time: (String, f64),
    start: Vec<f64>,
    /// 時刻を状態に足したか
    timed: bool,
}

/// 左の辺が 1 階の導関数なら、その名前と独立変数
fn rate(e: &Expr) -> Option<(String, Option<String>)> {
    match e {
        Expr::Prime { name, order: 1 } => Some((name.clone(), None)),
        Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() => match &**body {
            Expr::Var(n) if n != var => Some((n.clone(), Some(var.clone()))),
            _ => None,
        },
        _ => None,
    }
}

/// 行の文を、方程式（名前・独立変数・右辺）と、条件 $y(a)=b$ に分ける
#[allow(clippy::type_complexity)]
fn parts(text: &str) -> Option<(Vec<(String, Option<String>, Expr)>, Vec<(String, String, String)>)> {
    if !text.contains('\'') && !text.contains("@diff(") || text.contains(['<', '>', '∈', '⦃', '⇒', '⇔', '≤', '≥', '∀', '∃', ';']) {
        return None;
    }
    let names = crate::expand::names();
    let (mut equations, mut given) = (Vec::new(), Vec::new());
    for p in crate::views::split_args(text)? {
        let (left, right) = p.text.split_once('=')?;
        let chains = crate::parser::parse_system_with(&p.text, &names).ok();
        if let Some([chain]) = chains.as_deref() {
            if let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) {
                if let Some((n, by)) = rate(l) {
                    equations.push((n, by, r.clone()));
                    continue;
                }
            }
        }
        let (head, at) = left.trim().strip_suffix(')')?.split_once('(')?;
        given.push((crate::views::unwritten(head.trim()), at.trim().to_string(), right.trim().to_string()));
    }
    (!equations.is_empty()).then_some((equations, given))
}

/// 右辺が数の式の、1 階の方程式・連立。点の値は、行の条件・画面の始めの点・⚙ の順
fn system(row: &Row) -> Result<Option<System>, String> {
    let Some((equations, given)) = parts(row.source) else { return Ok(None) };
    let own: Vec<String> = equations.iter().map(|e| e.0.clone()).collect();
    if own.iter().enumerate().any(|(k, n)| own[..k].contains(n) || row.params.contains_key(n) || crate::expand::is_defined(n)) {
        return Ok(None);
    }
    let alone = own.len() == 1 && own[0] == "y";
    let t = equations.iter().find_map(|e| e.1.clone()).unwrap_or_else(|| if alone { "x".into() } else { "t".into() });
    if own.contains(&t) || equations.iter().any(|e| e.1.as_ref().is_some_and(|v| *v != t)) || row.params.contains_key(&t) {
        return Ok(None);
    }
    let slot = |n: &str| if coord_index(n).is_some() || n == "t" { n.to_string() } else { format!("#y{n}") };
    let mut f = Vec::new();
    for (_, _, r) in &equations {
        let put = r.rewrite(&|e| match e {
            Expr::Var(n) if own.contains(n) => Some(Expr::Var(slot(n))),
            // y(x) と書いてもよい
            Expr::Apply { name, primes: 0, args } if own.contains(name) && matches!(args.as_slice(), [Expr::Var(v)] if *v == t) => Some(Expr::Var(slot(name))),
            _ => None,
        });
        let Ok(items) = crate::expand::isolated(|| row.expanded(&put)) else { return Ok(None) };
        let [one] = items.as_slice() else { return Ok(None) };
        if matches!(one, Expr::Matrix { .. } | Expr::List(..)) {
            return Ok(None);
        }
        f.push(one.clone());
    }
    let mut slots: Vec<String> = own.iter().map(|n| slot(n)).collect();
    let mut used = Vec::new();
    f.iter().for_each(|e| e.collect_vars(&mut used));
    if used.iter().any(|v| !row.params.contains_key(v) && !slots.contains(v) && *v != t) {
        return Ok(None);
    }
    let timed = used.contains(&t) && !row.params.contains_key(&t);
    if timed {
        slots.push(t.clone());
        f.push(Expr::Num(1.0));
    }
    crate::expand::note_names(&f);
    let mut at = 0.0;
    let mut start = vec![1.0; own.len()];
    let saved = crate::expand::ode_init();
    if given.is_empty() && saved.len() == own.len() {
        for (s, text) in start.iter_mut().zip(&saved) {
            *s = row.number(text, "始めの値").unwrap_or(1.0);
        }
    }
    for (n, time, value) in &given {
        let Some(k) = own.iter().position(|o| o == n) else { return Ok(None) };
        at = row.number(time, "始めの時刻")?;
        start[k] = row.number(value, "始めの値")?;
    }
    Ok(Some(System { names: own.iter().map(|n| screen_name(n).to_string()).collect(), slots, f, time: (t, at), start, timed }))
}

impl System {
    fn dims(&self) -> usize {
        self.names.len()
    }

    /// 始めの状態（時刻を足したときは、最後が時刻）
    fn point(&self) -> Vec<f64> {
        self.start.iter().copied().chain(self.timed.then_some(self.time.1)).collect()
    }

    /// 微分の式（同じものは覚えておく）
    fn partial(&self, i: usize, js: &[usize], seen: &mut BTreeMap<(usize, Vec<usize>), Option<Expr>>) -> Option<Expr> {
        if let Some(e) = seen.get(&(i, js.to_vec())) {
            return e.clone();
        }
        let out = match js.split_last() {
            None => Some(self.f[i].clone()),
            Some((j, rest)) => self.partial(i, rest, seen).and_then(|e| crate::diff::diff(&e, &self.slots[*j]).ok()),
        };
        seen.insert((i, js.to_vec()), out.clone());
        out
    }

    /// 解（始めから h だけ進んだ所の並び。値の無くなった所からは NaN）
    fn solution(&self, row: &Row, hs: &[f64]) -> Result<Vec<Vec<f64>>, String> {
        let vars: Vec<&str> = self.slots.iter().map(String::as_str).collect();
        let programs = self.f.iter().map(|e| row.compile(e, &vars)).collect::<Result<Vec<_>, _>>()?;
        let mut rhs = |_: f64, y: &[f64], out: &mut [f64]| {
            let inputs: Vec<[f64; 1]> = y.iter().map(|v| [*v]).collect();
            let inputs: Vec<&[f64]> = inputs.iter().map(|v| v.as_slice()).collect();
            for (o, p) in out.iter_mut().zip(&programs) {
                let mut v = [0.0];
                p.eval_batch_real(&inputs, &mut v);
                *o = v[0];
            }
        };
        let options = || crate::ode::Options { limit: 1e6, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: 20_000 };
        let mut now = Some((0.0, self.point()));
        let mut out = Vec::new();
        for h in hs {
            if let Some((at, y)) = now.take() {
                if *h == at {
                    now = Some((at, y));
                } else {
                    let end = crate::ode::solve_tol(&mut rhs, at, &y, *h, options(), (1e-13, 1e-12)).points.pop();
                    now = end.filter(|(t, y)| (t - h).abs() <= 1e-9 * h.abs().max(1e-12) && y.iter().all(|v| v.is_finite() && v.abs() < 1e6)).map(|(_, y)| (*h, y));
                }
            }
            out.push(now.as_ref().map_or(vec![f64::NAN; self.dims()], |(_, y)| y[..self.dims()].to_vec()));
        }
        Ok(out)
    }
}

/// 使った微分が、始めの点のすぐ両側で跳ばないか（|y| の y = 0 などを見つける）
fn smooth(row: &Row, sys: &System, used: &[(usize, Vec<usize>)], seen: &mut BTreeMap<(usize, Vec<usize>), Option<Expr>>) -> bool {
    let point = sys.point();
    let vars: Vec<&str> = sys.slots.iter().map(String::as_str).collect();
    used.iter().all(|(i, js)| {
        let Some(p) = sys.partial(*i, js, seen).and_then(|e| row.compile(&e, &vars).ok()) else { return false };
        (0..point.len()).all(|a| {
            let near: Vec<Vec<f64>> = point.iter().enumerate().map(|(j, v)| [-1.0, 0.0, 1.0].map(|s| if j == a { v + s * 1e-7 * (1.0 + v.abs()) } else { *v }).to_vec()).collect();
            let mut out = [0.0; 3];
            p.eval_batch_real(&near.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
            let size = 1.0 + out.iter().fold(0.0f64, |s, v| s.max(v.abs()));
            out.iter().all(|v| v.is_finite()) && out.iter().all(|v| (v - out[1]).abs() <= 1e-3 * size)
        })
    })
}

/// 式の、地の文に書く形（e^{2y} は、e²y と紛れないように e^(2y)）
fn words_of(t: &Term) -> Option<String> {
    let latex = crate::exact::latex::to_latex(t, &crate::exact::latex::Style { decimal: false, input: false });
    let mut out = String::new();
    let mut s = latex.as_str();
    while let Some(k) = s.find("^{") {
        let end = k + s[k..].find('}')?;
        let inner = &s[k + 2..end];
        let mixed = inner.chars().count() > 1 && inner.chars().all(char::is_alphanumeric) && inner.chars().any(char::is_alphabetic);
        out.push_str(&if mixed { format!("{}^{{⟨{inner}⟩}}", &s[..k]) } else { s[..=end].to_string() });
        s = &s[end + 1..];
    }
    out.push_str(s);
    crate::derivatives::show::words(&out).map(|t| t.replace(['⟨', '⟩'], ""))
}

fn factorial(n: usize) -> f64 {
    (1..=n).map(|k| k as f64).product()
}

/// 文字のままの $F(\tau)$（状態が 1 つの式だけ）
fn letters(sys: &System, all: &[Tree], row: &Row) -> Option<Vec<Term>> {
    if sys.slots.len() != 1 || sys.slots[0].starts_with('#') {
        return None;
    }
    let mut seen = BTreeMap::new();
    let work = || {
        elementary::<Term>(all, 1, &mut |i, js| {
            let e = sys.partial(i, js, &mut seen)?;
            vanish::expr_with(&e, row.params, &sys.slots).ok().map(|(t, a)| vanish::simple(&t, &a))
        })
    };
    let made = crate::exact::with_work_limit(2_000_000, work).0?;
    Some(made.into_iter().map(|mut v| v.remove(0)).collect())
}

pub(super) fn made(row: &Row) -> Result<Option<Made>, String> {
    let Some(sys) = system(row)? else { return Ok(None) };
    let d = sys.dims();
    let mut top = USUAL;
    let mut all = trees(top);
    let wanted = row.settings.number("exk", 2.0).round().max(1.0);
    while (all.len() as f64) < wanted && top < 12 {
        top += 1;
        all = trees(top);
    }
    let choice = Choice::of(row, 1, all.len(), 2);
    let k = choice.k;
    let formula = sys.names.iter().map(|n| format!("{n}′")).collect::<Vec<_>>().join(", ");
    let mut s = Scene::new(format!("微分方程式の解を、根のある木で展開（{formula} = f）"));
    s.knobs = (0..all.len()).map(|j| Knob { key: "exterm", name: tree_text(&all, j), value: (j + 1) as f64, slider: None }).collect();
    if !row.draw {
        return Ok(Some(Made { scene: s, name: None }));
    }
    let point = sys.point();
    let vars: Vec<&str> = sys.slots.iter().map(String::as_str).collect();
    let mut seen = BTreeMap::new();
    let mut numbers: BTreeMap<(usize, Vec<usize>), Option<f64>> = BTreeMap::new();
    let values = elementary::<f64>(&all, sys.slots.len(), &mut |i, js| {
        *numbers.entry((i, js.to_vec())).or_insert_with(|| {
            let p = row.compile(&sys.partial(i, js, &mut seen)?, &vars).ok()?;
            let inputs: Vec<[f64; 1]> = point.iter().map(|v| [*v]).collect();
            let mut out = [0.0];
            p.eval_batch_real(&inputs.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), &mut out);
            out[0].is_finite().then_some(out[0])
        })
    })
    .ok_or("始めの点で、f の微分の値が決まりません（始めの点を変えてください）")?;
    if !smooth(row, &sys, &numbers.keys().cloned().collect::<Vec<_>>(), &mut seen) {
        return Err("始めの点で f が滑らかでない（微分が左右で違う）ので、木の級数では書けません（始めの点を変えてください）".into());
    }
    let h = match row.settings.number("exlen", 0.5).abs() {
        v if v > 0.0 => v,
        _ => 0.5,
    };
    // 木 j の寄与 h^n/(σγ) F
    let part = |j: usize, h: f64| -> Vec<f64> { values[j][..d].iter().map(|v| v * h.powi(all[j].order as i32) / (all[j].symmetry * all[j].density) as f64).collect() };
    let sum = |k: usize, h: f64| -> Vec<f64> { (0..k).fold(sys.start.clone(), |s, j| s.iter().zip(part(j, h)).map(|(x, y)| x + y).collect()) };
    let hs = |sign: f64| -> Vec<f64> { (0..=HALF).map(|j| sign * h * j as f64 / HALF as f64).collect() };
    let (ahead, back) = (sys.solution(row, &hs(1.0))?, sys.solution(row, &hs(-1.0))?);
    let grid: Vec<f64> = hs(-1.0).into_iter().rev().chain(hs(1.0).into_iter().skip(1)).collect();
    let whole: Vec<Vec<f64>> = back.into_iter().rev().chain(ahead.into_iter().skip(1)).collect();
    let pick = |i: usize| -> Vec<f64> {
        match choice.show {
            Show::Whole => whole[i].clone(),
            Show::Term => part(k - 1, grid[i]),
            Show::Sum => sum(k, grid[i]),
            Show::Rest => super::minus(&whole[i], &sum(k, grid[i])),
        }
    };
    // ---- 文 ----
    let t = &all[k - 1];
    let own = tree_text(&all, k - 1);
    let words = match choice.show {
        Show::Whole => "解".to_string(),
        Show::Term => format!("木 {k}（{own}）の項"),
        Show::Sum => format!("始めの値に、木 {k} まで足した所"),
        Show::Rest => format!("解と、木 {k} まで足した所の差"),
    };
    let end = grid.len() - 1;
    s.note(format!("{words}: h = {} で {}（解は {}）", super::plain(h), vector(&pick(end)), vector(&whole[end])));
    s.note(format!("木 {k} は {own}、点の数 {}。項は h{} F/(σγ)、σ = {}（同じ枝の入れ替え）・γ = {}（点ごとの、その上の点の数の積）、F ≈ {}", t.order, above(t.order), t.symmetry, t.density, vector(&values[k - 1][..d])));
    let count = |n: usize| all.iter().filter(|t| t.order == n).count();
    let (own_order, inside) = (t.order, all[..k].iter().filter(|u| u.order == t.order).count());
    s.note(if inside == count(own_order) {
        format!("{own_order} 次の木 {} 本をすべて足したので、{own_order} 次のテイラー多項式です", count(own_order))
    } else {
        format!("{own_order} 次の木は {} 本で、今はそのうち {inside} 本です（すべて足すと、{own_order} 次のテイラー多項式）", count(own_order))
    });
    let symbols = letters(&sys, &all[..all.iter().filter(|t| t.order <= USUAL).count()], row);
    let derivative = |n: usize| -> String {
        let name = |v: Option<String>| v.unwrap_or_else(|| "…".into());
        match &symbols {
            Some(f) => {
                let sum = crate::exact::term::add(all.iter().zip(f).filter(|(t, _)| t.order == n).map(|(t, v)| crate::exact::term::mul(vec![Term::int((factorial(n) as u64 / (t.symmetry * t.density)) as i64), v.clone()])).collect());
                name(words_of(&crate::exact::commands::expand(&sum)))
            }
            None => vector(&(0..d).map(|i| all.iter().zip(&values).filter(|(t, _)| t.order == n).map(|(t, v)| v[i] * factorial(n) / (t.symmetry * t.density) as f64).sum()).collect::<Vec<f64>>()),
        }
    };
    let head = if d == 1 { sys.names[0].clone() } else { format!("({})", sys.names.join(", ")) };
    s.note(format!("{}{}", (1..=USUAL).map(|n| format!("{head}{} = {}", "′".repeat(n), derivative(n))).collect::<Vec<_>>().join("、"), if symbols.is_some() { "" } else { "（始めの点での値）" }));
    s.note("木を足した所は、いつも h の多項式です。無限に足したべき級数が収束する h の範囲は、別に決まります（ここでは調べていません）");
    // ---- 小さなグラフ ----
    let steps: Vec<f64> = (0..=6).rev().map(|j| h * 0.5f64.powi(j)).collect();
    let exact = sys.solution(row, &steps)?;
    let size = |a: &[f64], b: &[f64]| a.iter().zip(b).fold(0.0f64, |s, (x, y)| s.hypot(x - y));
    s.graphs.push(MiniSeries {
        title: "h を小さくしたときの、解との差（n 次までなら hⁿ⁺¹ で縮む）".into(),
        xs: steps.clone(),
        series: (1..=USUAL)
            .map(|n| {
                let to = all.iter().filter(|t| t.order <= n).count();
                let ys = steps.iter().zip(&exact).map(|(h, y)| size(y, &sum(to, *h))).map(|v| if v > 1e-13 { v } else { f64::NAN }).collect();
                Series { name: format!("{n} 次まで"), ys }
            })
            .collect(),
        log: [true, true],
        follow: Follow::None,
    });
    // ---- 図 ----
    if d > 3 {
        s.note("図は、状態が 3 つまでの方程式で描きます");
        return Ok(Some(Made { scene: s, name: None }));
    }
    let spot = |i: usize, v: &[f64]| -> P3 {
        if v.iter().any(|x| !x.is_finite() || x.abs() > 1e6) {
            BREAK
        } else if d == 1 {
            row.place(&[sys.time.1 + grid[i], v[0]])
        } else {
            row.place(v)
        }
    };
    line(&mut s, Role::Aux, 0, "解", &(0..=end).map(|i| spot(i, &whole[i])).collect::<Vec<_>>());
    line(&mut s, Role::Main, 0, "選んだもの", &(0..=end).map(|i| spot(i, &pick(i))).collect::<Vec<_>>());
    dot(&mut s, Role::Result, 0, "始めの点", spot(HALF, &sys.start));
    if d == 1 {
        let (x, y) = (sys.time.1, sys.start[0]);
        s.actions.push(Action { label: "図に合わせる".into(), what: Act::Zoom([x, y, 0.0, h * 1.6]) });
    }
    Ok(Some(Made { scene: s, name: None }))
}

// ---------------------------------------------------------------------------
// y'' = f'f
// ---------------------------------------------------------------------------

/// 決めていない f の、点 y での値と微分 $f,f',f'',\dots$ の多項式: 指数の並び → 係数
type Jets = BTreeMap<Vec<u32>, Rat>;
/// 木ごとの係数（木は、枝を並べた文）
type Forest = BTreeMap<String, Rat>;

fn put<K: Ord>(out: &mut BTreeMap<K, Rat>, k: K, v: Rat) {
    let now = out.remove(&k).unwrap_or(Rat::ZERO) + v;
    if now != Rat::ZERO {
        out.insert(k, now);
    }
}

fn product(a: &Jets, b: &Jets) -> Jets {
    let mut out = Jets::new();
    for (p, x) in a {
        for (q, y) in b {
            let mut k = vec![0; p.len().max(q.len())];
            p.iter().enumerate().for_each(|(i, e)| k[i] += e);
            q.iter().enumerate().for_each(|(i, e)| k[i] += e);
            put(&mut out, k, x.clone() * y.clone());
        }
    }
    out
}

fn jet(m: usize) -> Jets {
    let mut k = vec![0; m + 1];
    k[m] = 1;
    Jets::from([(k, Rat::ONE)])
}

/// $y^{(n)}$ を、f の値と微分で: $\frac{d}{dx}f^{(m)}(y)=f^{(m+1)}(y)f(y)$
fn derived(n: usize) -> Jets {
    (1..n).fold(jet(0), |now, _| {
        let mut out = Jets::new();
        for (k, c) in &now {
            for (m, e) in k.iter().enumerate().filter(|(_, e)| **e > 0) {
                let mut next = k.clone();
                next.resize(k.len().max(m + 2), 0);
                next[m] -= 1;
                next[m + 1] += 1;
                next[0] += 1;
                put(&mut out, next, c.clone() * Rat::from(*e));
            }
        }
        out
    })
}

/// 木の文を、枝の順によらない形に
fn tree(m: usize, mut branches: Vec<String>) -> String {
    branches.sort();
    format!("{m}[{}]", branches.concat())
}

fn forest(n: usize) -> Forest {
    let all = trees(n);
    let mut words: Vec<String> = Vec::new();
    for t in &all {
        words.push(tree(t.children.len(), t.children.iter().map(|c| words[*c].clone()).collect()));
    }
    let whole: u64 = (1..=n as u64).product();
    all.iter().zip(words).filter(|(t, _)| t.order == n).map(|(t, w)| (w, Rat::from(whole / (t.symmetry * t.density)))).collect_tree()
}

/// 右辺の文を読む（空白を除いた字の並び）
struct Reader<'a> {
    c: &'a [char],
    at: usize,
    f: &'a [char],
    y: &'a [char],
}

impl Reader<'_> {
    fn sees(&self, word: &[char]) -> bool {
        self.c[self.at..].starts_with(word)
    }

    fn take(&mut self, word: &str) -> bool {
        let w: Vec<char> = word.chars().collect();
        let yes = self.sees(&w);
        if yes {
            self.at += w.len();
        }
        yes
    }

    fn digits(&mut self) -> Option<u32> {
        let from = self.at;
        while self.c.get(self.at).is_some_and(char::is_ascii_digit) {
            self.at += 1;
        }
        self.c[from..self.at].iter().collect::<String>().parse().ok()
    }

    /// 数 `3`・`((1)/(2))`
    fn number(&mut self) -> Option<Rat> {
        if let Some(n) = self.digits() {
            return Some(Rat::from(n));
        }
        let from = self.at;
        let mut read = || {
            (self.take("((") || self.take("(")).then_some(())?;
            let p = self.digits()?;
            self.take(")");
            self.take("/").then_some(())?;
            self.take("(");
            let q = self.digits().filter(|q| *q > 0)?;
            self.take("))").then_some(())?;
            Some(Rat::from(p) / Rat::from(q))
        };
        let out = read();
        if out.is_none() {
            self.at = from;
        }
        out
    }

    /// `f''` の階数
    fn head(&mut self) -> Option<usize> {
        if !self.sees(self.f) {
            return None;
        }
        self.at += self.f.len();
        let mut m = 0;
        while self.take("'") {
            m += 1;
        }
        if m == 0 && self.take("^((") {
            m = self.digits()? as usize;
            self.take("))").then_some(())?;
        }
        Some(m)
    }

    /// `(y)`
    fn at_point(&mut self) -> bool {
        let from = self.at;
        let yes = self.take("(") && self.sees(self.y) && {
            self.at += self.y.len();
            self.take(")")
        };
        if !yes {
            self.at = from;
        }
        yes
    }

    // ---- 1 つの数の y: 積はふつうの積 ----

    fn sum(&mut self) -> Option<Jets> {
        let mut out = Jets::new();
        let mut sign = if self.take("-") { -Rat::ONE } else { Rat::ONE };
        loop {
            for (k, v) in self.term()? {
                put(&mut out, k, v * sign.clone());
            }
            sign = if self.take("+") {
                Rat::ONE
            } else if self.take("-") {
                -Rat::ONE
            } else {
                return Some(out);
            };
        }
    }

    fn term(&mut self) -> Option<Jets> {
        let own = self.number();
        // 数だけの項 0・1 もよい
        let counted = own.is_some();
        let mut out = Jets::new();
        put(&mut out, Vec::new(), own.unwrap_or(Rat::ONE));
        let mut some = false;
        loop {
            self.take("*");
            let Some(f) = self.factor()? else { return (some || counted).then_some(out) };
            some = true;
            out = product(&out, &f);
        }
    }

    /// 因数 1 つ（無ければ `Some(None)`、読めなければ `None`）
    fn factor(&mut self) -> Option<Option<Jets>> {
        let base = if self.take("@gauss(") || self.take("(") {
            let v = self.sum()?;
            self.take(")").then_some(())?;
            v
        } else if self.sees(self.y) && self.c.get(self.at + self.y.len()) == Some(&'\'') {
            // y' は f(y)、y'' は f'(y)f(y)
            self.at += self.y.len();
            let mut m = 0;
            while self.take("'") {
                m += 1;
            }
            derived(m)
        } else if let Some(m) = self.head() {
            let mut v = jet(m);
            if !self.at_point() && m > 0 && self.take("(") {
                for j in 0..m {
                    if j > 0 {
                        self.take(",").then_some(())?;
                    }
                    v = product(&v, &self.sum()?);
                }
                self.take(")").then_some(())?;
            }
            v
        } else {
            return Some(None);
        };
        if self.take("^(") {
            let n = self.digits()?;
            self.take(")").then_some(())?;
            return Some(Some((0..n).fold(Jets::from([(Vec::new(), Rat::ONE)]), |p, _| product(&p, &base))));
        }
        Some(Some(base))
    }

    // ---- ベクトルでもよい書き方: f' は右の全部に掛かる ----

    fn forest(&mut self) -> Option<Forest> {
        let mut out = Forest::new();
        let mut sign = if self.take("-") { -Rat::ONE } else { Rat::ONE };
        loop {
            let c = self.number().unwrap_or(Rat::ONE);
            let t = self.tree()?;
            put(&mut out, t, c * sign.clone());
            sign = if self.take("+") {
                Rat::ONE
            } else if self.take("-") {
                -Rat::ONE
            } else {
                return Some(out);
            };
        }
    }

    fn tree(&mut self) -> Option<String> {
        let m = self.head()?;
        if m == 0 {
            return Some(tree(0, Vec::new()));
        }
        if self.take("(") {
            let mut all = vec![self.tree()?];
            while self.take(",") {
                all.push(self.tree()?);
            }
            return (self.take(")") && all.len() == m).then(|| tree(m, all));
        }
        (m == 1).then(|| self.tree().map(|t| tree(1, vec![t])))?
    }
}

/// 左の辺 $y^{(n)}$（n ≥ 2）の名前と階数
fn high(left: &str) -> Option<(String, usize)> {
    let e = crate::parser::parse_with(left, &[]).ok();
    match e {
        Some(Expr::Prime { name, order }) if order >= 2 => Some((name, order as usize)),
        Some(Expr::Binder { op, args, body, .. }) if op == "diff" => match (&*body, args.as_slice()) {
            (Expr::Var(n), [Expr::Num(k)]) if *k >= 2.0 && k.fract() == 0.0 && *k < 40.0 => Some((n.clone(), *k as usize)),
            _ => None,
        },
        _ => {
            // y^{(4)}
            let (name, k) = left.trim().strip_suffix("))")?.split_once("^((")?;
            let k: usize = k.trim().parse().ok().filter(|k| (2..40).contains(k))?;
            Some((crate::views::unwritten(name.trim()), k))
        }
    }
}

/// 反例を探すときの、m 階の微分の値
fn picked(m: usize, turn: usize) -> u32 {
    ((m * m + 1) * (turn + 1) + turn * m) as u32
}

/// 微分に [`picked`] の値を入れた値
fn sample(p: &Jets, turn: usize) -> Rat {
    p.iter().map(|(k, c)| k.iter().enumerate().fold(c.clone(), |v, (m, e)| (0..*e).fold(v, |v, _| v * Rat::from(picked(m, turn))))).fold(Rat::ZERO, |s, v| s + v)
}

/// 決めていない f の行（$y'=f(y)$ だけの行と、$y''=f'f$ などの主張）・$y'=F$ の行があるときの $y''=\dots$
pub(super) fn claim_row(row: &Row) -> Result<Option<Shaped>, String> {
    let s = row.source;
    if !(s.contains('\'') || s.contains("^((") || s.contains("@diff(")) || s.matches('=').count() != 1 || s.contains(['<', '>', '∈', '⦃', ',']) && !s.contains('(') {
        return Ok(None);
    }
    let Some((left, right)) = s.split_once('=') else { return Ok(None) };
    let squeeze = |t: &str| -> Vec<char> { t.chars().filter(|c| !c.is_whitespace()).collect() };
    // 決めていない関数の名前と、その引数
    let open = |text: &str| -> Option<(String, String)> {
        let (l, r) = text.split_once('=')?;
        let (y, _) = rate(&crate::parser::parse_with(l, &[]).ok()?)?;
        let (f, arg) = r.trim().strip_suffix(')')?.split_once('(')?;
        let f = f.trim();
        let name = crate::views::unwritten(f);
        // a(y) は、スライダー a との積かもしれない。関数の名前に使う文字だけ
        let plain = matches!(name.as_str(), "f" | "g" | "h" | "F" | "G" | "H" | "phi" | "psi" | "varphi");
        (plain && crate::views::unwritten(arg.trim()) == y && !crate::expand::is_defined(&name) && !row.params.contains_key(&name)).then(|| (y, f.to_string()))
    };
    if let Some((y, f)) = open(s) {
        let (y, f) = (screen_name(&y).to_string(), screen_name(&crate::views::unwritten(&f)).to_string());
        let all = trees(USUAL);
        let mut scene = Scene::new(format!("微分方程式 {y}′ = {f}({y})（{f} は決めていない関数）"));
        for n in 2..=USUAL {
            let whole: u64 = (1..=n as u64).product();
            let terms: Vec<String> = (0..all.len()).filter(|k| all[*k].order == n).map(|k| (whole / (all[k].symmetry * all[k].density), tree_text(&all, k))).map(|(c, t)| if c == 1 { t } else { format!("{c}{t}") }).collect();
            scene.note(format!("{y}{} = {}", "′".repeat(n), terms.join(" + ").replace('f', &f)));
        }
        scene.note(format!("{f} の式を別の行で決めると（{f}({y}) = {y}² など）、解の曲線を描きます"));
        return Ok(Some(Shaped::Scene(scene)));
    }
    let Some((y, n)) = high(left) else { return Ok(None) };
    let defs = crate::expand::current_defs();
    let lines: Vec<String> = defs.views.lines().iter().map(|l| l.to_string()).filter(|l| l.trim() != s && (l.contains('\'') || l.contains("@diff("))).collect();
    if let Some((_, f)) = lines.iter().find_map(|l| open(l).filter(|o| o.0 == y)) {
        let text = squeeze(right);
        let (name, own) = (squeeze(&f), squeeze(&crate::views::written(&y)));
        let read = || Reader { c: &text, at: 0, f: &name, y: &own };
        let mut r = read();
        let numbers = r.sum().filter(|_| r.at == text.len());
        let mut r = read();
        let vectors = r.forest().filter(|_| r.at == text.len());
        let Some(numbers) = numbers else { return Ok(None) };
        let (shown, f) = (screen_name(&y).to_string(), screen_name(&crate::views::unwritten(&f)).to_string());
        let rest = format!("{shown}′ = {f}({shown}) の解で、何回でも微分できるどの {f} でも");
        let truth = derived(n);
        let kind = match (numbers == truth, vectors.map(|v| v == forest(n))) {
            (true, Some(true)) => format!("成り立つ（真）。{rest}（{shown} がベクトルでも。木ごとの係数がすべて同じ）"),
            (true, None) => format!("成り立つ（真）。{rest}（{shown} は数 1 つ）"),
            (true, Some(false)) => format!("{shown} が数 1 つなら成り立つ（真）。ベクトルなら成り立たない（偽）。木ごとの係数が違い、枝の付き方の違う項は、数のときだけ同じ値になります"),
            (false, _) => {
                let Some((turn, a, b)) = (0..40).map(|t| (t, sample(&truth, t), sample(&numbers, t))).find(|(_, a, b)| a != b) else { return Ok(None) };
                let jets = (0..n).map(|m| format!("{f}{} = {}", "′".repeat(m), picked(m, turn))).collect::<Vec<_>>().join("、");
                format!("成り立たない（偽）。反例: {jets} となる点で、左辺 {a}・右辺 {b}").replace('-', "−")
            }
        };
        crate::expand::note_used(&f);
        return Ok(Some(Shaped::Scene(Scene::new(kind))));
    }
    Ok(followed(row, &lines, &y, n, right).map(|note| {
        let mut scene = Scene::default();
        scene.note(note);
        Shaped::Over(scene)
    }))
}

/// $y'=y^2$ の行があるときの $y''=2y^3$: その解で成り立つか
fn followed(row: &Row, lines: &[String], y: &str, n: usize, right: &str) -> Option<String> {
    if y != "y" || row.params.contains_key("x") {
        return None;
    }
    let mut first = lines.iter().filter_map(|l| {
        let (e, _) = parts(l)?;
        let [(name, by, r)] = e.as_slice() else { return None };
        (name == y && by.as_ref().is_none_or(|v| v == "x")).then(|| r.clone())
    });
    let (one, None) = (first.next()?, first.next()) else { return None };
    let open = |e: &Expr| -> Option<Term> {
        let mut used = Vec::new();
        e.collect_vars(&mut used);
        used.iter().all(|v| v == "x" || v == "y" || row.params.contains_key(v) || crate::expand::is_defined(v)).then_some(())?;
        vanish::expr_with(e, row.params, &[]).ok().map(|t| t.0)
    };
    let f = open(&one)?;
    // 右に書いた y′・y″ は、もう分かっている式に
    const HELD: [&str; 6] = ["#d1", "#d2", "#d3", "#d4", "#d5", "#d6"];
    let written = crate::parser::parse_with(right, &crate::expand::names()).ok()?;
    let put = written.rewrite(&|e| match e {
        Expr::Prime { name, order } if name == y && (*order as usize) < n => HELD.get(*order as usize - 1).map(|h| Expr::Var((*h).into())),
        _ => None,
    });
    let mut used = Vec::new();
    put.collect_vars(&mut used);
    used.iter().all(|v| v == "x" || v == "y" || HELD.contains(&v.as_str()) || row.params.contains_key(v) || crate::expand::is_defined(v)).then_some(())?;
    let mut want = vanish::expr_with(&put, row.params, &HELD.map(String::from)).ok()?.0;
    let step = |t: &Term| -> Option<Term> {
        use crate::exact::{diff::diff, term::{add, mul}};
        Some(add(vec![diff(t, "x").ok()?, mul(vec![diff(t, "y").ok()?, f.clone()])]))
    };
    let mut made = f.clone();
    for k in 1..n {
        if let Some(h) = HELD.get(k - 1) {
            want = crate::exact::diff::subst(&want, h, &made);
        }
        made = step(&made)?;
    }
    let gap = crate::exact::commands::expand(&crate::exact::term::sub(made.clone(), want));
    let words = |t: &Term| words_of(&vanish::simple(&crate::exact::commands::expand(t), &Default::default()));
    let (given, own) = (words(&f).unwrap_or_else(|| "f(x, y)".into()), words(&made));
    let head = format!("y′ = {given} の解では、y{} = {}", "′".repeat(n), own.unwrap_or_else(|| "（長い式）".into()));
    Some(match vanish::decide(&gap, &Default::default(), &[], row.params) {
        Zero::Always(_) => format!("{head}。この行の式は、その解で成り立ちます（真）"),
        Zero::Never(p, d) => format!("{head}。この行の式は、その解では成り立ちません（偽）。{}左 − 右 = {}", if p.is_empty() { String::new() } else { format!("{} のとき、", vanish::point_text(&p)) }, crate::critical::num_text(d)),
        Zero::Unknown => format!("{head}。この行の式と同じかは、式の計算では決められません"),
    })
}

// ---------------------------------------------------------------------------
// ルンゲ・クッタの表
// ---------------------------------------------------------------------------

/// 表を調べた結果: 次数と、初めて合わない木（木の並び・番号・表の重み）
struct Order {
    stages: usize,
    order: usize,
    all: Vec<Tree>,
    k: usize,
    weight: Term,
}

const HOW: &str = "ルンゲ・クッタの次数は rkorder(A, b) と書きます（A は s×s の行列、b は成分が s 個のベクトル）";

/// 表の次数（木の重み $\sum_ib_i\prod\cdots=\frac1\gamma$ が、何次の木まで全部合うか）
fn order(a: &Expr, b: &Expr, params: &crate::eval::Params) -> Result<Order, String> {
    let defs = crate::expand::current_defs();
    let value = |e: &Expr| -> Result<EMat, String> {
        let t = crate::exact::convert::Converter::new(&defs, params).term(e).map_err(|s| match s {
            crate::exact::Stop::NotFound(s) | crate::exact::Stop::NotExist(s) => s,
            crate::exact::Stop::TimeUp => "計算が大きすぎます".into(),
        })?;
        Ok(EMat::of_term(&t).unwrap_or(EMat { rows: 1, cols: 1, a: vec![t] }))
    };
    let (a, b) = (value(a)?, value(b)?);
    let s = b.a.len();
    if a.rows != a.cols || a.rows != s || b.rows.min(b.cols) != 1 {
        return Err(HOW.into());
    }
    if a.a.iter().chain(&b.a).any(|t| !t.is_number()) {
        return Err("rkorder(A, b) の成分は、数にしてください".into());
    }
    // s 段の表の次数は 2s を超えないので、必ずどこかで合わなくなる
    for top in 1..=2 * s + 1 {
        let all = trees(top);
        let w = weight(&all, &a.a, &b.a);
        for (k, t) in all.iter().enumerate().filter(|(_, t)| t.order == top) {
            let gap = crate::exact::term::sub(w[k].clone(), Term::rat(1, t.density));
            let same = gap.is_zero() || crate::exact::ball::is_zero(&crate::exact::commands::expand(&gap), &mut Vec::new()).ok_or("木の重みが合うかを決められません")?;
            if !same {
                return Ok(Order { stages: s, order: top - 1, weight: w[k].clone(), k, all });
            }
        }
    }
    Err("表の次数を決められません".into())
}

/// 式の中の $\operatorname{rkorder}(A,b)$
pub(crate) fn order_value(x: &mut crate::expand::Expander, args: &[Expr]) -> Result<crate::expand::Val, String> {
    let [a, b] = args else { return Err(HOW.into()) };
    Ok(crate::expand::Val::S(Expr::Num(order(a, b, x.params)?.order as f64)))
}

/// $\operatorname{rkorder}(A,b)$ の行
pub fn order_row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let [a, b] = args.as_slice() else { return Err(HOW.into()) };
    let read = |text: &str| crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string());
    let o = order(&read(&a.text)?, &read(&b.text)?, row.params)?;
    super::super::note_sliders(row.source, row.params);
    let words = |t: &Term| crate::derivatives::show::term_text(t).unwrap_or_else(|| "（長い式）".into());
    let (p, wrong) = (o.order, &o.all[o.k]);
    let mut scene = Scene::new(format!("ルンゲ・クッタの表（{} 段）の次数は {p}", o.stages));
    scene.note(if p == 0 {
        "1 次の条件（b の成分の和が 1）が合いません".to_string()
    } else {
        format!("{p} 次までの木（{} 本）では、表の重みがすべて 1/γ と同じです", o.all.iter().filter(|t| t.order <= p).count())
    });
    scene.note(format!("{} 次の木 {} では、表の重みが {}、要る値は 1/γ = {}", p + 1, tree_text(&o.all, o.k), words(&o.weight), words(&Term::rat(1, wrong.density))));
    let gap = crate::exact::term::sub(o.weight.clone(), Term::rat(1, wrong.density));
    scene.note(format!("差は {}", sized(crate::exact::ball::value(&gap, 64).map_or(f64::NAN, |v| v.to_f64().0))));
    Ok(Shaped::Scene(scene))
}
