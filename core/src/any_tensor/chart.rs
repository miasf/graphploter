//! 座標と計量の決まった一覧の式のうち、決めていない文字・関数の入るもの:
//! $ds^2=-A(r)dt^2+B(r)dr^2+\dots$ の $\Gamma^t_{tr}=\frac{A'(r)}{2A(r)}$、$M$ の値を決めていないシュワルツシルトの計量、$(\mathcal L_Xg)_{ij}=0$、
//! 成分で書いた計量 $g_{rr}=1,\ g_{\theta\theta}=r^2$。
//!
//! 点の座標・決めていない関数の値と偏導関数・$\sin\theta$ と $\cos\theta$（2 乗の和が 1）・$e^u$ を、関係の無い値とみて計算する。
//! 角の間の関係は、整数倍と和 $\sin2\theta,\ \sin(\theta+\varphi)$ だけを知っている。半分の角・平方根・$\pi$ の入る角は読まない。
//!
//! 全部の名前に値の決まっている一覧は、今までの道（`derivatives/covariant.rs`）が読む

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::eval::{letters, Given, Mode, Role, Setting};
use super::read::{self, field_letter, greek, Node, Op, Slot};
use super::{change, heads, names_of, steady_letter, visit, Above, Case, Uses, At};

/// 座標と計量
#[derive(Clone, Debug)]
pub(super) struct Chart {
    pub names: Vec<String>,
    /// $dr$ を文字 `∆r` と書いた 2 次式
    pub square: Option<Rc<Node>>,
    /// 成分で決めた $g_{ij}$（書いていない成分は 0）
    pub cells: Vec<(usize, usize, Rc<Node>)>,
    /// 成分の並びを決めた場 $X(x,y)=(\dots)$
    pub fields: BTreeMap<String, Vec<Rc<Node>>>,
    /// 決めていない関数と、その変数（座標の番号）。定数は空
    pub free: BTreeMap<String, Vec<usize>>,
}

/// 計量の行の右辺（$ds^2=\dots$ か $g=\dots dx^2\dots$）
fn square(l: &str) -> Option<&str> {
    let (h, r) = l.trim().split_once('=')?;
    let h = h.replace(' ', "");
    (h == "ds^(2)" || h == "g" && !r.contains('⟦')).then_some(r).filter(|r| !r.contains('='))
}

/// 成分の行 `g_(rr)=…` の、番号 2 つと右辺
fn cell(l: &str) -> Option<([String; 2], String)> {
    let (h, r) = l.trim().split_once('=')?;
    let inside = h.trim().strip_prefix("g_(")?.strip_suffix(')')?;
    let c: Vec<char> = inside.chars().collect();
    let mut out = Vec::new();
    let mut k = 0;
    while k < c.len() {
        if c[k].is_whitespace() || matches!(c[k], '{' | '}') {
            k += 1;
            continue;
        }
        let run: String = c[k..].iter().take_while(|x| x.is_ascii_alphabetic()).collect();
        let word = ["theta", "phi", "psi", "chi", "eta", "rho", "tau"].iter().find(|w| run.starts_with(**w)).map_or(1, |w| w.len());
        (!run.is_empty()).then_some(())?;
        out.push(run[..word].to_string());
        k += word;
    }
    let pair: [String; 2] = out.try_into().ok()?;
    let coordinate = |n: &String| matches!(n.as_str(), "t" | "x" | "y" | "z" | "r" | "u" | "v" | "w" | "theta" | "phi" | "psi" | "chi" | "eta" | "rho" | "tau");
    pair.iter().all(coordinate).then(|| (pair, r.to_string()))
}

