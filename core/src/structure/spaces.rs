//! 距離の構造 $(D,d)$ と、集合の族 $(X,\mathcal T)$

use super::draw::{self, Graph};
use super::laws::{asked, Found, Outcome};
use super::{button, dims, elements, letters};
use crate::algebra::eval::Elem;
use crate::algebra::{hidden, plane, Form, Source};
use crate::exact::num::Rat;
use crate::scene::Scene;
use crate::value_logic::finite::Truth;
use crate::views::Row;

/// 距離の値 1 つ
#[derive(Debug, Clone)]
struct Value {
    v: f64,
    /// 分数で計算できたか
    exact: Option<Rat>,
}

impl Value {
    fn text(&self) -> String {
        self.exact.as_ref().map_or_else(|| crate::limit::number_text(self.v), |r| r.to_string())
    }
}

/// 全部の組の距離（値の無い組は None）
struct Distances {
    names: Vec<String>,
    at: Vec<Option<Value>>,
    /// 全部を分数で計算した
    exact: bool,
}

impl Distances {
    fn new(k: &str, points: &[Vec<Rat>], row: &Row) -> Result<Distances, String> {
        let d = points.first().map_or(1, |p| p.len());
        let vars = letters(&[d, d]).ok_or("元の成分が多すぎます")?.concat();
        let text = format!("{}({})", hidden(k, "dist"), vars.join(","));
        let e = crate::parser::parse_with(&text, &crate::expand::names()).map_err(|e| format!("{k} の距離の式を読めません: {e}"))?;
        let mut truth = Truth::new(row.params);
        let names = points.iter().map(|p| if let [v] = p.as_slice() { v.to_string() } else { format!("({})", p.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")) }).collect();
        let n = points.len();
        let mut at: Vec<Option<Value>> = Vec::with_capacity(n * n);
        for a in points {
            for b in points {
                let env: Vec<(String, Rat)> = vars.iter().cloned().zip(a.iter().chain(b).cloned()).collect();
                at.push(truth.value_at(&env, &e).map(|r| Value { v: r.to_f64().value(), exact: Some(r) }));
            }
        }
        crate::expand::note_params(&truth.used);
        let mut exact = true;
        if at.iter().any(Option::is_none) {
            // 根号などは小数で
            let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
            let programs = row.program(&text, &refs)?;
            let [p] = programs.as_slice() else { return Err(format!("{k} の距離の値が、数 1 つになりません")) };
            let columns: Vec<Vec<f64>> = (0..2 * d).map(|j| points.iter().flat_map(|a| points.iter().map(move |b| if j < d { a[j].to_f64().value() } else { b[j - d].to_f64().value() })).collect()).collect();
            let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
            let mut out = vec![0.0; n * n];
            p.eval_batch_real(&inputs, &mut out);
            for (a, v) in at.iter_mut().zip(out) {
                if a.is_none() && v.is_finite() {
                    exact = false;
                    *a = Some(Value { v, exact: None });
                }
            }
        }
        Ok(Distances { names, at, exact })
    }

    fn get(&self, a: usize, b: usize) -> Option<&Value> {
        self.at[a * self.names.len() + b].as_ref()
    }

    /// $x > y+z$ か（小数の計算なら、丸めの分の幅を付ける）
    fn exceeds(x: &Value, y: &Value, z: &Value) -> bool {
        match (&x.exact, &y.exact, &z.exact) {
            (Some(x), Some(y), Some(z)) => *x > y.clone() + z.clone(),
            _ => x.v > (y.v + z.v) + 1e-9 * (1.0 + x.v.abs()),
        }
    }

    fn same(x: &Value, y: &Value) -> bool {
        match (&x.exact, &y.exact) {
            (Some(x), Some(y)) => x == y,
            _ => (x.v - y.v).abs() <= 1e-9 * (1.0 + x.v.abs()),
        }
    }

    /// 4 つの条件。`whole`: 台のすべての点か（ちがえば、選んだ点で反例を探しただけ）
    fn laws(&self, whole: bool) -> Vec<Found> {
        let n = self.names.len();
        let name = |a: usize| &self.names[a];
        let made = |what: &str, count: usize, bad: Option<(String, Vec<[usize; 2]>)>| match bad {
            None if whole && self.exact => Found::new(what, Outcome::Holds(count as u64)),
            None if whole => Found::new(what, Outcome::Open(format!("{} 組すべてを小数で計算して、反例なし", crate::timing::count_text(count as f64)))),
            None => Found::new(what, Outcome::Sought(count as u64)),
            Some((why, v)) => Found { marks: v.iter().map(|p| p.map(|x| x as u32)).collect(), ..Found::new(what, Outcome::Fails(why)) },
        };
        let pairs = || (0..n).flat_map(move |a| (0..n).map(move |b| (a, b)));
        let missing = pairs().find(|&(a, b)| self.get(a, b).is_none()).map(|(a, b)| (format!("d({}, {}) の値が決まらない", name(a), name(b)), vec![[a, b]]));
        let negative = pairs().find_map(|(a, b)| self.get(a, b).filter(|v| v.v < 0.0).map(|v| (format!("d({}, {}) = {}", name(a), name(b), v.text()), vec![[a, b]])));
        let zero = pairs().find_map(|(a, b)| {
            let v = self.get(a, b)?;
            let null = v.exact.as_ref().map_or(v.v.abs() <= 1e-12, |r| *r == Rat::ZERO);
            (null != (a == b)).then(|| (format!("d({}, {}) = {}", name(a), name(b), v.text()), vec![[a, b]]))
        });
        let symmetric = pairs().find_map(|(a, b)| {
            let (x, y) = (self.get(a, b)?, self.get(b, a)?);
            (!Self::same(x, y)).then(|| (format!("d({0}, {1}) = {2}、d({1}, {0}) = {3}", name(a), name(b), x.text(), y.text()), vec![[a, b], [b, a]]))
        });
        let triangle = pairs().find_map(|(a, c)| {
            let x = self.get(a, c)?;
            (0..n).find_map(|b| {
                let (y, z) = (self.get(a, b)?, self.get(b, c)?);
                Self::exceeds(x, y, z).then(|| (format!("x = {0}, y = {1}, z = {2}: d(x, z) = {3} > d(x, y) + d(y, z) = {4} + {5}", name(a), name(b), name(c), x.text(), y.text(), z.text()), vec![[a, c], [a, b], [b, c]]))
            })
        });
        vec![
            made("値が 0 以上", n * n, missing.or(negative)),
            made("0 になるのは同じ点だけ", n * n, zero),
            made("対称", n * n, symmetric),
            made("三角不等式", n * n * n, triangle),
        ]
    }
}

/// 無限の台で、反例を探す点
fn samples(text: &str, d: usize, row: &Row) -> Vec<Vec<Rat>> {
    let r = |a: i64, b: i64| Rat::from(crate::exact::num::Int::from(a)) / Rat::from(crate::exact::num::Int::from(b));
    let line: Vec<Rat> = match d {
        1 => (-4..=4).map(|k| r(k, 1)).chain([r(1, 2), r(-1, 2), r(1, 3), r(5, 2), r(7, 1), r(-10, 1), r(1, 10), r(9, 10)]).collect(),
        2 => [r(0, 1), r(1, 1), r(-1, 1), r(2, 1), r(1, 2), r(-3, 1)].to_vec(),
        _ => [r(0, 1), r(1, 1), r(-1, 1)].to_vec(),
    };
    let mut out: Vec<Vec<Rat>> = vec![Vec::new()];
    for _ in 0..d {
        out = out.iter().flat_map(|p| line.iter().map(move |v| p.iter().cloned().chain([v.clone()]).collect())).collect();
    }
    let vars = letters(&[d]).unwrap_or_default().concat();
    let inside = crate::parser::parse_formula(&format!("{}∈{text}", super::packed(&vars)), &crate::expand::names()).ok();
    let mut truth = Truth::new(row.params);
    out.retain(|p| inside.as_ref().is_none_or(|f| truth.at(vars.iter().cloned().zip(p.iter().cloned()).collect(), f) == Ok(true)));
    out
}

pub(crate) fn distance(row: &Row, k: &str, s: &Source, name: &str) -> Result<Scene, String> {
    let c = s.carrier.as_ref().ok_or("台がありません")?;
    let d = dims(c);
    let shown = crate::generic::shown(k);
    let ball = |c: &str, r: &str| button("球 B を描く", &[format!("B_{{{shown}}}({c},{r})")]);
    if c.form != Form::Infinite {
        let (elems, _) = elements(k, c, row.params)?;
        let points: Vec<Vec<Rat>> = elems
            .iter()
            .map(|e| match e {
                Elem::Num(v) => Ok(vec![v.clone()]),
                Elem::Tuple(v) => Ok(v.clone()),
                _ => Err(format!("{name} の元は、数か数の組にしてください（距離を式で計算するため）")),
            })
            .collect::<Result<_, _>>()?;
        let table = Distances::new(k, &points, row)?;
        let mut out = Scene::new(format!("構造 {name}（距離。点 {} 個）", points.len()));
        let found = table.laws(true);
        super::tell(&mut out, &found);
        if row.draw {
            let broken = found.iter().find(|f| f.out.fails());
            if d == 2 && row.settings.text("draw") != Some("table") {
                draw::points_with_distances(row, &mut out, &points, &table.names, &|a, b| table.get(a, b).map(Value::text), broken);
            } else {
                let values: Vec<f64> = table.at.iter().map(|v| v.as_ref().map_or(f64::NAN, |v| v.v)).collect();
                let texts: Vec<String> = table.at.iter().map(|v| v.as_ref().map_or("なし".into(), Value::text)).collect();
                draw::distance_table(&mut out, &table.names, &values, &texts, broken);
            }
        }
        return Ok(out);
    }
    let mut out = Scene::new(format!("構造 {name}（距離。点は無限個）"));
    let points = samples(&c.text, d, row);
    let table = Distances::new(k, &points, row)?;
    let mut found = table.laws(false);
    if d == 1 {
        // 数直線の上は、式の計算で決まることがある
        let set = crate::algebra::world().set_name(k)?;
        let f = |a: &str, b: &str| format!("{}({a},{b})", hidden(k, "dist"));
        let all = |v: &str| v.chars().map(|c| format!("@forall({c}∈{set}) ")).collect::<String>();
        let texts = [
            format!("{}{}>=0", all("xy"), f("x", "y")),
            format!("{}({}=0⇔x=y)", all("xy"), f("x", "y")),
            format!("{}{}={}", all("xy"), f("x", "y"), f("y", "x")),
            format!("{}{}<={}+{}", all("xyz"), f("x", "z"), f("x", "y"), f("y", "z")),
        ];
        for (f, t) in found.iter_mut().zip(&texts) {
            if !f.out.fails() {
                match asked(t, row.params) {
                    Outcome::Open(_) => {}
                    o => f.out = o,
                }
            }
        }
    }
    super::tell(&mut out, &found);
    let center = if d == 1 { "0".to_string() } else { format!("({})", vec!["0"; d].join(",")) };
    if d <= 2 {
        out.actions.push(ball(&center, "1"));
    }
    if let (Some(f), 2, true) = (found.iter().find(|f| f.out.fails()), d, row.draw) {
        // 反例の 3 点だけを描く
        let mut used: Vec<usize> = f.marks.iter().flatten().map(|x| *x as usize).collect();
        used.sort_unstable();
        used.dedup();
        let points: Vec<Vec<Rat>> = used.iter().map(|a| points[*a].clone()).collect();
        let names: Vec<String> = used.iter().map(|a| table.names[*a].clone()).collect();
        let at = |x: &u32| used.iter().position(|a| *a == *x as usize).unwrap_or(0) as u32;
        let marks = f.marks.iter().map(|m| [at(&m[0]), at(&m[1])]).collect();
        let f = Found { marks, ..f.clone() };
        draw::points_with_distances(row, &mut out, &points, &names, &|a, b| table.get(used[a], used[b]).map(Value::text), Some(&f));
    } else if plane(&c.text).is_some() || c.text == "ℝ" {
        out.note(format!("この行に図はありません。下のボタンか B_{shown}(c, r) の行で、中心 c・半径 r の球を描けます"));
    }
    Ok(out)
}

/// 集合の族
pub(crate) fn family(row: &Row, k: &str, s: &Source, name: &str) -> Result<Scene, String> {
    let (c, t) = (s.carrier.as_ref().ok_or("台がありません")?, s.other.as_ref().ok_or("集合の族がありません")?);
    let (points, _) = elements(k, c, row.params)?;
    let shown = crate::algebra::from_tables(k, points, Default::default());
    let names: Vec<String> = (0..shown.elems.len()).map(|a| shown.text(a as u32)).collect();
    let (sets, atoms) = elements(k, t, row.params)?;
    if names.len() > 60 {
        return Err(format!("{name} の点が {} 個あります（集合の族は、60 個までの点で調べます）", names.len()));
    }
    // 族の集合を、点の番号の集まりに
    let mut codes: Vec<u64> = Vec::new();
    for e in &sets {
        let Elem::Set(v) = e else { return Err(format!("{name} の 2 つ目の成分は、集合を並べた集合にしてください")) };
        let mut code = 0u64;
        for a in v {
            let atom = &atoms[*a as usize];
            let at = names.iter().position(|n| n == atom).ok_or_else(|| format!("{name} の族の集合に、台に無い点 {atom} が入っています"))?;
            code |= 1 << at;
        }
        codes.push(code);
    }
    // 2 個ずつの組だけの族は、グラフの辺（∅ が無いので、位相にはならない）
    if !codes.is_empty() && codes.iter().all(|c| c.count_ones() == 2) {
        let edges: Vec<(usize, usize)> = codes.iter().map(|c| (c.trailing_zeros() as usize, 63 - c.leading_zeros() as usize)).collect();
        return Ok(graph(row, name, &names, &edges));
    }
    let whole = if names.len() == 64 { u64::MAX } else { (1u64 << names.len()) - 1 };
    let tell = |c: u64| if c == 0 { "∅".to_string() } else { format!("{{{}}}", (0..names.len()).filter(|a| c >> a & 1 == 1).map(|a| names[a].clone()).collect::<Vec<_>>().join(", ")) };
    let has = |c: u64| codes.contains(&c);
    let n = codes.len() as u64;
    let (found, missing) = open_sets(&codes, whole, &tell);
    let mut out = Scene::new(format!("構造 {name}（集合の族。点 {} 個・集合 {n} 個）", names.len()));
    super::tell(&mut out, &found);
    if found.iter().all(|f| f.out.holds()) {
        out.note("3 つともそろう（集合が有限個なので、いくつ合わせても入る。開集合の族＝位相になる）");
        if codes.iter().all(|c| has(whole & !c)) {
            out.note("補集合もいつも入る");
        }
    }
    let space = crate::views::finite_topology::Space { points: Vec::new(), names: names.clone(), sets: codes.clone() }.sorted();
    let family = s.from.last().filter(|_| crate::views::set_of_sets::name_of(&t.text).is_some());
    if crate::views::finite_topology::attach(row, &mut out, &space, family.map(String::as_str), missing.as_ref().map(|m| m.0)) {
        return Ok(out);
    }
    if row.draw {
        draw::family(&mut out, Graph::circle(&(0..names.len()).collect::<Vec<_>>(), &names), &codes, missing, &tell);
    }
    Ok(out)
}

/// 図に描く頂点と辺の数（数と、つながりは、いくつでも答える）
const VERTICES: usize = 200;
const EDGES: usize = 5000;

/// 無向グラフ $G=(V,E)$、$E\subseteq\{\{a,b\}\mid a,b\in V\}$: 頂点を円に並べ、辺を線で結ぶ
pub(crate) fn graph(row: &Row, name: &str, names: &[String], edges: &[(usize, usize)]) -> Scene {
    let n = names.len();
    let mut edges = edges.to_vec();
    edges.sort_unstable();
    edges.dedup();
    let mut out = Scene::new(format!("構造 {name}（グラフ。頂点 {n} 個・辺 {} 本）", edges.len()));
    let mut degrees = vec![0usize; n];
    // 辺でつながる頂点の集まり（集まりの番号）
    let mut part: Vec<usize> = (0..n).collect();
    for &(a, b) in &edges {
        degrees[a] += 1;
        degrees[b] += 1;
        let (from, to) = (part[a], part[b]);
        part.iter_mut().filter(|p| **p == from).for_each(|p| *p = to);
    }
    part.sort_unstable();
    part.dedup();
    let (least, most) = (degrees.iter().min().copied().unwrap_or(0), degrees.iter().max().copied().unwrap_or(0));
    out.note(if least == most { format!("どの頂点からも、辺が {least} 本出る（正則）") } else { format!("1 つの頂点から出る辺は {least}〜{most} 本") });
    out.note(if part.len() == 1 { "どの 2 つの頂点も、辺をたどって行き来できる（連結）".to_string() } else { format!("辺をたどって行き来できる集まりは {} 個", part.len()) });
    if row.draw && (n > VERTICES || edges.len() > EDGES) {
        out.note(format!("図は、頂点 {VERTICES} 個・辺 {EDGES} 本まで描きます"));
    } else if row.draw {
        let g = Graph::circle(&(0..n).collect::<Vec<_>>(), names);
        for &(a, b) in &edges {
            g.link(&mut out, a, b);
        }
        g.nodes(&mut out);
    }
    out
}

/// 位相の 3 つの条件と、壊れた所（足りない集合と、その元になった 2 つ）
pub(crate) fn open_sets(codes: &[u64], whole: u64, tell: &dyn Fn(u64) -> String) -> (Vec<Found>, Option<(u64, Vec<u64>)>) {
    let set: std::collections::HashSet<u64> = codes.iter().copied().collect();
    let has = |c: u64| set.contains(&c);
    let n = codes.len() as u64;
    // 作られる位相と同じ数なら、もう閉じている（組を 1 つずつ見なくてよい）
    let closed = has(0) && has(whole) && crate::views::finite_topology::generated(codes, whole).is_some_and(|all| all.len() == set.len());
    let pair = |op: &dyn Fn(u64, u64) -> u64| codes.iter().enumerate().flat_map(|(j, a)| codes[j..].iter().map(move |b| (*a, *b))).take(if closed { 0 } else { usize::MAX }).find(|(a, b)| !has(op(*a, *b)));
    let (union, meet) = (pair(&|a, b| a | b), pair(&|a, b| a & b));
    let ends = match (has(0), has(whole)) {
        (true, true) => Outcome::Holds(2),
        (false, _) => Outcome::Fails("∅ が入っていない".into()),
        _ => Outcome::Fails(format!("全体 {} が入っていない", tell(whole))),
    };
    let shut = |found: Option<(u64, u64)>, sign: char, op: &dyn Fn(u64, u64) -> u64| match found {
        None => Outcome::Holds(n * (n + 1) / 2),
        Some((a, b)) => Outcome::Fails(format!("{} {sign} {} = {} が入っていない", tell(a), tell(b), tell(op(a, b)))),
    };
    let missing = match (&ends, union, meet) {
        (Outcome::Fails(_), _, _) if has(0) => Some((whole, Vec::new())),
        (Outcome::Fails(_), _, _) => Some((0, Vec::new())),
        (_, Some((a, b)), _) => Some((a | b, vec![a, b])),
        (_, _, Some((a, b))) => Some((a & b, vec![a, b])),
        _ => None,
    };
    let found = vec![
        Found::new("∅ と全体が入る", ends),
        Found::new("2 つの和集合が入る", shut(union, '∪', &|a, b| a | b)),
        Found::new("2 つの共通部分が入る", shut(meet, '∩', &|a, b| a & b)),
    ];
    (found, missing)
}
