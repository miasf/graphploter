//! 点の計算の作図（文書 33 の TS5）。点の行・軌跡の行の ⚙「作図の途中」で、今までの絵に、途中の点と補助線を重ねる。
//!
//! - **途中の点**: 点を返す計算の、引数と途中の値の全部。$M(M(A,B),C)$ なら $A$・$B$・$C$ と $M(A,B)$。自作の関数の本体の中の呼び出し
//!   （$G(P,Q,R)=H(M(P,Q),R)$ の $M(P,Q)$）と、名前の付いた点（$N=M(A,B)$ の $N$）の定義の中にも入る
//! - **補助線**: 1 段ずつ、点を点に写す計算を箱と見て、その性質から決める（[`shape`]）。関数の名前も式の書き方も見ないので、専用の名前
//!   `mid(A,B)` と、自作の $M(A,B)=\frac{A+B}2$・成分で書いた定義・定義の式をそのまま書いた行は、同じ絵になる
//! - **札**: 途中の点に、何の点か。入れ子が深くて長くなる札は、番号に分ける（① M(A, B)、② M(①, C)）。同じ所の点は 1 つにまとめ、
//!   2D で重なる札は、外側の計算の札を残して隠す（拡大すると出る）
//! - 値はスライダーの今の値で計算するので、頂点をつかんで動かすと、途中の点と線も動く
//!
//! 軌跡の行の、いつも出る「作図の線」（[`crate::locus`]）は、自作の関数の引数を結ぶ線を [`links`] に聞く。
//!
//! ⚙（画面は `ConstructSettings.svelte`）: `build`（入り切り）・`buildtags`（札。既定は入り）・`buildfaint`（うすい補助線。既定は入り）

mod shape;
mod text;

use std::cell::RefCell;
use std::rc::Rc;

use crate::eval::{Params, Program};
use crate::expand::{split_subscript, Def, Defs};
use crate::parser::{Expr, Rel};
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};
use crate::views::{Row, Shaped};
use shape::{add, dot, len, mul, sub, End, Found};

/// 途中の点を指す名前の頭（`◇3` は 3 番の点、`◇3.1` はその 1 つ目の成分）。利用者は打てない
const HOLE: char = '◇';
/// 定義と呼び出しをたどる深さ（自分を使う定義で終わらなくなるのを止める）
const DEPTH: usize = 200;
/// これより長い札が要るときは、番号に分ける（字の数）
const LONG: usize = 18;

/// ⚙「作図の途中」が入っている点の行・軌跡の行の絵
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.settings.on("build", false) {
        return Ok(Shaped::No);
    }
    let Some((e, own, params)) = read(row) else { return Ok(Shaped::No) };
    if !row.draw {
        return Ok(Shaped::Over(Scene::default()));
    }
    let mut tree = Tree::new(&params);
    let last = quietly(|| tree.node(&e));
    crate::expand::note_params(&tree.used);
    // 点でない行（途中の点があって値だけが無い行は、途中の点まで描く）
    if tree.nodes.is_empty() || last.is_none() && tree.steps.is_empty() {
        return Ok(Shaped::No);
    }
    Ok(Shaped::Over(tree.scene(row, last, own)))
}

/// 行の点の式・行の名前（定義の行なら）・計算に使う値（軌跡なら、動かす文字の今の値も）
fn read(row: &Row) -> Option<(Expr, Option<String>, Params)> {
    if row.source.trim_start().starts_with("@locus") {
        let Ok(Some(crate::equation::Plot::Locus(l))) = crate::locus::locus_line(row.source, row.params, row.space) else { return None };
        let Ok(Expr::Op { args, .. }) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return None };
        let range = l.range.or_else(|| row.space.param_ranges.iter().find(|r| r.0 == l.var).map(|r| (r.1, r.2))).unwrap_or((0.0, 0.0));
        let mut params = row.params.clone();
        params.insert(l.var.clone(), l.t_now(range).into());
        return Some((args.into_iter().next()?, None, params));
    }
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let (e, own) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e, None),
        ([Rel::Eq], [Expr::Var(n), e]) if crate::equation::coord_index(n).is_none() => (e, Some(n.clone())),
        _ => return None,
    };
    Some((e.clone(), own, row.params.clone()))
}

