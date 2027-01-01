//! 直交するどの Q でも成り立つか: $F(QSQ^{\mathsf T})=QF(S)Q^{\mathsf T}$。
//!
//! Q は別の行で $Q^{\mathsf T}Q=I$・$Q\in O(n)$・$Q\in SO(n)$ と決めるか、行の頭に $\forall Q\in O(n)$ と書く。
//!
//! 1. 両辺を、行列の名前の並び（語）の 1 次結合に開き、$Q^{\mathsf T}Q=QQ^{\mathsf T}=I$ で縮める。$\operatorname{tr}$ の中は回しても同じ並びにそろえ、
//!    $\det(XY)=\det X\det Y$・$\det Q^{\mathsf T}=\det Q$・$(\det Q)^2=1$ を使う。同じ形になれば「真」（ほかの行列の成分によらない）
//! 2. ならなければ、Q に回転と折り返しの行列をいくつか入れて成分を比べ、違えばそれを反例に「偽」
//! 3. どちらでもなければ「決められません」。両辺の値がどの Q でも計算できない行は None（今までの道の答えのまま）
//!
//! $e^{QXQ^{\mathsf T}}=Qe^XQ^{\mathsf T}$ も使う（べきの和なので、多項式と同じ）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{plain, square, Row};
use crate::exact::num::{self, Rat};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel};
use fieldnum::expansion::size;

/// 語の文字: 名前と、転置か
type Word = Vec<(String, bool)>;
/// 係数の数の因子: `t:語`（跡）・`d:名前`（行列式）と、その指数
type Scalars = BTreeMap<String, i32>;
/// 行列の式: （語, 数の因子）→ 係数
type Sum = BTreeMap<(Word, Scalars), Rat>;
/// 開く項の数の上限（仕事の量の守り）
const TERMS: usize = 4000;

struct Open<'a> {
    row: &'a Row<'a>,
    /// 直交する行列の名前と、$\det Q=1$ のものだけか
    q: Vec<(String, bool)>,
    /// 対称と分かっている名前
    symmetric: Vec<String>,
    /// 決めていない大文字（どの正方行列でも）
    any: Vec<String>,
}

fn put(out: &mut Sum, k: (Word, Scalars), v: Rat) {
    let now = out.remove(&k).unwrap_or(Rat::ZERO) + v;
    if now != Rat::ZERO {
        out.insert(k, now);
    }
}

fn unit(c: Rat) -> Sum {
    if c == Rat::ZERO { Sum::new() } else { Sum::from([((Word::new(), Scalars::new()), c)]) }
}

