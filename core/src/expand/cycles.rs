//! 自分自身を（直接・ほかの定義を通って）使う集合の定義を、定義を読む所で 1 回だけ見つける（#387）。
//!
//! 集合の名前は、使う側（`logic.rs` の所属・次元、関係・領域・主張など）がそのつど定義をたどるので、輪があるとどこでもスタックがあふれ、
//! 計算エンジンごと（＝ページの全部の行）が止まる。使う側の全部に深さの守りを足す代わりに、[`super::Defs::parse`] が
//! 定義どうしの「使う」の図から輪を見つけ、輪の上の集合を [`super::set_def`] が「たどれない名前」（[`broken`]）にして返す。
//! たどれない名前は、どの道でも「定義されていない集合」と同じに止まり、理由の文は [`broken_reason`] が返す。
//!
//! - 節は集合・関数・値の定義と、波括弧の並び。辺は「定義の中に出てくる名前」。束縛された変数（内包の点・∃・∀・Σ の添字・仮引数）は数えない
//! - 集合を 1 つも通らない輪（`f(x) = f(x) + 1`）は、今までどおり展開の段の守りに任せる
//! - 数列は節にしない（漸化式は自分の前の項を使うのが普通で、集合を通っても番号が違えば輪でない。項の計算の守りに任せる）
//! - 輪でなくても、とても深い入れ子（[`MAX_NESTING`] 段）は同じ形で止める（たどる再帰のスタックを守る）

use fieldnum::trees::CollectTree as _;
use super::Def;
use crate::parser::{Expr, Formula, SetE};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// 集合の定義の入れ子の段の上限（スタックの守り。ふつうの図は数段）。WASM のスタックは 1 MB で、鎖の形と使う行の 98 通りは 150 段まで落ちず、
/// 200 段では落ちるものがあった（2026-12-22）。1 段が重い定義のために、その半分より小さくする
pub(crate) const MAX_NESTING: usize = 64;

/// たどれない名前の頭（利用者は書けない文字）
const MARK: char = '\u{1}';

/// たどれない集合（理由の文を名前に持つ。どの表にも無い名前なので、使う側は「定義の無い集合」として止まる）
pub(crate) fn broken(reason: &str) -> SetE {
    SetE::Named(format!("{MARK}{reason}"))
}

/// たどれない名前なら、理由の文
pub(crate) fn broken_reason(name: &str) -> Option<&str> {
    name.strip_prefix(MARK)
}

/// 定義の無い集合の名前 `n` の誤り。たどれない名前なら、その理由
pub(crate) fn undefined(n: &str) -> String {
    broken_reason(n).map_or_else(|| format!("集合 {n} の定義がありません"), String::from)
}

/// たどれない集合の名前 → 理由の文。`lists` は波括弧の並び
pub(super) fn find(map: &BTreeMap<String, Def>, lists: &BTreeMap<String, SetE>) -> BTreeMap<String, String> {
    let mut uses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut sets: BTreeSet<&String> = BTreeSet::new();
    for (name, def) in map {
        if matches!(def, Def::Set(_)) {
            sets.insert(name);
        }
        uses.entry(name.clone()).or_default().extend(names_in(def));
    }
    for (name, s) in lists {
        sets.insert(name);
        uses.entry(name.clone()).or_default().extend(names_in_set(s));
    }
    if sets.is_empty() {
        return BTreeMap::new();
    }
    // 名前 → 定義のある名前。≽・≻ は、定義が無ければ ≼・≺ の左右を入れ替えて読む（逆も）
    let known: BTreeSet<String> = uses.keys().cloned().collect();
    let target = |n: &String| -> Option<String> {
        if known.contains(n) {
            return Some(n.clone());
        }
        let flipped = match n.as_str() {
            "≽" => "≼",
            "≼" => "≽",
            "≻" => "≺",
            "≺" => "≻",
            _ => return None,
        };
        known.contains(flipped).then(|| flipped.to_string())
    };
    let graph: BTreeMap<String, Vec<String>> = uses.iter().map(|(n, u)| (n.clone(), u.iter().filter_map(target).collect())).collect_tree();
    let mut out = BTreeMap::new();
    for name in &sets {
        if let Some(path) = shortest_loop(name, &graph) {
            let plain = |n: &String| super::pretty_name(n);
            let shown = plain(name);
            let way = if path.len() > 2 { format!("（{}）", path.iter().map(plain).collect::<Vec<_>>().join(" → ")) } else { String::new() };
            out.insert(
                (*name).clone(),
                format!("集合 {shown} の定義が、自分（{shown}）を使っています{way}。右辺から {shown} を外すか、左辺を別の名前にしてください"),
            );
        }
    }
    for (name, depth) in nesting(&graph, &out) {
        if depth > MAX_NESTING && sets.contains(&name) {
            let shown = super::pretty_name(&name);
            out.insert(name, format!("集合 {shown} の定義の入れ子が深すぎます（{MAX_NESTING} 段まで）"));
        }
    }
    out
}