/// 注記を残さずに計算する（行の注記は、行の値を計算するときに付く）
fn quietly<T>(f: impl FnOnce() -> T) -> T {
    let mut out = None;
    crate::expand::trial(|| {
        out = Some(f());
        None::<()>
    });
    out.expect("必ず計算する")
}

/// 点を返す計算 `e` の、名前の付いた引数を結ぶ辺（軌跡の行の「作図の線」）。`params` には動かす文字の値も入れておく
pub(crate) fn links(e: &Expr, params: &Params) -> Vec<(String, String)> {
    let mut tree = Tree::new(params);
    quietly(|| tree.node(e));
    let name = |end: usize| tree.nodes[end].name.clone();
    tree.steps.iter().flat_map(|s| s.found.links.iter().filter_map(|l| if let (End::In(a), End::In(b)) = *l { Some((name(s.from[a])?, name(s.from[b])?)) } else { None })).collect()
}

/// 途中の点 1 つ
struct Node {
    at: P3,
    dims: usize,
    /// 縦に並べたベクトルか
    column: bool,
    /// 名前の付いた点なら、その名前
    name: Option<String>,
    /// 書いてある式（引数の点は `◇k`）
    text: Expr,
    /// 計算した点か（名前・組をそのまま書いた点でない）
    made: bool,
}

/// 点を点に写す計算 1 段
struct Step {
    from: Vec<usize>,
    out: P3,
    found: Found,
}

struct Tree<'a> {
    defs: Rc<Defs>,
    params: &'a Params,
    nodes: Vec<Node>,
    steps: Vec<Step>,
    /// もう読んだ式（点でなければ None）
    seen: Vec<(Expr, Option<usize>)>,
    /// たどっている定義の名前
    open: Vec<String>,
    /// 式が束縛している文字（同じ名前の点と取り違えない）
    bound: Vec<String>,
    depth: usize,
    used: Vec<String>,
}

/// 計算した値: 座標・成分の数・縦のベクトルか・点を使ったか
struct Value {
    at: P3,
    dims: usize,
    column: bool,
    made: bool,
}

/// 計算の値と、その置き場所の名前を入れた式
type Worked = (Value, Expr);

