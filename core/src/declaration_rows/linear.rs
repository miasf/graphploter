//! 「$T:V\to W$ は線型」の下の、式を決めていない線型写像の文。
//!
//! - $T(0)=0$・$T(au+bv)=aT(u)+bT(v)$・$T(2v)=2T(v)$: 引数を和と定数倍に開いて、両辺を「係数 × $T^k$(ベクトル)」の和にして比べる。
//!   違えば、$T$ を数の線の上の定数倍 $T(x)=\lambda x$ とした値の例を書く
//! - $T(v)=0$・$T(v)=\lambda v$・$T(u)=T(v)$ のように、1 文字の値だけの等式は、主張ではなく $v$ についての条件と読む
//! - $\dim V=\dim\ker T+\operatorname{rank}T$: 核の次元 $k$・階数 $r$・$W$ の残りの次元 $c$ は 0 以上のどの整数にもなる
//!   （単射なら $k=0$、全射なら $c=0$）ので、$\dim V=k+r$・$\dim W=r+c$ を入れた 1 次式の係数で決まる

use std::collections::BTreeMap;

use super::fraction::Q;
use super::{arrow, name_of, said, tight, Page, Told};
use crate::parser::{BinOp, Expr, Formula, Rel};

/// 線型写像の宣言
#[derive(Debug, Clone)]
struct Map {
    name: String,
    /// 始域と終域の名前（書いてあれば）
    sides: Option<(String, String)>,
    injective: bool,
    surjective: bool,
}

fn declared(line: &str) -> Option<Map> {
    let (who, word) = said(line)?;
    let (name, sides) = match arrow(who) {
        Some((f, x, y)) => (f, Some((tight(&x), tight(&y)))),
        None => (name_of(who)?, None),
    };
    let word = word.replace("線形", "線型");
    let plain = word.trim_end_matches("写像").trim_end_matches("変換").trim_end_matches("作用素");
    let (injective, surjective) = match plain {
        "線型" | "線型な" => (false, false),
        "線型単射" | "単射な線型" | "単射線型" | "単射である線型" => (true, false),
        "線型全射" | "全射な線型" | "全射線型" | "全射である線型" => (false, true),
        "線型同型" | "同型な線型" | "線型全単射" | "全単射な線型" => (true, true),
        _ => return None,
    };
    Some(Map { name, sides, injective, surjective })
}

/// 係数: 数の文字の積ごとの分数
type Poly = BTreeMap<Vec<String>, Q>;
/// ベクトルの式: （$T$ を当てた回数・ベクトルの文字）ごとの係数
type Vector = BTreeMap<(u32, String), Poly>;

#[derive(Debug, Clone)]
enum Value {
    Number(Poly),
    Vector(Vector),
}

fn add(a: &mut Poly, b: &Poly, k: Q) -> Option<()> {
    for (m, v) in b {
        let now = a.get(m).copied().unwrap_or(Q::ZERO).add(v.mul(k)?)?;
        if now.is_zero() { a.remove(m) } else { a.insert(m.clone(), now) };
    }
    Some(())
}

fn times(a: &Poly, b: &Poly) -> Option<Poly> {
    let mut out = Poly::new();
    for (m, v) in a {
        for (n, w) in b {
            let mut all: Vec<String> = m.iter().chain(n).cloned().collect();
            all.sort();
            add(&mut out, &Poly::from([(all, v.mul(*w)?)]), Q::ONE)?;
        }
    }
    Some(out)
}

/// ベクトルの文字（u・v・w・x・y・z・p・q と番号つき、矢印・太字）。ほかの 1 文字は数
fn vector(n: &str) -> Option<bool> {
    if n.starts_with("vec_") || n.starts_with("bf_") {
        return Some(true);
    }
    let first = n.chars().next()?;
    if crate::parser::is_greek_letter(n) {
        return Some(false);
    }
    if !first.is_ascii_lowercase() || !n[1..].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match first {
        'u' | 'v' | 'w' | 'x' | 'y' | 'z' | 'p' | 'q' => Some(true),
        'a' | 'b' | 'c' | 'd' | 'k' | 'l' | 'm' | 'n' | 'r' | 's' | 't' => Some(false),
        _ => None,
    }
}

fn zero(v: &Value) -> bool {
    match v {
        Value::Number(p) => p.is_empty(),
        Value::Vector(v) => v.is_empty(),
    }
}