pub(super) fn names_in(def: &Def) -> BTreeSet<String> {
    let mut names = Names::default();
    match def {
        Def::Function { args, body } => names.bind(args.clone(), |n| n.expr(body)),
        Def::Value(e) => names.expr(e),
        Def::Set(s) => names.set(s),
    }
    names.out
}

/// 文に出てくる名前（束縛された変数は除く。呼び出した関数・数列・集合の名前も）
pub(super) fn names_in_formula(f: &Formula) -> BTreeSet<String> {
    let mut names = Names::default();
    names.formula(f);
    names.out
}

/// 式に出てくる名前（束縛された変数は除く。呼び出した関数・数列・集合の名前も）
pub(super) fn names_in_expr(e: &Expr) -> BTreeSet<String> {
    let mut names = Names::default();
    names.expr(e);
    names.out
}

/// 番号の文字 `var` の数列の右辺に出てくる名前
pub(super) fn names_in_term(var: &str, body: &Expr) -> BTreeSet<String> {
    let mut names = Names::default();
    names.bind(vec![var.to_string()], |n| n.expr(body));
    names.out
}

/// 集合に出てくる名前（束縛された変数は除く）
pub(crate) fn names_in_set(s: &SetE) -> BTreeSet<String> {
    let mut names = Names::default();
    names.set(s);
    names.out
}

/// 集合 s が、定義をたどって行き着く、たどれない集合の名前
pub(super) fn reaches(s: &SetE, map: &BTreeMap<String, Def>, lists: &BTreeMap<String, SetE>, broken: &BTreeMap<String, String>) -> Option<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut next: Vec<String> = names_in_set(s).into_iter().collect();
    while let Some(n) = next.pop() {
        if broken.contains_key(&n) {
            return Some(n);
        }
        next.extend(map.get(&n).map(names_in).into_iter().chain(lists.get(&n).map(names_in_set)).flatten().filter(|m| !seen.contains(m)));
        seen.insert(n);
    }
    None
}

/// `start` から出て `start` に戻るいちばん短い道（両端も入れる）
fn shortest_loop(start: &str, graph: &BTreeMap<String, Vec<String>>) -> Option<Vec<String>> {
    let mut from: BTreeMap<&str, &str> = BTreeMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(n) = queue.pop_front() {
        for m in graph.get(n).into_iter().flatten() {
            if m == start {
                let mut path = vec![start.to_string()];
                let mut at = n;
                while at != start {
                    path.push(at.to_string());
                    at = from[at];
                }
                path.push(start.to_string());
                path.reverse();
                return Some(path);
            }
            if !from.contains_key(m.as_str()) {
                from.insert(m, n);
                queue.push_back(m);
            }
        }
    }
    None
}

/// 名前ごとの、定義の入れ子の段（輪の上の集合 `cut` は、たどらないので 0 段）。輪に乗った関数どうしは 1 回だけ数える
fn nesting(graph: &BTreeMap<String, Vec<String>>, cut: &BTreeMap<String, String>) -> BTreeMap<String, usize> {
    let mut depth: BTreeMap<String, usize> = cut.keys().map(|n| (n.clone(), 0)).collect_tree();
    // 深い鎖でも再帰しないように、自分の積み重ねでたどる: (名前, 次に見る辺)
    for root in graph.keys() {
        if depth.contains_key(root) {
            continue;
        }
        let mut stack: Vec<(&String, usize)> = vec![(root, 0)];
        depth.insert(root.clone(), 0);
        while let Some((n, k)) = stack.pop() {
            match graph[n].get(k) {
                Some(m) => {
                    stack.push((n, k + 1));
                    if !depth.contains_key(m) {
                        depth.insert(m.clone(), 0);
                        stack.push((m, 0));
                    }
                }
                None => {
                    let d = graph[n].iter().map(|m| depth[m] + 1).max().unwrap_or(0);
                    depth.insert(n.clone(), d);
                }
            }
        }
    }
    depth
}

