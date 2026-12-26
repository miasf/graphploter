//! 折れ線・有限個の点の凸包・その合併の図（$C=\bigcup_j[p_j,p_{j+1}]$・$K_k=C\cup\bigcup_{j<k}\operatorname{conv}\{0,p_j,p_{j+1}\}$）。
//! 行を 1 つの形 `@hulls(…)` に直すのは [`crate::textbook::hulls`]。
//!
//! - 部品 1 つは、有限個の点の凸包（点・線分・三角形・多面体）。点の成分は、いくつでもよい
//! - 図は、画面の座標に射影した頂点の凸包（凸包の射影は、射影の凸包）。4 次元からは、次元の設定・回転・表示する座標に従う
//! - 部品が三角形までなら、頂点・辺・三角形の数と、オイラー標数 V − E + F・つながった部分・穴の数を言う。穴の数は、部品が共通の頂点・辺でだけ
//!   出会うときのものなので、平面では確かめ、確かめられなければ条件を付けて言う
//! - テストは `core/tests/hulls.rs`

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use super::set_of_sets::{matching, split};
use super::{Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{Expr, Formula};
use crate::scene::{Layer, Role, Scene, BREAK};
use crate::textbook::hulls::NAME;

pub(crate) const LABEL: &str = "折れ線・凸包の合併";

type P = [f64; 3];

/// 行の中身: 名前・番号の文字・部品の文
#[derive(Debug, Clone)]
struct Written {
    name: String,
    letter: Option<String>,
    parts: Vec<String>,
}

fn written(line: &str) -> Option<Written> {
    let mark = format!("@{NAME}(");
    let at = line.find(&mark)?;
    let inner = line[at + mark.len()..].trim_end().strip_suffix(')')?;
    let left = line[..at].trim().trim_end_matches('=').trim();
    let (name, letter) = match left.split_once("_(") {
        Some((n, l)) => (n, Some(l.trim_end_matches(')').to_string())),
        None => (left, None),
    };
    Some(Written { name: super::unwritten(name), letter, parts: split(inner, |c| c == ';').into_iter().map(String::from).collect() })
}

/// 名前 `n` が折れ線・凸包の合併なら、所属などにまだ使えないと言う文
pub(crate) fn not_a_set(n: &str) -> Option<String> {
    let defs = crate::expand::current_defs();
    let own = defs.views.get(n).is_some_and(|c| c.label == LABEL);
    own.then(|| format!("{} は点を結ぶ折れ線・凸包の合併です。図・頂点と穴の数は出せますが、所属などの集合の計算は、まだ判定できません", crate::expand::pretty_name(n)))
}

pub fn claim(line: &str, _known: &Known) -> Option<Claim> {
    if !line.contains(NAME) {
        return None;
    }
    let w = written(line).filter(|w| !w.name.is_empty())?;
    let mut c = Claim::new(LABEL, line, &[&w.name]);
    c.data = Some(Rc::new(w));
    Some(c)
}

/// 部品の頂点（部品ごと）
#[derive(Default)]
struct Found {
    parts: Vec<Vec<Vec<f64>>>,
    /// 時間の中で並べ切れなかった
    cut: bool,
}

struct Reader<'a, 'b> {
    x: &'a mut Expander<'b>,
    job: crate::timing::Job,
    out: Found,
}

/// 文字に入れる値
type At = Vec<(String, f64)>;

fn put(at: &At) -> impl Fn(&str) -> Option<Expr> + '_ {
    move |v: &str| at.iter().rev().find(|a| a.0 == v).map(|a| Expr::Num(a.1))
}