/// 0 は、数の 0 でもベクトルの 0 でもよい
fn as_vector(v: Value) -> Option<Vector> {
    match v {
        Value::Vector(v) => Some(v),
        Value::Number(p) => p.is_empty().then(Vector::new),
    }
}

fn sum(a: Value, b: Value, k: Q) -> Option<Value> {
    if let (Value::Number(a), Value::Number(b)) = (&a, &b) {
        let mut a = a.clone();
        add(&mut a, b, k)?;
        return Some(Value::Number(a));
    }
    let (mut a, b) = (as_vector(a)?, as_vector(b)?);
    for (key, p) in b {
        let slot = a.entry(key).or_default();
        add(slot, &p, k)?;
    }
    a.retain(|_, p| !p.is_empty());
    Some(Value::Vector(a))
}

fn scaled(p: &Poly, v: Vector) -> Option<Vector> {
    let mut out = Vector::new();
    for (k, c) in v {
        let c = times(p, &c)?;
        if !c.is_empty() {
            out.insert(k, c);
        }
    }
    Some(out)
}

fn read_value(e: &Expr, map: &Map) -> Option<Value> {
    Some(match e {
        Expr::Num(v) => {
            let q = Q::of(*v)?;
            Value::Number(if q.is_zero() { Poly::new() } else { Poly::from([(Vec::new(), q)]) })
        }
        Expr::Var(n) if *n == map.name => return None,
        Expr::Var(n) => {
            let one = Poly::from([(Vec::new(), Q::ONE)]);
            if vector(n)? { Value::Vector(Vector::from([((0, n.clone()), one)])) } else { Value::Number(Poly::from([(vec![n.clone()], Q::ONE)])) }
        }
        Expr::Neg(a) => sum(Value::Number(Poly::new()), read_value(a, map)?, Q::ONE.neg())?,
        Expr::Bin(BinOp::Add, a, b) => sum(read_value(a, map)?, read_value(b, map)?, Q::ONE)?,
        Expr::Bin(BinOp::Sub, a, b) => sum(read_value(a, map)?, read_value(b, map)?, Q::ONE.neg())?,
        Expr::Bin(BinOp::Mul, a, b) => match (read_value(a, map)?, read_value(b, map)?) {
            (Value::Number(a), Value::Number(b)) => Value::Number(times(&a, &b)?),
            (Value::Number(a), Value::Vector(v)) | (Value::Vector(v), Value::Number(a)) => Value::Vector(scaled(&a, v)?),
            _ => return None,
        },
        Expr::Bin(BinOp::Div, a, b) => {
            let Value::Number(b) = read_value(b, map)? else { return None };
            let k = b.get(&Vec::new()).copied().filter(|_| b.len() == 1)?;
            sum(Value::Number(Poly::new()), read_value(a, map)?, Q::ONE.over(k)?)?
        }
        Expr::Apply { name, primes: 0, args } if *name == map.name => {
            let [a] = args.as_slice() else { return None };
            let v = as_vector(read_value(a, map)?)?;
            Value::Vector(v.into_iter().map(|((k, n), c)| ((k + 1, n), c)).collect())
        }
        _ => return None,
    })
}

/// 引数が 1 文字だけの $T(v)$ しか無い式か（$T(v)=\lambda v$ は、$v$ を決める条件）
fn single(e: &Expr, map: &Map) -> bool {
    match e {
        Expr::Apply { args, .. } => args.iter().all(|a| matches!(a, Expr::Var(_)) || matches!(a, Expr::Apply { .. }) && single(a, map)),
        Expr::Neg(a) => single(a, map),
        Expr::Bin(_, a, b) => single(a, map) && single(b, map),
        _ => true,
    }
}