impl Open<'_> {
    fn turns(&self, n: &str) -> bool {
        self.q.iter().any(|q| q.0 == n)
    }

    /// $QQ^{\mathsf T}$・$Q^{\mathsf T}Q$ を消す
    fn shorten(&self, w: Word) -> Word {
        let mut out = Word::new();
        for l in w {
            let l = if self.symmetric.contains(&l.0) { (l.0, false) } else { l };
            if self.turns(&l.0) && out.last().is_some_and(|p| p.0 == l.0 && p.1 != l.1) {
                out.pop();
            } else {
                out.push(l);
            }
        }
        out
    }

    fn turned(&self, w: &Word) -> Word {
        self.shorten(w.iter().rev().map(|(n, t)| (n.clone(), !t)).collect())
    }

    fn times(&self, a: &Sum, b: &Sum) -> Option<Sum> {
        if a.len() * b.len() > TERMS {
            return None;
        }
        let mut out = Sum::new();
        for ((p, x), c) in a {
            for ((q, y), d) in b {
                let mut s = x.clone();
                for (k, e) in y {
                    *s.entry(k.clone()).or_insert(0) += e;
                }
                // (det Q)² = 1
                for (q, proper) in &self.q {
                    if let Some(e) = s.get_mut(&format!("d:{q}")) {
                        *e = if *proper { 0 } else { e.rem_euclid(2) };
                    }
                }
                s.retain(|_, e| *e != 0);
                put(&mut out, (self.shorten(p.iter().chain(q).cloned().collect()), s), c.clone() * d.clone());
            }
        }
        Some(out)
    }

    fn plus(a: &Sum, b: &Sum, sign: i32) -> Sum {
        let mut out = a.clone();
        for (k, v) in b {
            put(&mut out, k.clone(), v.clone() * Rat::from(sign));
        }
        out
    }

    fn trace(&self, s: &Sum) -> Sum {
        let mut out = Sum::new();
        for ((w, k), c) in s {
            let mut w = w.clone();
            // 端どうしの Q も消える
            while w.len() > 1 && self.turns(&w[0].0) && w[w.len() - 1].0 == w[0].0 && w[0].1 != w[w.len() - 1].1 {
                w = w[1..w.len() - 1].to_vec();
            }
            // 回した並びと、転置の回した並びの中で、いちばん小さいもの
            let turns = |w: &Word| (0..w.len().max(1)).map(|k| [&w[k.min(w.len())..], &w[..k.min(w.len())]].concat()).collect::<Vec<_>>();
            let mut all = turns(&w);
            all.extend(turns(&self.turned(&w)));
            let best = all.into_iter().min().unwrap_or_default();
            let name = format!("t:{}", best.iter().map(|(n, t)| format!("{n}{}", if *t { "^T" } else { "" })).collect::<Vec<_>>().join(" "));
            let mut k = k.clone();
            *k.entry(name).or_insert(0) += 1;
            put(&mut out, (Word::new(), k), c.clone());
        }
        out
    }

    /// 行列の式を開く。`env` は、関数の引数の中身
    fn open(&self, e: &Expr, env: &[(String, Sum)], depth: usize) -> Option<Sum> {
        if depth > 24 {
            return None;
        }
        let go = |e: &Expr| self.open(e, env, depth + 1);
        Some(match e {
            Expr::Num(v) => unit(num::rat_of_literal(*v)?),
            Expr::Neg(a) => Self::plus(&Sum::new(), &go(a)?, -1),
            Expr::Var(n) => {
                if let Some((_, v)) = env.iter().rev().find(|x| x.0 == *n) {
                    return Some(v.clone());
                }
                if n == "I" && !crate::expand::is_defined(n) && !self.row.params.contains_key(n) {
                    return Some(unit(Rat::ONE));
                }
                // 行列・ベクトルの名前だけ（スライダー・数の名前は、値で比べる）
                let wide = || crate::expand::isolated(|| crate::expand::matrix_value(e, self.row.params)).ok().flatten().is_some_and(|(r, c, _)| r * c > 1);
                (self.turns(n) || self.symmetric.contains(n) || self.any.contains(n) || wide()).then_some(())?;
                Sum::from([((vec![(n.clone(), false)], Scalars::new()), Rat::ONE)])
            }
            Expr::Bin(BinOp::Add, a, b) => Self::plus(&go(a)?, &go(b)?, 1),
            Expr::Bin(BinOp::Sub, a, b) => Self::plus(&go(a)?, &go(b)?, -1),
            Expr::Bin(BinOp::Mul, a, b) => self.times(&go(a)?, &go(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => {
                let Expr::Num(d) = **b else { return None };
                let d = num::rat_of_literal(d).filter(|d| *d != Rat::ZERO)?;
                self.times(&go(a)?, &unit(Rat::ONE / d))?
            }
            Expr::Bin(BinOp::Pow, a, x) if matches!(**a, Expr::Const(Constant::E)) => self.exponential(&go(x)?),
            Expr::Call(Func::Exp, x) => self.exponential(&go(x.first()?)?),
            Expr::Bin(BinOp::Pow, a, k) => match &**k {
                Expr::Var(t) if t == "T" => self.transposed(&go(a)?),
                Expr::Neg(k) if matches!(**k, Expr::Num(1.0)) => self.inverse(&go(a)?)?,
                Expr::Num(-1.0) => self.inverse(&go(a)?)?,
                Expr::Num(k) if *k >= 0.0 && k.fract() == 0.0 && *k <= 16.0 => {
                    let base = go(a)?;
                    let mut out = unit(Rat::ONE);
                    for _ in 0..*k as usize {
                        out = self.times(&out, &base)?;
                    }
                    out
                }
                _ => return None,
            },
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("transpose", [a]) => self.transposed(&go(a)?),
                ("inv", [a]) => self.inverse(&go(a)?)?,
                ("norm", [a]) => {
                    let name = format!("n:{:?}", self.unturned(go(a)?));
                    Sum::from([((Word::new(), Scalars::from([(name, 1)])), Rat::ONE)])
                }
                ("tr", [a]) => {
                    let inner = go(a)?;
                    self.trace(&inner)
                }
                ("det", [a]) => {
                    // 1 つの語だけの行列式
                    let inner = go(a)?;
                    let mut all = inner.iter();
                    let (Some(((w, k), c)), None) = (all.next(), all.next()) else { return None };
                    if *c != Rat::ONE || !k.is_empty() {
                        return None;
                    }
                    let mut s = Scalars::new();
                    for (n, _) in w {
                        *s.entry(format!("d:{n}")).or_insert(0) += 1;
                    }
                    self.times(&Sum::from([((Word::new(), s), Rat::ONE)]), &unit(Rat::ONE))?
                }
                _ => return None,
            },
            Expr::Apply { name, primes: 0, args } => {
                let defs = crate::expand::current_defs();
                let Some(Def::Function { args: letters, .. }) = defs.get(name).filter(|_| !defs.returns(name)) else { return None };
                if letters.len() != args.len() {
                    return None;
                }
                let inside: Vec<(String, Sum)> = letters.iter().cloned().zip(args.iter().map(go).collect::<Option<Vec<_>>>()?).collect();
                let body = body_of(name)?;
                crate::expand::note_used(name);
                self.open(&body, &inside, depth + 1)?
            }
            _ => return None,
        })
    }

    /// $e^X$ を、X の形を名前にした 1 つの文字に。X の全部の語が $Q\cdots Q^{\mathsf T}$（か、その逆）なら、Q を外に出す
    fn exponential(&self, s: &Sum) -> Sum {
        for (q, t) in self.q.iter().flat_map(|q| [(&q.0, false), (&q.0, true)]) {
            let own = |l: Option<&(String, bool)>, t: bool| l.is_some_and(|l| l.0 == *q && l.1 == t);
            if s.keys().any(|k| !k.0.is_empty()) && s.keys().all(|k| k.0.is_empty() || k.0.len() > 1 && own(k.0.first(), t) && own(k.0.last(), !t)) {
                let inside: Sum = s.iter().map(|((w, k), c)| ((if w.is_empty() { w.clone() } else { w[1..w.len() - 1].to_vec() }, k.clone()), c.clone())).collect_tree();
                let word = vec![(q.clone(), t), (format!("e{inside:?}"), false), (q.clone(), !t)];
                return Sum::from([((word, Scalars::new()), Rat::ONE)]);
            }
        }
        Sum::from([((vec![(format!("e{s:?}"), false)], Scalars::new()), Rat::ONE)])
    }

    /// 直交する行列だけの積の逆行列（転置）
    fn inverse(&self, s: &Sum) -> Option<Sum> {
        let mut all = s.iter();
        let (Some(((w, k), c)), None) = (all.next(), all.next()) else { return None };
        (*c == Rat::ONE && k.is_empty() && w.iter().all(|l| self.turns(&l.0))).then(|| self.transposed(s))
    }

    /// ノルム（作用素・フロベニウス・ベクトルの長さ）が同じまま、全部の語の左端にそろった Q・右端にそろった Q を外したもの
    fn unturned(&self, mut s: Sum) -> Sum {
        for left in [true, false] {
            loop {
                let end = |w: &Word| if left { w.first() } else { w.last() }.cloned();
                let Some(first) = s.keys().next().and_then(|k| end(&k.0)).filter(|l| self.turns(&l.0)) else { break };
                if s.keys().any(|k| end(&k.0).as_ref() != Some(&first)) {
                    break;
                }
                s = s.into_iter().map(|((mut w, k), c)| { w.remove(if left { 0 } else { w.len() - 1 }); ((w, k), c) }).collect_tree();
            }
        }
        s
    }

    fn transposed(&self, s: &Sum) -> Sum {
        let mut out = Sum::new();
        for ((w, k), c) in s {
            put(&mut out, (self.turned(w), k.clone()), c.clone());
        }
        out
    }
}