impl Reader<'_, '_> {
    fn parse(&self, text: &str) -> Result<Expr, String> {
        crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.message)
    }

    /// 頂点 1 つ（`0` は原点。成分の数は後でそろえる）
    fn vertex(&mut self, e: &Expr) -> Result<Vec<f64>, String> {
        let items = match self.x.val(e)? {
            Val::S(Expr::Tuple(v)) => v,
            Val::S(Expr::Matrix { items, .. }) => items,
            Val::S(e) => vec![e],
            Val::Fn { .. } => return Err("線分・凸包の頂点には、点を書いてください".into()),
        };
        let v = items.iter().map(|e| self.x.number(e, "頂点の座標")).collect::<Result<Vec<f64>, _>>()?;
        match v.as_slice() {
            [0.0] => Ok(Vec::new()),
            [_] => Err("線分・凸包の頂点には、点を書いてください（数と点が混ざっています）".into()),
            _ if v.iter().all(|v| v.is_finite()) => Ok(v),
            _ => Err("頂点の座標が、有限の数になりません".into()),
        }
    }

    fn line(&mut self, w: &Written, at: &At, depth: usize) -> Result<(), String> {
        if depth > 16 {
            return Err(format!("{} の決め方が、自分自身を使っています", crate::expand::pretty_name(&w.name)));
        }
        for part in &w.parts {
            if part.starts_with("((") {
                self.run(part, at)?;
            } else {
                self.named(part, at, depth)?;
            }
        }
        Ok(())
    }

    /// ほかの行の折れ線・凸包 `C`・`K_(2)`・`K_2`
    fn named(&mut self, text: &str, at: &At, depth: usize) -> Result<(), String> {
        let (name, index) = match text.split_once("_(") {
            Some((n, i)) => (super::unwritten(n), Some(self.parse(i.strip_suffix(')').unwrap_or(i))?)),
            None => {
                let whole = super::unwritten(text);
                match crate::expand::split_subscript(&whole).filter(|_| self.x.defs.views.get(&whole).is_none()) {
                    Some((h, d)) => (h.to_string(), Some(Expr::Num(d.parse().unwrap_or(f64::NAN)))),
                    None => (whole, None),
                }
            }
        };
        let shown = crate::expand::pretty_name(&name);
        let Some(c) = self.x.defs.views.used(&name, self.x.params) else { return Err(format!("{shown} は、点を結ぶ折れ線・凸包の行で決めてください")) };
        let Some(w) = c.data.as_ref().and_then(|d| d.downcast_ref::<Written>()).cloned() else { return Err(format!("{shown} は、折れ線・凸包の合併には、まだ使えません")) };
        let mut own = At::new();
        match (&w.letter, index) {
            (Some(l), Some(i)) => {
                let k = self.x.integer(&i.substitute(&put(at)), &format!("{shown} の番号"))?;
                own.push((l.clone(), k as f64));
            }
            (None, None) => {}
            (Some(l), None) => return Err(format!("{shown} は、番号 {} を付けて使ってください", crate::expand::pretty_name(l))),
            (None, Some(_)) => return Err(format!("{shown} に番号は付きません")),
        }
        self.line(&w, &own, depth + 1)
    }

    /// 番号ごとの部品 `((j),(0<=j<=n-1),(p_(j),p_(j+1)),(0))`
    fn run(&mut self, part: &str, at: &At) -> Result<(), String> {
        let bad = || "折れ線・凸包の部品の形が読めません".to_string();
        let fields: Vec<&str> = split(&part[1..matching(part).ok_or_else(bad)?], |c| c == ',').into_iter().map(|f| f[1..f.len() - 1].trim()).collect();
        let [letters, condition, points, whole] = fields.as_slice() else { return Err(bad()) };
        let letters: Vec<String> = split(letters, |c| c == ',').into_iter().filter(|l| !l.is_empty()).map(super::unwritten).collect();
        let outer: At = at.iter().filter(|a| !letters.contains(&a.0)).cloned().collect();
        let put = put(&outer);
        let points = split(points, |c| c == ',').into_iter().map(|t| Ok(self.parse(t)?.substitute(&put))).collect::<Result<Vec<Expr>, String>>()?;
        if letters.is_empty() {
            let v = points.iter().map(|e| self.vertex(e)).collect::<Result<Vec<_>, _>>()?;
            self.out.parts.push(v);
            return Ok(());
        }
        let names = letters.iter().map(|l| crate::expand::pretty_name(l)).collect::<Vec<_>>().join(", ");
        let values: Vec<Vec<f64>> = if *condition == "⊤" {
            self.open_range(&letters, &points)?
        } else {
            let f: Formula = crate::bound::naming(&letters, || crate::parser::parse_formula(condition, &crate::expand::names())).map_err(|e| format!("番号 {names} の範囲が読めません: {}", e.message))?;
            let f = f.rewrite_exprs(&|e| Some(e.substitute(&put)));
            self.x.enumerate(&letters, &f).map_err(|e| format!("番号 {names} の範囲が決まりません（{e}）"))?
        };
        let mut hull = Vec::new();
        for (n, v) in values.iter().enumerate() {
            if n % 64 == 63 && self.job.out_of_time() {
                self.out.cut = true;
                break;
            }
            let own = |name: &str| letters.iter().position(|l| l == name).map(|k| Expr::Num(v[k]));
            let v = points.iter().map(|e| self.vertex(&e.substitute(&own))).collect::<Result<Vec<_>, _>>()?;
            if *whole == "1" {
                hull.extend(v);
            } else {
                self.out.parts.push(v);
            }
        }
        if !hull.is_empty() && !self.out.cut {
            self.out.parts.push(hull);
        }
        Ok(())
    }

    /// 範囲を書いていない $\bigcup_j[p_j,p_{j+1}]$: 使う点の全部が、族の範囲に入る番号
    fn open_range(&mut self, letters: &[String], points: &[Expr]) -> Result<Vec<Vec<f64>>, String> {
        let names = letters.iter().map(|l| crate::expand::pretty_name(l)).collect::<Vec<_>>().join(", ");
        let ask = || format!("番号 {names} の範囲を書いてください（⋃ の下に {names}=0、上に n-1 など）");
        let [letter] = letters else { return Err(ask()) };
        let mut families = Vec::new();
        for e in points {
            e.rewrite(&|n| {
                if let Expr::Index { name, .. } = n {
                    FAMILIES.with(|f| f.borrow_mut().push(name.clone()));
                }
                None
            });
        }
        families.append(&mut FAMILIES.with(|f| f.take()));
        let (lo, hi) = families.iter().find_map(|n| super::index_rows::extent(self.x, n)).ok_or_else(ask)?;
        let mut out = Vec::new();
        for k in lo - 8..=hi + 8 {
            let own = |name: &str| (name == letter).then(|| Expr::Num(k as f64));
            let mut inside = true;
            for e in points {
                match self.vertex(&e.substitute(&own)) {
                    Ok(_) => {}
                    Err(e) if e.contains(super::index_rows::OUTSIDE) => inside = false,
                    Err(e) => return Err(e),
                }
            }
            if inside {
                out.push(vec![k as f64]);
            }
        }
        Ok(out)
    }
}