/// 一覧の座標と計量（行の番号と）
pub(super) fn chart(lines: &[&str]) -> Option<(Chart, Vec<usize>)> {
    let mut out = Chart { names: Vec::new(), square: None, cells: Vec::new(), fields: BTreeMap::new(), free: BTreeMap::new() };
    if let Some((k, r)) = lines.iter().enumerate().find_map(|(k, l)| Some((k, square(l)?))) {
        out.names = read::differentials(r)?;
        (2..=4).contains(&out.names.len()).then_some(())?;
        out.square = Some(Rc::new(settled(read::quadratic(r, &out.names)?, &out.names)));
        return Some((out, vec![k]));
    }
    let cells: Vec<(usize, [String; 2], String)> = lines.iter().enumerate().filter_map(|(k, l)| cell(l).map(|(p, r)| (k, p, r))).collect();
    for (_, p, _) in &cells {
        for n in p {
            if !out.names.contains(n) {
                out.names.push(n.clone());
            }
        }
    }
    (2..=4).contains(&out.names.len()).then_some(())?;
    let at = |n: &String| out.names.iter().position(|m| m == n).unwrap_or(0);
    let read = cells.iter().map(|(_, p, r)| Some((at(&p[0]), at(&p[1]), Rc::new(settled(read::quadratic(r, &out.names)?, &out.names))))).collect::<Option<Vec<_>>>()?;
    out.cells = read;
    Some((out, cells.iter().map(|c| c.0).collect()))
}

fn settled(mut n: Node, names: &[String]) -> Node {
    settle(&mut n, names, &mut 0);
    n
}

/// 座標の名前の番号を数の番号に、$r_s$ を 1 つの名前に
fn settle(n: &mut Node, names: &[String], count: &mut usize) {
    change(n, &mut |x| {
        let mut put = |s: &mut Slot| {
            if let Some(k) = names.iter().position(|n| *n == s.name) {
                *count += 1;
                s.name = format!("#{count}.{}", k + 1);
            }
        };
        if let Node::Sym(n, s) = x {
            if names.contains(n) && s.len() == 1 && !s[0].up {
                *n = format!("{n}_{}", s[0].name);
                s.clear();
            }
        }
        match x {
            Node::Sym(_, s) | Node::Part(_, s) => s.iter_mut().for_each(&mut put),
            Node::Delta(a, b) => [a, b].into_iter().for_each(&mut put),
            Node::Pre(Op::Partial(s) | Op::Nabla(s), _) | Node::Bare(Op::Partial(s) | Op::Nabla(s)) => put(s),
            _ => {}
        }
        // 𝓛_{∂_φ}: 座標の場
        if let Node::Pre(Op::Lie(y) | Op::Along(y) | Op::Inside(y), _) = x {
            if let Node::Bare(Op::Partial(s)) = &**y {
                **y = Node::Sym("∂".into(), vec![s.clone()]);
            }
        }
    });
}

/// 名前の使われ方（座標の一覧の中）
#[derive(Default)]
struct Seen {
    bare: bool,
    /// 座標の番号だけの下付き・引数・プライム（数の関数のしるし）
    partial: bool,
    args: Option<Vec<usize>>,
    ranks: BTreeMap<usize, Vec<bool>>,
}

fn base(n: &str) -> &str {
    n.trim_end_matches('\'')
}