/// 関数の行の、右辺（書いたまま）
fn body_of(name: &str) -> Option<Expr> {
    let defs = crate::expand::current_defs();
    let head = crate::views::written(name);
    let line = defs.views.lines().into_iter().find_map(|l| {
        let (left, right) = l.split_once('=')?;
        let rest = left.trim().strip_prefix(head.as_str())?.trim();
        (rest.starts_with('(') && rest.ends_with(')')).then(|| right.to_string())
    })?;
    crate::parser::parse_with(&line, &crate::expand::names()).ok()
}

/// 直交する行列を決める行 $Q^{\mathsf T}Q=I$・$QQ^{\mathsf T}=I$・$Q\in O(n)$ の名前と、$\det Q=1$ のもの（$SO(n)$）だけか、書いてあれば次数 n
fn orthogonal(line: &str) -> Option<(String, bool, Option<usize>)> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some((n, set)) = t.split_once('∈') {
        let set = set.replace(['{', '}'], "");
        let inner = set.strip_prefix("SO(").or_else(|| set.strip_prefix("O("))?.strip_suffix(')')?;
        return inner.parse::<usize>().ok().map(|size| (n.to_string(), set.starts_with('S'), Some(size)));
    }
    let left = t.strip_suffix("=I")?;
    let name = left.strip_suffix("^(T)").and_then(|w| w.strip_prefix(&w[..w.len() / 2]).filter(|b| *b == &w[..w.len() / 2]).map(str::to_string)).or_else(|| {
        let (a, b) = left.split_once("^(T)")?;
        (a == b).then(|| a.to_string())
    })?;
    (!name.is_empty() && name.chars().all(char::is_alphanumeric)).then_some((name, false, None))
}