/// 違う 2 つの式の値が違う例: ベクトルは数、$T(x)=\lambda x$
fn example(gap: &Vector, map: &Map) -> Option<String> {
    let mut letters: Vec<String> = Vec::new();
    for ((_, v), p) in gap {
        for n in std::iter::once(v).chain(p.keys().flatten()) {
            if !letters.contains(n) {
                letters.push(n.clone());
            }
        }
    }
    letters.sort();
    // 1, 2, 3 を順に入れる（0 でない多項式なので、広げればいつか当たる）
    for top in 1..=4i128 {
        let many = (top as u128).checked_pow(letters.len() as u32 + 1)?;
        for code in 0..many.min(4096) {
            let at = |k: usize| (code / (top as u128).pow(k as u32) % top as u128) as i128 + 1;
            let rate = at(letters.len());
            let value = |n: &String| letters.iter().position(|l| l == n).map(at);
            let mut all = Q::ZERO;
            for ((times, v), p) in gap {
                for (m, q) in p {
                    let mut one = q.mul(Q::new(value(v)?, 1)?)?;
                    for n in m {
                        one = one.mul(Q::new(value(n)?, 1)?)?;
                    }
                    for _ in 0..*times {
                        one = one.mul(Q::new(rate, 1)?)?;
                    }
                    all = all.add(one)?;
                }
            }
            if !all.is_zero() {
                let t = crate::expand::screen_name(&map.name);
                let put: Vec<String> = letters.iter().enumerate().map(|(k, n)| format!("{} = {}", crate::expand::screen_name(n.trim_start_matches("vec_").trim_start_matches("bf_")), at(k))).collect();
                return Some(format!("数の線の上の {t}(x) = {}x で {}", if rate == 1 { String::new() } else { rate.to_string() }, put.join("、")));
            }
        }
    }
    None
}