thread_local! {
    static FAMILIES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn row(r: &Row) -> Result<Shaped, String> {
    if !r.source.contains(NAME) {
        return Ok(Shaped::No);
    }
    let Some(w) = written(r.source) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    super::note_sliders(r.source, r.params);
    let mut x = Expander::new(&defs, r.params);
    let mut at = At::new();
    let mut shown_at = None;
    if let Some(l) = &w.letter {
        let shown = crate::expand::pretty_name(l);
        crate::expand::note_params(std::slice::from_ref(l));
        let Some(v) = r.params.get(l) else {
            let mut s = Scene::new(LABEL);
            s.note(format!("{shown} のスライダーを足すと、{shown} の値の図が出ます"));
            return Ok(Shaped::Scene(s));
        };
        if v.re.fract() != 0.0 {
            return Err(format!("番号 {shown} は、整数にしてください（今は {}）", v.re));
        }
        shown_at = Some(format!("図は {shown} = {}", v.re));
        at.push((l.clone(), v.re));
    }
    let mut reader = Reader { x: &mut x, job: crate::timing::job(), out: Found::default() };
    reader.line(&w, &at, 0)?;
    let Found { mut parts, cut } = reader.out;
    let mut s = Scene::new(LABEL);
    if let Some(t) = shown_at {
        s.note(t);
    }
    if cut {
        s.note(format!("時間の中で並べた {} 個の部品まで", parts.len()));
    }
    // 成分の数をそろえる（0 は原点）
    let sizes: HashSet<usize> = parts.iter().flatten().map(Vec::len).filter(|n| *n > 0).collect();
    let mut sizes: Vec<usize> = sizes.into_iter().collect();
    sizes.sort_unstable();
    let dims = match sizes.as_slice() {
        [] => {
            s.note(if parts.is_empty() { "番号の範囲に入るものがなく、空集合です" } else { "点は原点だけです" });
            return Ok(Shaped::Scene(s));
        }
        [n] => *n,
        _ => return Err(format!("成分の数の違う点が混ざっています（{}）", sizes.iter().map(|n| format!("{n} 個")).collect::<Vec<_>>().join("・"))),
    };
    parts.iter_mut().flatten().filter(|p| p.is_empty()).for_each(|p| *p = vec![0.0; dims]);
    if !cut {
        describe(&mut s, &parts, dims);
    }
    if !r.draw {
        return Ok(Shaped::Scene(s));
    }
    if dims > r.space.dims.max(if r.flat { 2 } else { 3 }) {
        s.note(format!("点の成分が {dims} 個あります。次元を {dims} にすると、図（射影）を描きます"));
        return Ok(Shaped::Scene(s));
    }
    if dims > 3 {
        s.note(format!("{dims} 次元の図形の射影です（表示する座標・回転で向きを変えられます）"));
    }
    draw(&mut s, r, &parts, &w);
    Ok(Shaped::Scene(s))
}

/// 同じ点（座標の大きさの 10⁻⁹ 倍まで）を 1 つに数えた、点の番号
struct Vertices {
    near: f64,
    cells: HashMap<Vec<i64>, Vec<usize>>,
    at: Vec<Vec<f64>>,
}

impl Vertices {
    fn new(parts: &[Vec<Vec<f64>>]) -> Vertices {
        let size = parts.iter().flatten().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
        Vertices { near: 1e-9 * size.max(f64::MIN_POSITIVE), cells: HashMap::new(), at: Vec::new() }
    }

    fn id(&mut self, p: &[f64]) -> usize {
        // 初めの 2 成分の升と、そのとなり
        let cell = |v: f64| (v / (4.0 * self.near)).floor() as i64;
        let own = [cell(p[0]), cell(p.get(1).copied().unwrap_or(0.0))];
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &k in self.cells.get(&vec![own[0].saturating_add(dx), own[1].saturating_add(dy)]).into_iter().flatten() {
                    if self.at[k].iter().zip(p).all(|(a, b)| (a - b).abs() <= self.near) {
                        return k;
                    }
                }
            }
        }
        self.at.push(p.to_vec());
        self.cells.entry(own.to_vec()).or_default().push(self.at.len() - 1);
        self.at.len() - 1
    }
}