/// 直交・対称と決めるだけの行 $Q^{\mathsf T}Q=I$・$S^{\mathsf T}=S$（その名前を、ほかの行が決めていないとき）の種類の文
pub(crate) fn declared(source: &str, params: &crate::eval::Params) -> Option<String> {
    let free = |n: &str| n.chars().count() == 1 && !crate::expand::is_defined(n) && !params.contains_key(n) && crate::expand::current_defs().views.get(n).is_none_or(|c| c.line.trim() == source.trim());
    let t: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some((n, proper, size)) = orthogonal(source).filter(|q| free(&q.0) && q.0.chars().all(|c| c.is_ascii_uppercase())) {
        let size = size.map_or(String::new(), |k| format!("{k} 次の"));
        return Some(format!("{n} は、{size}直交する行列（{n}ᵀ{n} = I）{}。{n} の入ったほかの等式を、どの {n} でも成り立つか確かめます", if proper { "で、行列式が 1" } else { "" }));
    }
    let within = t.split_once('∈').filter(|(_, set)| set.replace(['{', '}'], "").starts_with("Sym(") && set.ends_with(')')).map(|(n, _)| n.to_string());
    let n = same_when_turned(&t).or(within).filter(|n| free(n) && n.chars().all(|c| c.is_ascii_uppercase()))?;
    Some(format!("{n} は、対称な行列（{n}ᵀ = {n}）。{n} の入ったほかの等式で使います"))
}

/// $S^{\mathsf T}=S$ の行の S（空白を除いた文）
fn same_when_turned(l: &str) -> Option<String> {
    let (a, b) = l.split_once('=')?;
    a.strip_suffix("^(T)").filter(|n| *n == b).or_else(|| b.strip_suffix("^(T)").filter(|n| *n == a)).map(str::to_string)
}