/// 等式 1 つの、両辺の差
fn gap(f: &Formula, map: &Map) -> Option<Vector> {
    let Formula::Chain(c) = f else { return None };
    let ([a, b], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    as_vector(sum(read_value(a, map)?, read_value(b, map)?, Q::ONE.neg())?)
}

/// 差 `a` が `b` の 0 でない定数倍か
fn multiple(a: &Vector, b: &Vector) -> Option<bool> {
    let (key, p) = a.iter().next()?;
    let (m, v) = p.iter().next()?;
    let Some(w) = b.get(key).and_then(|q| q.get(m)) else { return Some(false) };
    let back = sum(Value::Vector(a.clone()), Value::Vector(b.clone()), v.over(*w)?.neg())?;
    Some(zero(&back))
}

fn values(own: &str, map: &Map) -> Option<Told> {
    let f = crate::parser::parse_formula(own, std::slice::from_ref(&map.name)).ok()?;
    // T(u)=T(v) ⇒ T(u-v)=0: 差が定数倍で、どちらからも出る
    if let Formula::Implies(a, b) | Formula::Iff(a, b) = &f {
        let (a, b) = (gap(a, map)?, gap(b, map)?);
        let t = crate::expand::screen_name(&map.name);
        return (b.is_empty() && matches!(f, Formula::Implies(..)) || !a.is_empty() && !b.is_empty() && multiple(&a, &b)?)
            .then(|| Told { kind: format!("成り立つ（真）。{t} の線型性で、両方の等式が同じ式になります"), notes: vec![format!("上の行を条件に、どの線型写像 {t} でもと読みました")] });
    }
    let Formula::Chain(c) = f else { return None };
    if c.rels.is_empty() || c.rels.iter().any(|r| *r != Rel::Eq) {
        return None;
    }
    let sides: Vec<Value> = c.exprs.iter().map(|e| read_value(e, map)).collect::<Option<_>>()?;
    let t = crate::expand::screen_name(&map.name);
    let notes = vec![format!("上の行を条件に、どの線型写像 {t} でもと読みました")];
    for k in 1..sides.len() {
        let gap = sum(sides[0].clone(), sides[k].clone(), Q::ONE.neg())?;
        if zero(&gap) {
            continue;
        }
        let gap = as_vector(gap)?;
        // 始域と終域が違う写像では、T(v) と v は比べられない
        let times: Vec<u32> = gap.keys().map(|x| x.0).collect();
        if map.sides.as_ref().is_some_and(|(a, b)| a != b) && times.iter().any(|x| *x != times[0]) {
            return None;
        }
        if c.exprs.iter().all(|e| single(e, map)) {
            return Some(Told { kind: format!("{t} とベクトルについての条件です（どの線型写像でも成り立つ等式ではありません）"), notes: Vec::new() });
        }
        // 単射・全射の写像でも使える例（λ は 0 でない）
        return Some(Told { kind: format!("成り立たない（偽）。反例: {}", example(&gap, map)?), notes });
    }
    Some(Told { kind: format!("成り立つ（真）。{t} の線型性（和と定数倍を保つ）から出ます"), notes })
}

/// 次元の式の文字を、核の次元 k・階数 r・終域の残り c に
fn dimensions(own: &str, map: &Map) -> Option<Told> {
    let (v, w) = map.sides.clone()?;
    let n = &map.name;
    if v == w || name_of(&v).is_none() || name_of(&w).is_none() {
        return None;
    }
    let mut t = tight(own);
    let forms = [
        (vec![format!("@dim@ker{n}"), format!("@dim(@ker{n})"), format!("@dim@ker({n})"), format!("@dim(@ker({n}))")], "(k)"),
        (vec![format!("@rank{n}"), format!("@rank({n})"), format!("@dimIm{n}"), format!("@dim(Im{n})"), format!("@dimIm({n})"), format!("@dim(Im({n}))")], "(r)"),
        (vec![format!("@dim{v}"), format!("@dim({v})")], "(k+r)"),
        (vec![format!("@dim{w}"), format!("@dim({w})")], "(r+c)"),
    ];
    for (spelled, to) in &forms {
        for s in spelled {
            t = t.replace(s.as_str(), to);
        }
    }
    let rest = t.replace("(k)", "").replace("(r)", "").replace("(k+r)", "").replace("(r+c)", "");
    if rest.len() == t.len() || !rest.chars().all(|c| c.is_ascii_digit() || "+-*/()=<>≤≥.".contains(c)) {
        return None;
    }
    let Formula::Chain(c) = crate::parser::parse_formula(&t, &[]).ok()? else { return None };
    if c.rels.is_empty() {
        return None;
    }
    let sides: Vec<Poly> = c.exprs.iter().map(|e| if let Value::Number(p) = read_value(e, map)? { Some(p) } else { None }).collect::<Option<_>>()?;
    let shown = crate::expand::screen_name(n);
    // dim ker T=0・dim V=5 は、T・V についての条件
    let counted: usize = forms.iter().map(|(_, to)| t.matches(to).count()).sum();
    if counted == 1 && c.rels == [Rel::Eq] {
        return Some(Told { kind: format!("{shown} についての条件です（どの線型写像でも成り立つ等式ではありません）"), notes: Vec::new() });
    }
    let kind = match (map.injective, map.surjective) {
        (true, true) => "線型同型写像",
        (true, false) => "単射な線型写像",
        (false, true) => "全射な線型写像",
        _ => "線型写像",
    };
    let notes = vec![format!("上の行を条件に、有限次元の空間の間のどの{kind} {shown} でもと読みました")];
    for (at, rel) in c.rels.iter().enumerate() {
        // 左 ≤ 右 の向きの差
        let (small, big) = if matches!(rel, Rel::Ge | Rel::Gt) { (&sides[at + 1], &sides[at]) } else { (&sides[at], &sides[at + 1]) };
        let mut gap = big.clone();
        add(&mut gap, small, Q::ONE.neg())?;
        let part = |n: &str| if map.injective && n == "k" || map.surjective && n == "c" { Q::ZERO } else { gap.get(&vec![n.to_string()]).copied().unwrap_or(Q::ZERO) };
        if gap.keys().any(|m| m.len() > 1) {
            return None;
        }
        let fixed = gap.get(&Vec::new()).copied().unwrap_or(Q::ZERO);
        let equal = *rel == Rel::Eq;
        let strict = matches!(rel, Rel::Lt | Rel::Gt);
        let mut broken: Option<[i128; 3]> = None;
        if fixed.sign() < 0 || equal && !fixed.is_zero() || strict && fixed.is_zero() {
            broken = Some([0; 3]);
        }
        for (slot, n) in ["k", "r", "c"].iter().enumerate() {
            let q = part(n);
            if broken.is_none() && (q.sign() < 0 || equal && !q.is_zero()) {
                let mut at = [0; 3];
                at[slot] = if equal { 1 } else { fixed.over(q.neg())?.past() };
                broken = Some(at);
            }
        }
        if let Some([k, r, c]) = broken {
            let (v, w) = (super::words::pretty(&v), super::words::pretty(&w));
            return Some(Told { kind: format!("成り立たない（偽）。反例: dim {v} = {}、dim {w} = {}、dim ker {shown} = {k}、rank {shown} = {r}", k + r, r + c), notes });
        }
    }
    Some(Told { kind: format!("成り立つ（真）。次元定理 dim {} = dim ker {shown} + rank {shown} から出ます", super::words::pretty(&v)), notes })
}

pub(super) fn read(own: &str, page: &Page) -> Option<Told> {
    let t = tight(own);
    if t.contains(['⦃', '⟦', '∈', ';', '\'', '→', 'は', '∘']) {
        return None;
    }
    let maps: Vec<Map> = page.lines.iter().filter_map(|l| declared(l)).collect();
    let map = maps.iter().find(|m| t.contains(&format!("{}(", m.name)) || t.contains("@dim") || t.contains("@rank"))?;
    // T を決めた行（式・行列）・T についてのほかの条件があれば、今までの道
    let about = |l: &&str| declared(l).is_none() && arrow(l).is_none() && crate::generic::uses(l, &map.name);
    if page.decided(&map.name) || page.lines.iter().any(about) {
        return None;
    }
    if let Some((v, w)) = &map.sides {
        if t.contains("@dim") && [v, w].iter().any(|n| name_of(n).is_some_and(|n| page.decided(&n))) {
            return None;
        }
    }
    if t.contains("@dim") || t.contains("@rank") { dimensions(own, map) } else { values(own, map) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(head: &str, t: &str) -> String {
        let params = crate::eval::Params::new();
        let page = Page { lines: vec![head], params: &params };
        read(t, &page).map_or("なし".into(), |t| t.kind)
    }

    #[test]
    fn linear_maps() {
        for t in ["T(0)=0", "T(u+v)=T(u)+T(v)", "T(av)=aT(v)", "T(au+bv)=aT(u)+bT(v)", "T(u-v)=T(u)-T(v)", "T(2v)=2T(v)", "T(-v)=-T(v)", "T((u+v)/2)=(T(u)+T(v))/2"] {
            assert!(told("T:V→W は線型", t).starts_with("成り立つ（真）"), "{t}: {}", told("T:V→W は線型", t));
        }
        for t in ["T(2v)=T(v)", "T(u+v)=T(u)-T(v)", "T(u+v)=T(u)", "T(av)=a^(2)T(v)", "T(av)=bT(v)"] {
            let got = told("T:V→W は線型写像", t);
            assert!(t.contains('^') && got == "なし" || got.starts_with("成り立たない（偽）"), "{t}: {got}");
        }
        for t in ["T(v)=0", "T(u)=T(v)"] {
            assert!(told("T:V→W は線型", t).contains("条件です"), "{t}");
        }
        assert!(told("f は線形変換", "f(f(u+v))=f(f(u))+f(f(v))").starts_with("成り立つ"));
        assert_eq!(told("T:V→W は線型", "T(u)=u+1"), "なし");
        assert!(told("T:V→W は線型", "T(u)=T(v)⇒T(u-v)=0").starts_with("成り立つ（真）"));
        assert!(told("T:V→W は線型", "T(u)=T(v)⇔T(2u-2v)=0").starts_with("成り立つ（真）"));
        assert_eq!(told("T:V→W は線型", "T(u)=0⇒T(v)=0"), "なし");
    }

    #[test]
    fn ranks() {
        for t in ["@dim V= @dim @ker T+ @rank T", "@dim @ker T+ @dim Im T= @dim V", "@rank T<= @dim W", "@rank T<= @dim V", "@dim V- @dim W<= @dim @ker T"] {
            assert!(told("T:V→W は線型", t).starts_with("成り立つ（真）"), "{t}: {}", told("T:V→W は線型", t));
        }
        for t in ["@dim W= @dim @ker T+ @rank T", "@dim V= @dim W", "@rank T< @dim W", "@rank T>=1"] {
            assert!(told("T:V→W は線型", t).starts_with("成り立たない（偽）"), "{t}: {}", told("T:V→W は線型", t));
        }
        assert!(told("T:V→W は線型同型写像", "@dim V= @dim W").starts_with("成り立つ（真）"));
        assert!(told("T:V→W は単射な線型写像", "@dim V<= @dim W").starts_with("成り立つ（真）"));
        assert!(told("T:V→W は全射な線型写像", "@dim V<= @dim W").starts_with("成り立たない（偽）"));
    }
}