/// 部品の数・オイラー標数・穴の数
fn describe(s: &mut Scene, parts: &[Vec<Vec<f64>>], dims: usize) {
    let mut ids = Vertices::new(parts);
    let mut simplices: Vec<Vec<usize>> = Vec::new();
    for p in parts {
        let mut v: Vec<usize> = p.iter().map(|q| ids.id(q)).collect();
        v.sort_unstable();
        v.dedup();
        simplices.push(v);
    }
    simplices.sort();
    simplices.dedup();
    if let Some(v) = simplices.iter().find(|v| v.len() > 3) {
        s.note(if simplices.len() == 1 { format!("{} 個の点の凸包（{dims} 次元の空間の中）", v.len()) } else { format!("凸包 {} 個の合併（{dims} 次元の空間の中）", simplices.len()) });
        return;
    }
    // 1 つの直線の上の 3 点は、三角形でない
    let flat = |v: &Vec<usize>| {
        let [a, b, c] = [0, 1, 2].map(|k| &ids.at[v[k]]);
        let (u, w): (Vec<f64>, Vec<f64>) = (a.iter().zip(b).map(|(a, b)| b - a).collect(), a.iter().zip(c).map(|(a, c)| c - a).collect());
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        dot(&u, &u) * dot(&w, &w) - dot(&u, &w).powi(2) <= 1e-18 * (dot(&u, &u) * dot(&w, &w)).max(f64::MIN_POSITIVE)
    };
    if simplices.iter().any(|v| v.len() == 3 && flat(v)) {
        s.note("1 つの直線の上に並ぶ 3 点の凸包があります（線分です）");
        return;
    }
    let used: HashSet<usize> = simplices.iter().flatten().copied().collect();
    let mut edges: Vec<[usize; 2]> = Vec::new();
    let mut faces: Vec<[usize; 3]> = Vec::new();
    for v in &simplices {
        match *v.as_slice() {
            [a, b] => edges.push([a, b]),
            [a, b, c] => {
                edges.extend([[a, b], [a, c], [b, c]]);
                faces.push([a, b, c]);
            }
            _ => {}
        }
    }
    edges.sort_unstable();
    edges.dedup();
    let (v, e, f) = (used.len() as i64, edges.len() as i64, faces.len() as i64);
    let euler = v - e + f;
    let mut counts = vec![format!("頂点 {v}"), format!("辺 {e}")];
    if f > 0 {
        counts.push(format!("三角形 {f}"));
    }
    let head = format!("{}。オイラー標数 {} = {euler}", counts.join("・"), if f > 0 { "V − E + F" } else { "V − E" });
    // つながった部分
    let mut root: Vec<usize> = (0..ids.at.len()).collect();
    fn top(root: &mut [usize], mut k: usize) -> usize {
        while root[k] != k {
            root[k] = root[root[k]];
            k = root[k];
        }
        k
    }
    for [a, b] in &edges {
        let (a, b) = (top(&mut root, *a), top(&mut root, *b));
        root[a] = b;
    }
    let apart = used.iter().filter(|k| root[**k] == **k).count() as i64;
    let Some(rank) = boundary_rank(&edges, &faces) else {
        s.note(head);
        return;
    };
    let holes = e - (v - apart) - rank;
    let mut found = vec![format!("つながった部分 {apart} 個"), format!("穴（1 次の輪）{holes} 個")];
    if f > rank {
        found.push(format!("空洞 {} 個", f - rank));
    }
    let found = found.join("・");
    match meets_only_at_faces(&ids.at, &edges, &faces, dims) {
        Some(true) => s.note(format!("{head}。{found}")),
        Some(false) => s.note(format!("{head}（頂点の番号どおりに貼り合わせた数。部品が途中で交わるので、集合としての穴の数は出していません）")),
        None => s.note(format!("{head}。部品が共通の頂点・辺でだけ出会うなら、{found}")),
    }
}