/// 行の答えの文。直交する文字が無い・読めない・決められないなら None
pub(super) fn decide(row: &Row) -> Option<String> {
    let mut text = row.source.trim().to_string();
    let mut found = None;
    // ∀Q∈O(3) は、文の変換で @forall(Q∈O) (3) … になる
    if let Some(rest) = text.strip_prefix("@forall(") {
        let ((head, rest), proper) = rest.split_once("∈O)").map(|r| (r, false)).or_else(|| rest.split_once("∈SO)").or_else(|| rest.split_once("∈{SO})")).or_else(|| rest.split_once("∈ {SO})")).map(|r| (r, true)))?;
        let (n, body) = rest.trim_start().strip_prefix('(')?.split_once(')')?;
        let size = n.trim().parse::<usize>().ok()?;
        found = Some((head.trim().to_string(), proper, Some(size)));
        let body = body.trim().trim_start_matches([',', ':']).trim();
        let c: Vec<char> = body.chars().collect();
        let wrapped = c.first() == Some(&'(') && crate::views::matching(&c, 0) == Some(c.len() - 1);
        text = if wrapped { c[1..c.len() - 1].iter().collect() } else { body.to_string() };
    }
    if text.matches('=').count() != 1 || text.contains(['∀', '∃', '⇒', '⇔', '∈', '≠', '<', '>', '⦃']) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let taken = |n: &str| crate::expand::is_defined(n) || row.params.contains_key(n);
    let tokens = crate::parser::tokenize(&text).ok()?;
    let used = |n: &str| tokens.iter().any(|t| matches!(&t.tok, crate::parser::Tok::Var(v) if v == n));
    let mut all: Vec<(String, bool, Option<usize>)> = found.into_iter().collect();
    for o in lines.iter().filter(|l| l.trim() != row.source.trim()).filter_map(|l| orthogonal(l)) {
        if !all.iter().any(|q| q.0 == o.0) {
            all.push(o);
        }
    }
    all.retain(|q| used(&q.0) && !taken(&q.0));
    if all.is_empty() {
        return None;
    }
    let size = all.iter().find_map(|q| q.2);
    let q: Vec<(String, bool)> = all.into_iter().map(|q| (q.0, q.1)).collect();
    let chains = crate::parser::parse_system_with(&text, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    // S^T = S の行がある名前
    let squeeze = |l: &str| l.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let mut symmetric: Vec<String> = lines
        .iter()
        .filter_map(|l| {
            let l = squeeze(l);
            if let Some((n, set)) = l.split_once('∈') {
                return set.replace(['{', '}'], "").starts_with("Sym(").then(|| n.to_string());
            }
            same_when_turned(&l)
        })
        .collect();
    // 成分が対称に書いてある行列の名前
    for t in &tokens {
        let crate::parser::Tok::Var(n) = &t.tok else { continue };
        if let Some((m, items)) = square(&Expr::Var(n.clone()), row).filter(|_| crate::expand::is_defined(n)) {
            if (0..m * m).all(|k| items[k] == items[k % m * m + k / m]) {
                symmetric.push(n.clone());
            }
        }
    }
    // 決めていない大文字 A は、どの正方行列でも。左辺が、右辺に出てこない名前だけの D = QᵀAQ は、D を決める行
    let mut any: Vec<String> = tokens
        .iter()
        .filter_map(|t| if let crate::parser::Tok::Var(n) = &t.tok { Some(n.clone()) } else { None })
        .filter(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_uppercase()) && !matches!(n.as_str(), "I" | "T" | "E" | "O") && !taken(n) && !q.iter().any(|q| q.0 == *n))
        .collect();
    any.sort();
    any.dedup();
    if any.iter().any(|n| matches!(l, Expr::Var(v) if v == n) && !r.uses_var(n)) {
        any.clear();
    }
    let of = Open { row, q: q.clone(), symmetric: symmetric.clone(), any: any.clone() };
    let shown = q.iter().map(|q| crate::expand::screen_name(&q.0).to_string()).collect::<Vec<_>>().join("・");
    let same = (|| Some(Open::plus(&of.open(l, &[], 0)?, &of.open(r, &[], 0)?, -1)))();
    if same.is_some_and(|d| d.is_empty()) {
        let which = if q.iter().all(|q| q.1) { "行列式が 1 の、直交する" } else { "直交する" };
        let every = if any.is_empty() { String::new() } else { format!("、どの行列 {} でも", any.iter().map(|n| crate::expand::screen_name(n).to_string()).collect::<Vec<_>>().join(", ")) };
        return Some(format!("成り立つ（真）。{which}どの {shown} でも{every}（両辺を開き、{0}ᵀ{0} = {0}{0}ᵀ = I で縮めると同じ式）", crate::expand::screen_name(&q[0].0)));
    }
    let any: Vec<(String, bool)> = any.into_iter().map(|n| (n.clone(), symmetric.contains(&n))).collect();
    match counter(row, l, r, &q, &any, size) {
        (_, Some(why)) => Some(format!("成り立たない（偽）。反例: {why}")),
        (0, None) => None,
        (tried, None) => Some(format!("直交するどの {shown} でも成り立つかは、決められません（回転・折り返しを {tried} 通り入れた所では等しい）")),
    }
}