impl<'a> Tree<'a> {
    fn new(params: &'a Params) -> Tree<'a> {
        Tree { defs: crate::expand::current_defs(), params, nodes: Vec::new(), steps: Vec::new(), seen: Vec::new(), open: Vec::new(), bound: Vec::new(), depth: 0, used: Vec::new() }
    }

    /// 点の式の、点の番号。点でなければ None
    fn node(&mut self, e: &Expr) -> Option<usize> {
        if let Some((k, None)) = hole(e) {
            return Some(k);
        }
        if let Some((_, k)) = self.seen.iter().find(|(s, _)| s == e) {
            return *k;
        }
        if self.depth >= DEPTH || matches!(e, Expr::Num(_) | Expr::Const(_)) {
            return None;
        }
        self.depth += 1;
        let k = self.fresh(e);
        self.depth -= 1;
        self.seen.push((e.clone(), k));
        k
    }

    fn fresh(&mut self, e: &Expr) -> Option<usize> {
        let (value, text, name) = if let Expr::Var(n) = e {
            let Some(Def::Value(body)) = self.defs.get(n).cloned() else { return None };
            if self.params.contains_key(n) || self.bound.contains(n) || self.open.contains(n) {
                return None;
            }
            self.open.push(n.clone());
            let value = self.value(&body);
            self.open.pop();
            (value?.0, e.clone(), Some(n.clone()))
        } else {
            let (value, text) = self.value(e)?;
            (value, text, None)
        };
        if !value.at.iter().all(|v| v.is_finite()) {
            return None;
        }
        self.nodes.push(Node { at: value.at, dims: value.dims, column: value.column, made: value.made && name.is_none(), name, text });
        Some(self.nodes.len() - 1)
    }

    /// 点の式を計算して、その 1 段の補助線を足す
    fn value(&mut self, e: &Expr) -> Option<Worked> {
        if let Some(k) = hole(e).filter(|h| h.1.is_none()).map(|h| h.0).or_else(|| if matches!(e, Expr::Var(_)) { self.node(e) } else { None }) {
            let n = &self.nodes[k];
            return Some((Value { at: n.at, dims: n.dims, column: n.column, made: true }, Expr::Var(format!("{HOLE}{k}"))));
        }
        if let Expr::Tuple(parts) = e {
            // 成分ごとに開いた式 (A_1+B_1, A_2+B_2) は、点の式 A+B
            if let Some(whole) = gathered(parts) {
                return self.value(&whole);
            }
        }
        match e {
            Expr::Apply { name, primes: 0, args } if self.function(name).is_some() => {
                let (letters, body) = self.function(name)?;
                let shown = self.arguments(name, args);
                let args: Vec<Expr> = shown.iter().flat_map(|(a, spread)| if *spread { self.parts(a) } else { vec![a.clone()] }).collect();
                // f((x, y)) と渡した点は、2 つの数の引数に
                let args = match args.as_slice() {
                    [one] if letters.len() > 1 && hole(one).is_some_and(|h| h.1.is_none()) => self.parts(one),
                    _ => args,
                };
                if args.len() != letters.len() || self.open.contains(name) {
                    return None;
                }
                let inner = body.substitute(&|v| letters.iter().position(|l| l == v).map(|k| args[k].clone()));
                self.open.push(name.clone());
                self.depth += 1;
                let value = if self.depth < DEPTH { self.value(&inner) } else { None };
                self.depth -= 1;
                self.open.pop();
                Some((value?.0, Expr::Apply { name: name.clone(), primes: 0, args: shown.into_iter().map(|a| a.0).collect() }))
            }
            Expr::Op { op, args } if crate::expand::geometry::is_name(op) => {
                // 点は置き場所の名前に、数の引数 dist(A,B) の中の点も
                let args: Vec<Expr> = args.iter().map(|a| self.argument(a)).collect::<Vec<_>>().iter().map(|a| self.gather(a, false)).collect();
                let text = Expr::Op { op: op.clone(), args };
                Some((self.mapped(&text)?, text))
            }
            _ => {
                let mut whole = self.gather(e, false);
                if holes(&whole).is_empty() && !matches!(e, Expr::Tuple(_)) {
                    // 組だけで書いた式 ((0,0)+(4,2))/2 は、組を点と見る
                    whole = self.gather(e, true);
                }
                Some((self.mapped(&whole)?, whole))
            }
        }
    }

    /// 自作の関数の、引数の文字と本体
    fn function(&self, name: &str) -> Option<(Vec<String>, Expr)> {
        match self.defs.get(name) {
            Some(Def::Function { args, body }) if !self.params.contains_key(name) => Some((args.clone(), body.clone())),
            _ => None,
        }
    }

    /// 引数 1 つ: 点なら置き場所の名前に
    fn argument(&mut self, a: &Expr) -> Expr {
        self.node(a).map_or_else(|| a.clone(), |k| Expr::Var(format!("{HOLE}{k}")))
    }

    /// 呼び出しの引数と、成分に開いて渡すか。点の成分を並べて受ける具体化した定義（文書 29）は、並びを点に戻す
    fn arguments(&mut self, name: &str, args: &[Expr]) -> Vec<(Expr, bool)> {
        let mut out = Vec::new();
        let mut rest = args;
        if crate::generic::hidden(name) {
            for key in name.split(crate::generic::MARK).skip(1) {
                let count = if key == "pp" || key == "ppp" { key.len() } else { usize::from(key.is_empty()) };
                if count > rest.len() {
                    break;
                }
                let (now, later) = rest.split_at(count);
                if count > 1 {
                    let point = gathered(now).unwrap_or_else(|| Expr::Tuple(now.to_vec()));
                    match self.node(&point) {
                        Some(k) => out.push((Expr::Var(format!("{HOLE}{k}")), true)),
                        None => out.extend(now.iter().map(|a| (a.clone(), false))),
                    }
                    rest = later;
                } else if count == 1 && !rest.is_empty() {
                    out.push((self.argument(&now[0]), false));
                    rest = later;
                }
            }
        }
        out.extend(rest.iter().map(|a| (self.argument(a), false)).collect::<Vec<_>>());
        out
    }

    /// 点 `◇k` の成分の名前の並び
    fn parts(&self, e: &Expr) -> Vec<Expr> {
        match hole(e) {
            Some((k, None)) => (1..=self.nodes[k].dims).map(|j| Expr::Var(format!("{HOLE}{k}.{j}"))).collect(),
            _ => vec![e.clone()],
        }
    }

    /// 式の中の点を、置き場所の名前に替える。`literal` なら、数だけの組も点と見る
    fn gather(&mut self, e: &Expr, literal: bool) -> Expr {
        let me = RefCell::new(self);
        e.rewrite(&|n| me.borrow_mut().atom(n, literal))
    }

    fn atom(&mut self, e: &Expr, literal: bool) -> Option<Expr> {
        let at = |k: usize, j: Option<usize>| Expr::Var(j.map_or_else(|| format!("{HOLE}{k}"), |j| format!("{HOLE}{k}.{j}")));
        match e {
            Expr::Var(v) if v.starts_with(HOLE) => Some(e.clone()),
            Expr::Var(v) => {
                if let Some(k) = self.node(e) {
                    return Some(at(k, None));
                }
                // 点の成分 A_1
                let (head, j) = split_subscript(v).filter(|_| self.defs.get(v).is_none() && !self.params.contains_key(v))?;
                self.component(&Expr::Var(head.into()), j.parse().ok()?)
            }
            Expr::Index { name, index } => {
                let Expr::Num(j) = **index else { return None };
                self.component(&Expr::Var(name.clone()), j as usize)
            }
            Expr::Apply { name, primes: 0, args } => {
                if let Some((base, j)) = part_of(name) {
                    if let Some(c) = self.component(&Expr::Apply { name: self.whole(base), primes: 0, args: args.clone() }, j) {
                        return Some(c);
                    }
                }
                self.node(e).map(|k| at(k, None))
            }
            Expr::Op { op, .. } if crate::expand::geometry::is_name(op) => self.node(e).map(|k| at(k, None)),
            Expr::Tuple(_) if literal => self.node(e).map(|k| at(k, None)),
            Expr::Binder { op, var, args, body } => {
                self.bound.push(var.clone());
                let args = args.iter().map(|a| self.gather(a, literal)).collect();
                let body = Box::new(self.gather(body, literal));
                self.bound.pop();
                Some(Expr::Binder { op: op.clone(), var: var.clone(), args, body })
            }
            _ => None,
        }
    }

    fn component(&mut self, point: &Expr, j: usize) -> Option<Expr> {
        let k = self.node(point)?;
        (1..=self.nodes[k].dims).contains(&j).then(|| Expr::Var(format!("{HOLE}{k}.{j}")))
    }

    /// 成分の関数の名前から、もとの関数の名前
    fn whole(&self, base: &str) -> String {
        if self.defs.get(base).is_some() { base.into() } else { base.trim_end_matches(crate::generic::MARK).into() }
    }

    /// 置き場所の名前だけを変数にした式を、点から点への写像として計算し、補助線を決める
    fn mapped(&mut self, e: &Expr) -> Option<Value> {
        // 順番は、式に出てくる順でなく、点を読んだ順（書き方で補助線が変わらないように）
        let mut from = holes(e);
        from.sort_unstable();
        let dims = from.iter().map(|k| self.nodes[*k].dims).max();
        let letters: Vec<String> = from.iter().flat_map(|&k| (1..=self.nodes[k].dims).map(move |j| format!("{HOLE}{k}.{j}"))).collect();
        let nodes = &self.nodes;
        let whole = e.substitute(&|v| {
            let (k, None) = hole(&Expr::Var(v.into()))? else { return None };
            let items: Vec<Expr> = (1..=nodes[k].dims).map(|j| Expr::Var(format!("{HOLE}{k}.{j}"))).collect();
            Some(if nodes[k].column { Expr::Matrix { rows: items.len(), cols: 1, items } } else { Expr::Tuple(items) })
        });
        let (items, column) = match crate::expand::expand(&whole, self.params).ok()? {
            Expr::Tuple(items) => (items, false),
            Expr::Matrix { cols: 1, items, .. } => (items, true),
            _ => return None,
        };
        if !(2..=3).contains(&items.len()) {
            return None;
        }
        let vars: Vec<&str> = letters.iter().map(String::as_str).collect();
        let progs = items.iter().map(|i| Program::compile_with(i, &vars, self.params)).collect::<Result<Vec<_>, _>>().ok()?;
        for p in progs.iter().flat_map(|p| p.used_params()) {
            if !self.used.contains(p) {
                self.used.push(p.clone());
            }
        }
        let widths: Vec<usize> = from.iter().map(|&k| self.nodes[k].dims).collect();
        let f = |at: &[P3]| -> Option<P3> {
            let inputs: Vec<f64> = at.iter().zip(&widths).flat_map(|(p, w)| p[..*w].to_vec()).collect();
            let inputs: Vec<&[f64]> = inputs.iter().map(std::slice::from_ref).collect();
            let mut out = [0.0; 3];
            for (o, p) in out.iter_mut().zip(&progs) {
                let mut v = [num_complex::Complex64::new(0.0, 0.0)];
                p.eval_batch(&inputs, &mut v);
                *o = if v[0].im.abs() <= 1e-9 * (1.0 + v[0].re.abs()) { v[0].re } else { f64::NAN };
            }
            out.iter().all(|v| v.is_finite()).then_some(out)
        };
        let at: Vec<P3> = from.iter().map(|&k| self.nodes[k].at).collect();
        let out = f(&at)?;
        let made = !from.is_empty();
        if made {
            let found = shape::recognize(&f, dims.unwrap_or(2).max(items.len()), &at, out);
            self.steps.push(Step { from, out, found });
        }
        Some(Value { at: out, dims: items.len(), column, made })
    }

    // -----------------------------------------------------------------------
    // 絵
    // -----------------------------------------------------------------------

    /// 重ねる絵。`last` は行の点、`own` は行が決める名前
    fn scene(&self, row: &Row, last: Option<usize>, own: Option<String>) -> Scene {
        let mut scene = Scene::default();
        let size = self.nodes.iter().flat_map(|n| self.nodes.iter().map(|m| len(sub(n.at, m.at)))).fold(0.0, f64::max).max(1e-9);
        let place = |p: P3| row.place(&p);
        let (mut main, mut faint): (Vec<(P3, P3)>, Vec<(P3, P3)>) = (Vec::new(), Vec::new());
        let mut origin = false;
        for s in &self.steps {
            let mut at = |e: End| match e {
                End::In(k) => self.nodes[s.from[k]].at,
                End::Out => s.out,
                End::Origin => {
                    origin = true;
                    [0.0; 3]
                }
                End::At(p) => p,
            };
            main.extend(s.found.links.iter().map(|l| (at(l.0), at(l.1))));
            faint.extend(s.found.faint.iter().map(|l| (at(l.0), at(l.1))));
        }
        let main = distinct(&main, &[], size);
        let faint = distinct(&faint, &main, size);
        let draw = |v: &[(P3, P3)]| v.iter().flat_map(|(a, b)| [place(*a), place(*b), BREAK]).collect::<Vec<_>>();
        if row.settings.on("buildfaint", true) {
            let mut quiet = draw(&faint);
            for path in self.steps.iter().flat_map(|s| &s.found.paths) {
                quiet.extend(path.iter().map(|p| place(*p)));
                quiet.push(BREAK);
            }
            if !quiet.is_empty() {
                scene.line(Layer::new(Role::Faint, &quiet));
            }
        }
        let mut lines = draw(&main);
        for (at, u, v) in self.steps.iter().flat_map(|s| &s.found.right) {
            // 直角の印: 図の 4%。短い辺では、その 1/3 まで
            let side = (0.04 * size).min(len(*v) / 3.0);
            if side > 1e-6 * size && dot(*u, *u) > 0.0 {
                let (a, b) = (mul(side / len(*u), *u), mul(side / len(*v), *v));
                lines.extend([add(*at, a), add(*at, add(a, b)), add(*at, b)].map(place));
                lines.push(BREAK);
            }
        }
        if !lines.is_empty() {
            scene.line(Layer::new(Role::Aux, &lines));
        }
        // 点: 同じ所の点は 1 つに。行の点そのものは、行の絵が描く
        let mut spots: Vec<Spot> = Vec::new();
        let names = self.names(last, own);
        for (k, n) in self.nodes.iter().enumerate() {
            let rank = if Some(k) == last { usize::MAX } else if n.made { k + self.nodes.len() } else { k };
            put(&mut spots, Spot { at: n.at, texts: names[k].iter().cloned().collect(), rank, dot: Some(k) != last }, size);
        }
        if origin {
            put(&mut spots, Spot { at: [0.0; 3], texts: vec!["O".into()], rank: 0, dot: true }, size);
        }
        let dots: Vec<P3> = spots.iter().filter(|s| s.dot).map(|s| place(s.at)).collect();
        if !dots.is_empty() {
            scene.point(Layer::new(Role::Aux, &dots));
        }
        if row.settings.on("buildtags", true) {
            self.tags(row, spots, &mut scene);
        }
        scene
    }

    /// 点ごとの札の文（組をそのまま書いた点は無し）。長くなる札があれば、途中の点に番号を付ける
    fn names(&self, last: Option<usize>, own: Option<String>) -> Vec<Option<String>> {
        let full = |k: usize| self.text(k, &[]);
        let made: Vec<usize> = (0..self.nodes.len()).filter(|&k| self.nodes[k].made && Some(k) != last).collect();
        let nested = |k: &usize| holes(&self.nodes[*k].text).iter().any(|j| self.nodes[*j].made);
        let long = made.iter().chain(&last).any(|k| nested(k) && full(*k).chars().count() > LONG);
        let numbers: Vec<Option<String>> = (0..self.nodes.len()).map(|k| made.iter().position(|m| long && *m == k).map(|j| text::number(j + 1))).collect();
        (0..self.nodes.len())
            .map(|k| {
                let n = &self.nodes[k];
                let body = || self.text(k, &numbers);
                match (&own, &numbers[k]) {
                    (Some(name), _) if Some(k) == last => Some(text::pretty(name)),
                    (_, Some(number)) => Some(format!("{number} {}", body())),
                    // 定義の式をそのまま書いた行の長い式は、式の一覧を見れば分かるので、札にしない
                    _ if Some(k) == last && n.name.is_none() && body().chars().count() > LONG + 4 => None,
                    _ if n.name.is_some() || n.made => Some(body()),
                    _ => None,
                }
            })
            .collect()
    }

    /// 点 k の式の文。`numbers` に番号のある途中の点は、番号で書く
    fn text(&self, k: usize, numbers: &[Option<String>]) -> String {
        let inside = |v: &str| {
            let (j, part) = hole(&Expr::Var(v.into()))?;
            let n = &self.nodes[j];
            let base = match numbers.get(j) {
                Some(Some(number)) => number.clone(),
                _ if n.made && !matches!(n.text, Expr::Apply { .. } | Expr::Op { .. }) && !matches!(self.nodes[k].text, Expr::Apply { .. } | Expr::Op { .. }) => format!("({})", self.text(j, numbers)),
                _ => self.text(j, numbers),
            };
            Some(part.map_or(base.clone(), |p| format!("{base}{}", char::from_u32(0x2080 + p as u32).unwrap_or('?'))))
        };
        text::show(&self.nodes[k].text, &inside)
    }

    /// 札を置く。2D では、外側の計算の札から順に、重ならないものだけ
    fn tags(&self, row: &Row, mut spots: Vec<Spot>, scene: &mut Scene) {
        spots.retain(|s| !s.texts.is_empty());
        spots.sort_by_key(|s| std::cmp::Reverse(s.rank));
        // 図の幅を 700 画素と見た、札の四角形（点の右上に 13 画素の字）
        let unit = (row.view[1] - row.view[0]).abs() / 700.0;
        let mut taken: Vec<[f64; 4]> = Vec::new();
        let mut lost = 0;
        for s in &spots {
            // 深い合成で同じ所に集まった点は、初めの 2 つと終わりだけ
            let text = match s.texts.as_slice() {
                [a, b, _, .., z] => format!("{a} = {b} = … = {z}"),
                all => all.join(" = "),
            };
            let at = row.place(&s.at);
            let shape = [at[0] + 6.0 * unit, at[0] + (10.0 + 13.0 * text::width(&text)) * unit, at[1] + 3.0 * unit, at[1] + 19.0 * unit];
            if row.flat && taken.iter().any(|t| shape[0] < t[1] && t[0] < shape[1] && shape[2] < t[3] && t[2] < shape[3]) {
                lost += 1;
                continue;
            }
            taken.push(shape);
            scene.labels.push(Label { at, text, role: Role::Main });
        }
        if lost > 0 {
            scene.note(format!("重なる札 {lost} 個は隠しています（拡大すると出ます）"));
        }
    }
}

/// 札と点を置く所
struct Spot {
    at: P3,
    texts: Vec<String>,
    /// 大きいほど、札を残す
    rank: usize,
    dot: bool,
}

fn put(spots: &mut Vec<Spot>, new: Spot, size: f64) {
    match spots.iter_mut().find(|s| len(sub(s.at, new.at)) <= 1e-7 * size) {
        Some(s) => {
            for t in new.texts {
                if !s.texts.contains(&t) {
                    s.texts.push(t);
                }
            }
            s.rank = s.rank.max(new.rank);
            s.dot &= new.dot;
        }
        None => spots.push(new),
    }
}

/// 長さの無い線と、ほかの線の中に入る線を除く（`over` は先に描く線）
fn distinct(lines: &[(P3, P3)], over: &[(P3, P3)], size: f64) -> Vec<(P3, P3)> {
    let tol = 1e-7 * size;
    let within = |p: P3, (a, b): (P3, P3)| {
        let d = sub(b, a);
        let t = (dot(sub(p, a), d) / dot(d, d)).clamp(0.0, 1.0);
        len(sub(p, add(a, mul(t, d)))) <= tol
    };
    let real: Vec<(P3, P3)> = lines.iter().copied().filter(|(a, b)| len(sub(*a, *b)) > tol).collect();
    let inside = |l: (P3, P3), m: (P3, P3)| within(l.0, m) && within(l.1, m);
    real.iter()
        .enumerate()
        // 互いに入り合う（同じ）線は、先のものを残す
        .filter(|(k, l)| !over.iter().any(|m| inside(**l, *m)) && !real.iter().enumerate().any(|(j, m)| j != *k && inside(**l, *m) && (j < *k || !inside(*m, **l))))
        .map(|(_, l)| *l)
        .collect()
}

/// 置き場所の名前なら、点の番号と、成分の番号
fn hole(e: &Expr) -> Option<(usize, Option<usize>)> {
    let Expr::Var(v) = e else { return None };
    let v = v.strip_prefix(HOLE)?;
    match v.split_once('.') {
        Some((k, j)) => Some((k.parse().ok()?, Some(j.parse().ok()?))),
        None => Some((v.parse().ok()?, None)),
    }
}

/// 式の中の置き場所の、点の番号（出てきた順）
fn holes(e: &Expr) -> Vec<usize> {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let mut out: Vec<usize> = Vec::new();
    for (k, _) in names.into_iter().filter_map(|n| hole(&Expr::Var(n))) {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// 値が点の関数の、成分 1 つだけの隠れた関数（文書 29 の `points.rs`）なら、もとの名前と成分の番号
fn part_of(name: &str) -> Option<(&str, usize)> {
    let inner = name.strip_suffix(crate::generic::MARK)?;
    let base = inner.trim_end_matches(|c: char| c.is_ascii_digit());
    let j = inner[base.len()..].parse().ok()?;
    base.ends_with(crate::generic::MARK).then_some((base, j))
}

/// 成分ごとに開いた式の並びを、点の式 1 つに戻す（どの成分も同じ形で、番号だけが違うとき）
fn gathered(parts: &[Expr]) -> Option<Expr> {
    fn one(v: &[&Expr]) -> Option<(Expr, bool)> {
        if v.iter().all(|e| *e == v[0]) {
            return Some((v[0].clone(), false));
        }
        let all = |f: &dyn Fn(&Expr, usize) -> bool| v.iter().enumerate().all(|(j, e)| f(e, j + 1));
        match v[0] {
            Expr::Index { name, .. } => {
                all(&|e, j| matches!(e, Expr::Index { name: n, index } if n == name && **index == Expr::Num(j as f64))).then(|| (Expr::Var(name.clone()), true))
            }
            Expr::Var(_) => {
                let (k, _) = hole(v[0])?;
                all(&|e, j| hole(e) == Some((k, Some(j)))).then(|| (Expr::Var(format!("{HOLE}{k}")), true))
            }
            Expr::Apply { name, primes: 0, args } => {
                let (base, _) = part_of(name)?;
                let same = all(&|e, j| matches!(e, Expr::Apply { name: n, primes: 0, args: a } if a == args && part_of(n) == Some((base, j))));
                let plain = base.trim_end_matches(crate::generic::MARK);
                let name = if crate::generic::hidden(plain) { base } else { plain };
                same.then(|| (Expr::Apply { name: name.into(), primes: 0, args: args.clone() }, true))
            }
            Expr::Neg(_) => {
                let inner: Vec<&Expr> = v.iter().filter_map(|e| if let Expr::Neg(a) = e { Some(&**a) } else { None }).collect();
                let (e, point) = one(&inner).filter(|_| inner.len() == v.len())?;
                Some((Expr::Neg(Box::new(e)), point))
            }
            Expr::Bin(op, ..) => {
                let sides: Vec<(&Expr, &Expr)> = v.iter().filter_map(|e| if let Expr::Bin(o, a, b) = e { (o == op).then_some((&**a, &**b)) } else { None }).collect();
                if sides.len() != v.len() {
                    return None;
                }
                let (a, p) = one(&sides.iter().map(|s| s.0).collect::<Vec<_>>())?;
                let (b, q) = one(&sides.iter().map(|s| s.1).collect::<Vec<_>>())?;
                use crate::parser::BinOp::{Add, Div, Mul, Pow, Sub};
                let fits = match op {
                    Add | Sub => p && q,
                    Mul => p != q,
                    Div => p && !q,
                    Pow => false,
                };
                fits.then(|| (Expr::Bin(*op, Box::new(a), Box::new(b)), true))
            }
            _ => None,
        }
    }
    one(&parts.iter().collect::<Vec<_>>()).filter(|r| r.1).map(|r| r.0)
}