/// 境界の行列 ∂₂（三角形 → 辺。係数は 𝔽₂）の階数。時間が切れたら None
fn boundary_rank(edges: &[[usize; 2]], faces: &[[usize; 3]]) -> Option<i64> {
    let index: HashMap<[usize; 2], usize> = edges.iter().enumerate().map(|(k, e)| (*e, k)).collect();
    let start = crate::timing::now_ms();
    let mut pivots: HashMap<usize, Vec<usize>> = HashMap::new();
    for [a, b, c] in faces {
        let mut col = vec![index[&[*a, *b]], index[&[*a, *c]], index[&[*b, *c]]];
        col.sort_unstable();
        while let Some(last) = col.last().copied() {
            let Some(p) = pivots.get(&last) else {
                pivots.insert(last, col);
                break;
            };
            // 対称差
            let mut next = Vec::with_capacity(col.len() + p.len());
            let (mut i, mut j) = (0, 0);
            while i < col.len() || j < p.len() {
                match (col.get(i), p.get(j)) {
                    (Some(a), Some(b)) if a == b => (i, j) = (i + 1, j + 1),
                    (Some(a), b) if b.is_none_or(|b| a < b) => {
                        next.push(*a);
                        i += 1;
                    }
                    (_, Some(b)) => {
                        next.push(*b);
                        j += 1;
                    }
                    _ => break,
                }
            }
            col = next;
            if !crate::mesh::fixed_timing() && crate::timing::now_ms() - start > 500.0 {
                return None;
            }
        }
    }
    Some(pivots.len() as i64)
}