/// 定義の中に出てくる名前（束縛された変数を除く）
#[derive(Default)]
struct Names {
    out: BTreeSet<String>,
    bound: Vec<String>,
}

impl Names {
    fn add(&mut self, n: &str) {
        if !self.bound.iter().any(|b| b == n) {
            self.out.insert(n.to_string());
        }
    }

    fn bind(&mut self, vars: Vec<String>, f: impl FnOnce(&mut Self)) {
        let before = self.bound.len();
        self.bound.extend(vars);
        f(self);
        self.bound.truncate(before);
    }

    fn all(&mut self, items: &[Expr]) {
        items.iter().for_each(|e| self.expr(e));
    }

    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Text(_) => {}
            Expr::Var(v) => self.add(v),
            Expr::Prime { name, .. } => self.add(name),
            Expr::Neg(a) => self.expr(a),
            Expr::Bin(_, a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Expr::Call(_, items) | Expr::Tuple(items) | Expr::List(items, ..) | Expr::Matrix { items, .. } => self.all(items),
            Expr::Apply { name, args, .. } => {
                self.add(name);
                self.all(args);
            }
            Expr::Index { name, index } => {
                self.add(name);
                self.expr(index);
            }
            Expr::Cond(f) => self.formula(f),
            // 集合・部分集合の上の Σ・Π: 1 つ目が添字、2 つ目が条件か集合
            Expr::Op { op, args } if matches!(op.as_str(), "sumset" | "prodset" | crate::parser::SUBSET_SUM | crate::parser::SUBSET_PRODUCT) && !args.is_empty() => {
                self.bind(vars_of(&args[0]), |n| n.all(&args[1..]));
            }
            Expr::Op { args, .. } => self.all(args),
            Expr::Binder { op, var, args, body } => {
                self.all(args);
                let vars = if crate::parser::binds(op) { vec![var.clone()] } else { Vec::new() };
                self.bind(vars, |n| n.expr(body));
            }
        }
    }

    fn formula(&mut self, f: &Formula) {
        match f {
            Formula::True | Formula::False => {}
            Formula::Chain(c) => self.all(&c.exprs),
            Formula::Ne(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Formula::Not(a) => self.formula(a),
            Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| self.formula(g)),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
                self.formula(a);
                self.formula(b);
            }
            Formula::In(p, s) => {
                self.expr(p);
                self.set(s);
            }
            Formula::Set(s) => self.set(s),
            Formula::Big { vars, cond, body, .. } => self.bind(vars_of(vars), |n| {
                n.formula(cond);
                n.formula(body);
            }),
            Formula::Quant { var, range, body, .. } => {
                // 範囲の中の名前は量化の外の名前
                if let Some(s) = range {
                    self.set(s);
                }
                self.bind(vec![var.clone()], |n| n.formula(body));
            }
        }
    }

    fn set(&mut self, s: &SetE) {
        match s {
            SetE::Builder { point, cond } => {
                self.bind(vars_of(point), |n| {
                    // 点の式の中の関数の名前（{f(t) ∣ …}）
                    n.expr(point);
                    n.formula(cond);
                });
            }
            SetE::Named(n) => self.add(n),
            SetE::Finite(items) => self.all(items),
            SetE::Interval { lo, hi, .. } => {
                self.expr(lo);
                self.expr(hi);
            }
            SetE::Numbers(_) | SetE::Empty => {}
            SetE::Product(parts) => parts.iter().for_each(|p| self.set(p)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) | SetE::Compose(a, b) => {
                self.set(a);
                self.set(b);
            }
            SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) | SetE::Inverse(a) => self.set(a),
            SetE::Image(f, a) | SetE::Preimage(f, a) => {
                self.add(f);
                self.set(a);
            }
            SetE::Class(a, r) => {
                self.expr(a);
                self.add(r);
            }
            SetE::Order(_, a, r) => {
                self.set(a);
                // 関係を書かなければ、定義した ≼（無ければ既定の順序）
                self.add(r.as_deref().unwrap_or("≼"));
            }
        }
    }
}

fn vars_of(e: &Expr) -> Vec<String> {
    let mut out = Vec::new();
    e.collect_vars(&mut out);
    out
}