/// Q に数の行列を入れて、違う成分を探す（比べられた Q の数と、反例の文）
fn counter(row: &Row, l: &Expr, r: &Expr, q: &[(String, bool)], any: &[(String, bool)], size_of: Option<usize>) -> (usize, Option<String>) {
    let mut tried = 0;
    let proper = q.iter().any(|q| q.1);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let tries: [(usize, Vec<f64>, String); 7] = [
        (3, vec![0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0], "z 軸のまわりの 90° の回転".into()),
        (3, vec![1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0], "x 軸のまわりの 90° の回転".into()),
        (3, vec![half, -half, 0.0, half, half, 0.0, 0.0, 0.0, 1.0], "z 軸のまわりの 45° の回転".into()),
        (3, vec![-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], "x の向きの折り返し".into()),
        (2, vec![0.0, -1.0, 1.0, 0.0], "90° の回転".into()),
        (2, vec![half, -half, half, half], "45° の回転".into()),
        (2, vec![-1.0, 0.0, 0.0, 1.0], "x の向きの折り返し".into()),
    ];
    let tries: Vec<_> = tries.into_iter().filter(|t| !(proper && t.2.ends_with("折り返し")) && size_of.is_none_or(|n| n == t.0)).collect();
    for (at, (n, _, _)) in tries.iter().enumerate() {
        let n = *n;
        // 名前が 2 つ以上なら、同じ大きさの別の行列を 1 つずつ
        let own: Vec<&(usize, Vec<f64>, String)> = tries[at..].iter().chain(&tries[..at]).filter(|t| t.0 == n).collect();
        let shown = q.iter().enumerate().map(|(k, q)| format!("{} が {}", crate::expand::screen_name(&q.0), own[k % own.len()].2)).collect::<Vec<_>>().join("、");
        let number = |v: &f64| if *v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(*v) };
        let matrix = |k: usize| Expr::Matrix { rows: n, cols: n, items: own[k % own.len()].1.iter().map(number).collect() };
        // 決めていない行列 A には、成分の違う小さい整数の行列
        let entry = |at: usize, k: usize| -> f64 {
            let (i, j) = (k / n, k % n);
            let k = if any[at].1 { i.min(j) * n + i.max(j) } else { k };
            ((k * 3 + at * 5) % 7) as f64 + 1.0
        };
        let filled = |at: usize| Expr::Matrix { rows: n, cols: n, items: (0..n * n).map(|k| Expr::Num(entry(at, k))).collect() };
        let shown = any.iter().enumerate().fold(shown, |s, (at, a)| {
            let rows: Vec<String> = (0..n).map(|i| format!("({})", (0..n).map(|j| plain(entry(at, i * n + j))).collect::<Vec<_>>().join(", "))).collect();
            format!("{s}、{} が ({})", crate::expand::screen_name(&a.0), rows.join(", "))
        });
        let value = |e: &Expr| -> Option<Vec<f64>> {
            let e = e.substitute(&|v| q.iter().position(|q| q.0 == v).map(&matrix).or_else(|| any.iter().position(|a| a.0 == v).map(filled)));
            let e = crate::views::matrix_rows::opened(&e, row.params).unwrap_or(e);
            let items = match square(&e, row) {
                Some((_, items)) => items,
                None => vec![crate::expand::isolated(|| crate::expand::number_value(&e, row.params)).ok()??],
            };
            crate::expand::numbers(&items, row.params)
        };
        let (Some(a), Some(b)) = (value(l), value(r)) else { continue };
        if a.len() != b.len() {
            continue;
        }
        tried += 1;
        let far = 1e-9 * size(&a).max(size(&b)).max(1.0);
        if let Some(k) = (0..a.len()).find(|k| (a[*k] - b[*k]).abs() > far) {
            let part = if a.len() == 1 { String::new() } else { format!("{}が、", crate::expand::parts::place(k, n)) };
            return (tried, Some(format!("{shown}のとき、{part}左辺 {}・右辺 {}", plain(a[k]), plain(b[k]))));
        }
    }
    (tried, None)
}