/// 平面の部品が、共通の頂点・辺でだけ出会うか。平面でない・数が多くて確かめられないなら None
fn meets_only_at_faces(at: &[Vec<f64>], edges: &[[usize; 2]], faces: &[[usize; 3]], dims: usize) -> Option<bool> {
    if dims != 2 {
        return None;
    }
    let start = crate::timing::now_ms();
    let size = at.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
    let p = |k: usize| [at[k][0], at[k][1]];
    let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        let v = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        if v.abs() <= 1e-9 * size * long { 0i32 } else if v > 0.0 { 1 } else { -1 }
    };
    // 頂点が、辺の途中・三角形の中にあるか
    let used: HashSet<usize> = edges.iter().flatten().copied().collect();
    let mut order: Vec<usize> = used.into_iter().collect();
    order.sort_by(|a, b| at[*a][0].total_cmp(&at[*b][0]));
    let xs: Vec<f64> = order.iter().map(|k| at[*k][0]).collect();
    let near = 1e-9 * size;
    let slab = |lo: f64, hi: f64| xs.partition_point(|x| *x < lo - near)..xs.partition_point(|x| *x <= hi + near);
    let late = |k: usize| k % 256 == 255 && !crate::mesh::fixed_timing() && crate::timing::now_ms() - start > 300.0;
    for (n, [a, b]) in edges.iter().enumerate() {
        if late(n) {
            return None;
        }
        let (pa, pb) = (p(*a), p(*b));
        for &k in &order[slab(pa[0].min(pb[0]), pa[0].max(pb[0]))] {
            if k == *a || k == *b {
                continue;
            }
            let q = p(k);
            let along = (q[0] - pa[0]) * (pb[0] - pa[0]) + (q[1] - pa[1]) * (pb[1] - pa[1]);
            let long = (pb[0] - pa[0]).powi(2) + (pb[1] - pa[1]).powi(2);
            if side(pa, pb, q) == 0 && along > 0.0 && along < long {
                return Some(false);
            }
        }
    }
    for (n, t) in faces.iter().enumerate() {
        if late(n) {
            return None;
        }
        let q = t.map(p);
        let turn = side(q[0], q[1], q[2]);
        for &k in &order[slab(q.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min), q.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max))] {
            if !t.contains(&k) && (0..3).all(|j| side(q[j], q[(j + 1) % 3], p(k)) == turn) {
                return Some(false);
            }
        }
    }
    // 辺どうしが途中で交わるか（横の範囲の始まりの順に、重なるものだけ）
    let ends = |e: &[usize; 2]| (at[e[0]][0].min(at[e[1]][0]), at[e[0]][0].max(at[e[1]][0]));
    let mut sorted: Vec<[usize; 2]> = edges.to_vec();
    sorted.sort_by(|a, b| ends(a).0.total_cmp(&ends(b).0));
    for (n, e) in sorted.iter().enumerate() {
        let hi = ends(e).1;
        for (m, o) in sorted[n + 1..].iter().enumerate() {
            if late(m) {
                return None;
            }
            if ends(o).0 > hi {
                break;
            }
            if e.iter().any(|k| o.contains(k)) {
                continue;
            }
            let [a, b, c, d] = [p(e[0]), p(e[1]), p(o[0]), p(o[1])];
            if side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0 {
                return Some(false);
            }
        }
    }
    Some(true)
}

fn draw(s: &mut Scene, r: &Row, parts: &[Vec<Vec<f64>>], w: &Written) {
    let mut seen: HashSet<Vec<[u64; 3]>> = HashSet::new();
    let (mut lines, mut fills, mut dots): (Vec<P>, Vec<P>, Vec<P>) = Default::default();
    let mut edge = |lines: &mut Vec<P>, a: P, b: P| {
        let mut key = vec![a.map(|v| (v + 0.0).to_bits()), b.map(|v| (v + 0.0).to_bits())];
        key.sort_unstable();
        if a != b && seen.insert(key) {
            // 前の線の続きなら、つなぐ
            if lines.last() == Some(&a) {
                lines.push(b);
            } else {
                if !lines.is_empty() {
                    lines.push(BREAK);
                }
                lines.extend([a, b]);
            }
        }
    };
    for p in parts {
        let at: Vec<P> = p.iter().map(|q| r.place(q)).collect();
        let shape = solid(&at);
        for t in &shape.faces {
            fills.extend(t.map(|k| at[k]));
        }
        for [a, b] in &shape.edges {
            edge(&mut lines, at[*a], at[*b]);
        }
        if shape.edges.is_empty() {
            dots.extend(at.first());
        }
    }
    let name = crate::expand::pretty_name(&w.name);
    if !fills.is_empty() {
        s.fill(Layer::new(Role::Main, &fills).named(&name));
    }
    if !lines.is_empty() {
        s.line(Layer::new(Role::Main, &lines).named(&name));
    }
    if !dots.is_empty() {
        s.point(Layer::new(Role::Main, &dots).named(&name));
    }
}

/// 点の凸包の、面の三角形と、見える辺
#[derive(Default)]
struct Solid {
    faces: Vec<[usize; 3]>,
    edges: Vec<[usize; 2]>,
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: P) -> f64 {
    dot(a, a).sqrt()
}