/// 行を、座標の決まった式として読む。2 つ目は、数の定数とも関数とも読める名前
pub(super) fn case(row: &str, above: &[&str], decided: &dyn Fn(&str) -> bool) -> Option<(Case, Above, Vec<String>)> {
    let lines: Vec<&str> = above.iter().copied().filter(|l| l.trim() != row.trim()).collect();
    let (mut chart, rows) = chart(&lines)?;
    let mut count = 0;
    let mut own = read::sides_on(row, &mut count, &chart.names)?;
    own.iter_mut().for_each(|n| settle(n, &chart.names, &mut count));
    let mut ab = Above::default();
    ab.used.push(if chart.square.is_some() { lines[rows[0]].split('=').next().map_or("ds²".into(), |h| if h.trim() == "g" { "g".into() } else { "ds²".to_string() }) } else { "g".into() });
    let mut need: BTreeSet<String> = names_of(&own).into_iter().map(|x| base(&x.0).to_string()).collect();
    for n in chart.square.iter().chain(chart.cells.iter().map(|c| &c.2)) {
        need.extend(names_of(std::slice::from_ref(&**n)).into_iter().map(|x| base(&x.0).to_string()));
    }
    // 使う名前を決めた行
    let mut taken: BTreeSet<usize> = rows.iter().copied().collect();
    loop {
        let before = taken.len();
        for (k, l) in lines.iter().enumerate() {
            if taken.contains(&k) || !heads(l).iter().any(|h| need.contains(h)) {
                continue;
            }
            taken.insert(k);
            let mut v = match field(l, &chart.names, &mut count) {
                Some((name, cells)) => {
                    let cells: Vec<Rc<Node>> = cells.into_iter().map(|mut c| {
                        settle(&mut c, &chart.names, &mut count);
                        Rc::new(c)
                    }).collect();
                    cells.iter().for_each(|c| need.extend(names_of(std::slice::from_ref(&**c)).into_iter().map(|x| base(&x.0).to_string())));
                    ab.used.push(name.clone());
                    chart.fields.insert(name, cells);
                    continue;
                }
                None => read::sides_on(l, &mut count, &chart.names)?,
            };
            v.iter_mut().for_each(|n| settle(n, &chart.names, &mut count));
            need.extend(names_of(&v).into_iter().map(|x| base(&x.0).to_string()));
            ab.used.extend(heads(l));
            ab.take(v)?;
        }
        if taken.len() == before {
            break;
        }
    }
    if !ab.more.is_empty() || !ab.turns.is_empty() || !ab.laws.is_empty() {
        return None;
    }
    // 名前の使われ方
    let mut seen: BTreeMap<String, Seen> = BTreeMap::new();
    let mut inside: Vec<&Node> = own.iter().collect();
    inside.extend(ab.given.values().map(|g| &*g.by));
    inside.extend(chart.fields.values().flatten().map(|n| &**n));
    let metric: Vec<&Node> = chart.square.iter().map(|n| &**n).chain(chart.cells.iter().map(|c| &*c.2)).collect();
    inside.extend(&metric);
    let in_metric: BTreeSet<String> = metric.iter().flat_map(|n| names_of(std::slice::from_ref(*n))).map(|x| base(&x.0).to_string()).collect();
    let mut odd = false;
    for n in &inside {
        visit(n, &mut |x| {
            match x {
                Node::Sym(n, s) => {
                    let e = seen.entry(base(n).to_string()).or_default();
                    let marks = s.iter().all(|s| s.name.starts_with('#') && !s.up);
                    if s.is_empty() {
                        e.bare = true;
                        e.partial |= n.ends_with('\'');
                    } else if marks && !matches!(n.as_str(), "R" | "Ric" | "Riem" | "g" | "Gamma") {
                        e.partial = true;
                    } else {
                        e.ranks.entry(s.len()).or_insert_with(|| s.iter().map(|s| s.up).collect());
                    }
                }
                Node::Call(f, a) => {
                    if let Node::Sym(n, s) = &**f {
                        let at: Option<Vec<usize>> = a.iter().map(|x| if let Node::Sym(n, s) = x { chart.names.iter().position(|m| m == n).filter(|_| s.is_empty()) } else { None }).collect();
                        if let (Some(at), true) = (at, s.is_empty()) {
                            let e = seen.entry(base(n).to_string()).or_default();
                            odd |= e.args.as_ref().is_some_and(|b| *b != at);
                            e.args = Some(at);
                            e.partial = true;
                        }
                    }
                }
                Node::Pre(Op::Pull(_) | Op::Star | Op::Ln | Op::Rot, _) | Node::Int(..) => odd = true,
                _ => {}
            };
        });
    }
    if odd {
        return None;
    }
    let size = chart.names.len();
    let every: Vec<usize> = (0..size).collect();
    let (mut roles, mut ups) = (BTreeMap::new(), BTreeMap::new());
    let mut either = Vec::new();
    let mut unknown = false;
    let mut geometric = false;
    for (n, s) in &seen {
        if chart.names.contains(n) || n.starts_with('∆') || chart.fields.contains_key(n) || n == "∂" {
            continue;
        }
        let special = matches!(n.as_str(), "g" | "R" | "Ric" | "Riem" | "Gamma") || n == "K" && size == 2;
        geometric |= special;
        // 番号の文字と座標の関数を、同じ名前で使う式は読まない
        if special && !in_metric.contains(n) {
            if decided(n) {
                return None;
            }
            continue;
        }
        for (r, up) in &s.ranks {
            if !ab.given.contains_key(&(n.clone(), *r)) && !special {
                ups.insert((n.clone(), *r), up.clone());
                unknown = true;
            }
        }
        if ab.given.keys().any(|k| k.0 == *n) || !s.bare && !s.partial {
            continue;
        }
        if let Some(up) = s.ranks.values().next().filter(|_| !s.partial && !special) {
            roles.insert(n.clone(), Role::Tensor(up.clone()));
            continue;
        }
        // 値の決まっている文字は、スライダーの値を使う今までの道で
        if decided(n) || n == "pi" {
            return None;
        }
        unknown = true;
        if field_letter(n) && !s.partial {
            roles.insert(n.clone(), Role::Tensor(vec![true]));
            continue;
        }
        roles.insert(n.clone(), Role::Scalar);
        let at = match &s.args {
            Some(a) => a.clone(),
            None if s.partial => every.clone(),
            None if steady_letter(n) || matches!(n.as_str(), "Lambda" | "R" | "L" | "Q" | "J") || in_metric.contains("∆") => Vec::new(),
            None => {
                either.push(n.clone());
                every.clone()
            }
        };
        chart.free.insert(n.clone(), at);
    }
    // 𝓛_Xg は、今までの道に無い
    let mut lie = false;
    own.iter().for_each(|n| visit(n, &mut |x| {
        lie |= matches!(x, Node::Pre(Op::Lie(_), y) if matches!(&**y, Node::Sym(g, _) if g == "g"));
        geometric |= matches!(x, Node::Pre(Op::Nabla(_) | Op::Along(_) | Op::Lie(_) | Op::Lap | Op::Div | Op::Grad, _));
    }));
    (geometric && (unknown || lie || !chart.cells.is_empty())).then_some(())?;
    // 番号に使う文字が、値の決まった名前なら読まない
    for n in &own {
        let c = letters(n, true).ok()?;
        if c.free.iter().any(|x| !x.0.starts_with('#') && (decided(&x.0) || !(greek(&x.0) || x.0.len() == 1))) {
            return None;
        }
    }
    let mut u = Uses::default();
    own.iter().for_each(|n| u.walk(n, At::Any));
    let set = Setting { roles, ups, given: ab.given.clone(), signs: ab.signs.clone(), turns: Vec::new(), laws: BTreeMap::new(), units: Vec::new(), mode: Mode::Curved, steady: Vec::new(), letters: BTreeMap::new(), chart: Some(chart) };
    Some((Case { sides: own, set, forms: Vec::new(), ties: Vec::new(), dims: vec![size], more: Vec::new(), rest: Vec::new(), metric: true, hint: Default::default() }, ab, either))
}

/// 場の行 `X(x,y)=(…,…)`（引数が座標の全部か、数の関数なら一部）
fn field(l: &str, names: &[String], count: &mut usize) -> Option<(String, Vec<Node>)> {
    let (h, r) = l.split_once('=')?;
    let (name, args) = read::head(h)?;
    args.iter().all(|a| names.contains(a)).then_some(())?;
    let cells = read::list_on(r, count, names)?;
    (cells.len() == 1 || cells.len() == names.len() && args == names).then_some((name, cells))
}

/// 計量の成分 $g_{ij}$ の式の 2 倍（$dr$ の文字に 0 と 1 を入れて作る）の、入れる値
pub(super) fn ticks(n: usize, i: usize, j: usize) -> Vec<u64> {
    (0..n).map(|k| u64::from(k == i) + u64::from(k == j && i != j)).collect()
}


/// 上の行で決めた名前か
pub(super) fn has(given: &BTreeMap<(String, usize), Given>, n: &str) -> bool {
    given.keys().any(|k| k.0 == n)
}