/// 空間の点の凸包（点・線分・多角形・多面体）
fn solid(at: &[P]) -> Solid {
    let mut out = Solid::default();
    let far = |f: &dyn Fn(P) -> f64| (0..at.len()).map(|k| (k, f(at[k]))).fold((0, 0.0f64), |a, c| if c.1 > a.1 { c } else { a });
    let Some(first) = at.first().copied() else { return out };
    // いちばん離れた点から、直線・平面・空間の順に広げる
    let a = far(&|p| norm(sub(p, first))).0;
    let (b, long) = far(&|p| norm(sub(p, at[a])));
    let near = 1e-9 * long;
    if long <= 1e-12 * at.iter().map(|p| norm(*p)).fold(0.0, f64::max) || long == 0.0 {
        return out;
    }
    let along = sub(at[b], at[a]).map(|v| v / long);
    let (c, wide) = far(&|p| norm(cross(along, sub(p, at[a]))));
    if wide <= near {
        out.edges.push([a, b]);
        return out;
    }
    let up = cross(along, sub(at[c], at[a])).map(|v| v / wide);
    let (d, deep) = far(&|p| dot(up, sub(p, at[a])).abs());
    if deep <= near {
        // 平面の上: 角の順に
        let side = cross(up, along);
        let flat: Vec<[f64; 2]> = at.iter().map(|p| [dot(along, sub(*p, at[a])), dot(side, sub(*p, at[a]))]).collect();
        let ring = ring(&flat, near);
        out.faces.extend((1..ring.len().saturating_sub(1)).map(|k| [ring[0], ring[k], ring[k + 1]]));
        out.edges.extend((0..ring.len()).map(|k| [ring[k], ring[(k + 1) % ring.len()]]));
        return out;
    }
    // 四面体から始めて、外の点を 1 つずつ足す
    let inside = [0, 1, 2].map(|j| (at[a][j] + at[b][j] + at[c][j] + at[d][j]) / 4.0);
    let plane = |t: [usize; 3]| {
        let n = cross(sub(at[t[1]], at[t[0]]), sub(at[t[2]], at[t[0]]));
        let l = norm(n);
        (n.map(|v| v / l.max(f64::MIN_POSITIVE)), l)
    };
    let outward = |t: [usize; 3]| if dot(plane(t).0, sub(inside, at[t[0]])) > 0.0 { [t[0], t[2], t[1]] } else { t };
    let mut faces: Vec<[usize; 3]> = [[a, b, c], [a, b, d], [a, c, d], [b, c, d]].map(outward).to_vec();
    for k in (0..at.len()).filter(|k| ![a, b, c, d].contains(k)) {
        let visible: Vec<bool> = faces.iter().map(|t| dot(plane(*t).0, sub(at[k], at[t[0]])) > near).collect();
        if !visible.contains(&true) {
            continue;
        }
        // 見える面と見えない面の境の辺
        let mut rim: HashMap<[usize; 2], ()> = HashMap::new();
        for (t, _) in faces.iter().zip(&visible).filter(|x| *x.1) {
            for e in [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] {
                if rim.remove(&[e[1], e[0]]).is_none() {
                    rim.insert(e, ());
                }
            }
        }
        let mut next: Vec<[usize; 3]> = faces.iter().zip(&visible).filter(|x| !*x.1).map(|x| *x.0).collect();
        let mut rim: Vec<[usize; 2]> = rim.into_keys().collect();
        rim.sort_unstable();
        next.extend(rim.into_iter().map(|[u, v]| [u, v, k]).filter(|t| plane(*t).1 > 0.0));
        faces = next;
    }
    // 同じ平面の三角形の間の辺は、見えない
    let mut sides: BTreeMap<[usize; 2], Vec<P>> = BTreeMap::new();
    for t in &faces {
        for e in [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] {
            sides.entry([e[0].min(e[1]), e[0].max(e[1])]).or_default().push(plane(*t).0);
        }
    }
    out.edges = sides.into_iter().filter(|(_, n)| !matches!(n.as_slice(), [a, b] if dot(*a, *b) > 1.0 - 1e-10)).map(|(e, _)| e).collect();
    out.faces = faces;
    out
}

/// 平面の点の凸包の角（反時計回り）
fn ring(at: &[[f64; 2]], near: f64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|a, b| at[*a][0].total_cmp(&at[*b][0]).then(at[*a][1].total_cmp(&at[*b][1])));
    let bent = |a: usize, b: usize, c: usize| {
        let (p, q, r) = (at[a], at[b], at[c]);
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]) > near * (r[0] - p[0]).hypot(r[1] - p[1])
    };
    let half = |order: &mut dyn Iterator<Item = usize>| {
        let mut v: Vec<usize> = Vec::new();
        for k in order {
            while v.len() > 1 && !bent(v[v.len() - 2], v[v.len() - 1], k) {
                v.pop();
            }
            v.push(k);
        }
        v.pop();
        v
    };
    let mut out = half(&mut order.iter().copied());
    out.extend(half(&mut order.iter().rev().copied()));
    out
}
