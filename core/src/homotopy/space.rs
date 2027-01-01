//! 図形の名前の式 $S^2\times S^1$・$S^1\vee S^1$・$\Sigma T^2$・$D^2/S^1$・$\mathbb R^3\setminus\{0\}$ を、作り方の木 [`Space`] に読む。
//!
//! 読むのは計算エンジンの文。名前 $X$・商 $X/{\sim}$・端の数の大小は、呼び出し側（[`World`]）に聞く。読めない形は None で、推し量らない

use super::groups::{lowered, raised, Word};

/// 式の一覧から分かること
pub(crate) trait World {
    /// 名前 `X` の行の右辺
    fn named(&self, name: &str) -> Option<String>;
    /// 数の式の値
    fn number(&self, text: &str) -> Option<f64>;
    /// 辺の貼り合わせの商 `X/(∼)`・`[0,1]×[0,1]/((0,t)∼(1,t))`
    fn glued(&self, text: &str) -> Option<Space>;
    /// 回転数の決まった写像 `f`（$f(z)=z^n$）の n
    fn degree(&self, name: &str) -> Option<i64>;
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Space {
    /// 点 k 個（とびとび）
    Points(usize),
    /// 閉じた球体・閉区間
    Ball(usize),
    /// ℝⁿ・開いた球体・開区間
    Open(usize),
    /// 端が片方だけの区間 [0, ∞)
    Half,
    Sphere(usize),
    /// 実射影空間
    Proj(usize),
    /// 複素射影空間
    CProj(usize),
    /// レンズ空間 L(p, q)
    Lens(i64, i64),
    /// 閉曲面から円板を b 個除いたもの: 向き付け可能か・種数（向き付けできなければ射影平面の個数）・b
    Surface(bool, usize, usize),
    /// 閉じた図形から k 点を除いたもの
    Minus(Box<Space>, usize),
    Product(Vec<Space>),
    Wedge(Vec<Space>),
    Disjoint(Vec<Space>),
    /// 連結和（曲面でないもの）
    Joined(Vec<Space>),
    Suspension(Box<Space>),
    Cone(Box<Space>),
    /// 円周 k 個の 1 点の和に、語に沿って円板を貼ったもの
    Discs(usize, Vec<Word>),
    /// 作り方は書いたとおりで、右の形とホモトピー同値と分かるもの（同相とは限らない）
    Like(String, Box<Space>),
}

use Space::*;

const OPEN: [char; 4] = ['(', '[', '⦃', '⟦'];
const CLOSE: [char; 4] = [')', ']', '⦄', '⟧'];

/// 括弧の外の字の位置。半開区間 `[0,1)` があるので、括弧の種類は合わせない
fn outside(t: &str, at: impl Fn(char) -> bool) -> Vec<(usize, char)> {
    outside_by(t, &at)
}

/// [`outside`] の中身（呼ぶ所ごとに写しを作らないように、総称でない関数にする）
fn outside_by(t: &str, at: &dyn Fn(char) -> bool) -> Vec<(usize, char)> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (k, c) in t.char_indices() {
        if OPEN.contains(&c) {
            depth += 1;
        } else if CLOSE.contains(&c) {
            depth -= 1;
        } else if depth == 0 && at(c) {
            out.push((k, c));
        }
    }
    out
}

pub(crate) fn split(t: &str, at: impl Fn(char) -> bool) -> Vec<&str> {
    split_by(t, &at)
}

fn split_by<'a>(t: &'a str, at: &dyn Fn(char) -> bool) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (k, c) in outside_by(t, at) {
        out.push(t[from..k].trim());
        from = k + c.len_utf8();
    }
    out.push(t[from..].trim());
    out
}

/// 初めの括弧と組になる括弧の位置
fn matching(t: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (k, c) in t.char_indices() {
        if OPEN.contains(&c) {
            depth += 1;
        } else if CLOSE.contains(&c) {
            depth -= 1;
            if depth == 0 {
                // 丸括弧・角括弧で始まる文だけを見る。違う種類の括弧で閉じた文は読まない
                return c.is_ascii().then_some(k);
            }
        }
    }
    None
}

/// 全体を包む丸括弧を外す（開区間 `(0,1)` は、中にカンマがあるので外さない）
pub(crate) fn bare(t: &str) -> &str {
    let mut t = t.trim();
    while t.starts_with('(') && t.ends_with(')') && matching(t) == Some(t.len() - 1) && outside(&t[1..t.len() - 1], |c| c == ',').is_empty() {
        t = t[1..t.len() - 1].trim();
    }
    t
}

pub(crate) fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 名前 1 つ（`X`・`X_1`・`X_(1)`）
pub(crate) fn name(t: &str) -> Option<String> {
    let t = t.trim();
    let mut c = t.chars();
    let first = c.next()?;
    let rest: String = c.collect();
    let sub = rest.is_empty() || rest.strip_prefix('_').is_some_and(|s| !s.is_empty() && s.trim_matches(['(', ')']).chars().all(char::is_alphanumeric));
    (first.is_alphabetic() && !"ℝℤℕℚℂ".contains(first) && sub).then(|| t.replace(['(', ')'], ""))
}

fn whole(t: &str, world: &dyn World) -> Option<usize> {
    let t = bare(t);
    let v = t.parse::<usize>().ok().map(|n| n as f64).or_else(|| world.number(t))?;
    (v >= 0.0 && v.fract() == 0.0 && v < 1e6).then_some(v as usize)
}

/// 後ろの冪 `A^(n)`・`A^n`
fn powered(t: &str) -> Option<(&str, &str)> {
    let k = outside(t, |c| c == '^').last()?.0;
    let e = t[k + 1..].trim();
    let one = if e.starts_with('(') { matching(e) == Some(e.len() - 1) } else { !e.is_empty() && e.chars().all(char::is_alphanumeric) };
    one.then(|| (t[..k].trim(), bare(e)))
}

pub(crate) fn read(text: &str, world: &dyn World) -> Option<Space> {
    read_at(text, world, 0).map(Space::settled)
}

fn read_at(text: &str, world: &dyn World, depth: usize) -> Option<Space> {
    if depth > 24 {
        return None;
    }
    let t = bare(text);
    let go = |t: &str| read_at(t, world, depth + 1);
    let list = |v: Vec<&str>| v.into_iter().map(go).collect::<Option<Vec<_>>>();
    if t.is_empty() || !outside(t, |c| "=<>≤≥∈∉⊆⊂⇒⇔≅≃,;".contains(c)).is_empty() {
        // 開区間 (0,1) の端のカンマは、括弧の中
        return None;
    }
    let parts = split(t, |c| "⊔⨿".contains(c));
    if parts.len() > 1 {
        return Some(Disjoint(list(parts)?));
    }
    let parts = split(t, |c| c == '⋕');
    if parts.len() > 1 {
        return joined(list(parts)?);
    }
    let parts = split(t, |c| c == '∨');
    if parts.len() > 1 {
        return Some(Wedge(list(parts)?));
    }
    // 貼り合わせ X ∪_f D²・D² ∪_{S¹} D²
    if let [(k, _)] = outside(t, |c| c == '∪')[..] {
        let rest = t[k + '∪'.len_utf8()..].trim().strip_prefix('_')?;
        let end = if rest.starts_with('(') { matching(rest)? + 1 } else { rest.chars().next()?.len_utf8() };
        return attached(&t[..k], bare(&rest[..end]), &rest[end..], world, &go);
    }
    if let [(k, _)] = outside(t, |c| c == '/')[..] {
        if let Some(s) = divided(t[..k].trim(), t[k + 1..].trim(), world, &go) {
            return Some(s);
        }
        if outside(t, |c| c == '×').is_empty() {
            return world.glued(t);
        }
    }
    if let [(k, _)] = outside(t, |c| c == '∖')[..] {
        return without(&t[..k], bare(&t[k + '∖'.len_utf8()..]), world, &go);
    }
    let parts = split(t, |c| c == '×');
    if parts.len() > 1 {
        return Some(Product(list(parts)?));
    }
    let parts = split(t, |c| c == '∧');
    if parts.len() > 1 {
        // 球面どうしのスマッシュ積
        return list(parts)?.into_iter().map(Space::settled).try_fold(0, |n, s| match s {
            Sphere(m) => Some(n + m),
            Points(2) => Some(n),
            _ => None,
        }).map(ball_edge);
    }
    atom(t, world, &go)
}

/// $S^n$（$S^0$ は 2 点）
fn ball_edge(n: usize) -> Space {
    if n == 0 { Points(2) } else { Sphere(n) }
}

fn atom(t: &str, world: &dyn World, go: &dyn Fn(&str) -> Option<Space>) -> Option<Space> {
    // 懸垂 ΣX・Σ²X・S(X) でなく Σ だけ、錐 CX・C(X)
    if let Some(r) = t.strip_prefix("{Sigma}") {
        let r = r.trim_start();
        if let Some(g) = r.strip_prefix('_') {
            return whole(g, world).map(|g| Surface(true, g, 0));
        }
        let (times, r) = match r.strip_prefix('^') {
            Some(r) => {
                let end = if r.starts_with('(') { matching(r)? + 1 } else { r.chars().next()?.len_utf8() };
                (whole(&r[..end], world)?, &r[end..])
            }
            None => (1, r),
        };
        let mut s = go(r)?;
        for _ in 0..times {
            s = Suspension(Box::new(s));
        }
        return Some(s);
    }
    if let Some(n) = name(t) {
        if let Some(r) = world.named(&n) {
            return go(&r);
        }
    }
    let tail = |head: &str| t.strip_prefix(head).map(str::trim_start);
    if let Some(r) = tail("C").filter(|r| !r.is_empty() && !r.starts_with(['^', '_']) && world.named("C").is_none()) {
        return go(r).map(|s| Cone(Box::new(s)));
    }
    let squeezed = tight(t);
    match squeezed.as_str() {
        "ℝ" | "[-∞,∞]" | "(-∞,∞)" => return Some(Open(1)),
        "ℂ" => return Some(Open(2)),
        "ℂ^(×)" => return Some(Minus(Box::new(Sphere(2)), 2)),
        "ℝ^(×)" => return Some(Disjoint(vec![Open(1), Open(1)])),
        "SO(2)" | "U(1)" => return Some(Sphere(1)),
        "SO(3)" => return Some(Proj(3)),
        "SU(2)" | "{Sp}(1)" => return Some(Sphere(3)),
        "U(2)" => return Some(Product(vec![Sphere(1), Sphere(3)])),
        "O(2)" => return Some(Disjoint(vec![Sphere(1), Sphere(1)])),
        _ => {}
    }
    if let Some(r) = squeezed.strip_prefix("L(").and_then(|r| r.strip_suffix(')')) {
        let [p, q] = split(r, |c| c == ',')[..] else { return None };
        let (p, q) = (whole(p, world)? as i64, world.number(q)? as i64);
        return (p >= 2 && coprime(p, q)).then_some(Lens(p, q.rem_euclid(p)));
    }
    for (head, tail) in [("P^(", ")(ℝ)"), ("ℝP^(", ")")] {
        if let Some(n) = squeezed.strip_prefix(head).and_then(|r| r.strip_suffix(tail)) {
            return whole(n, world).map(Proj);
        }
    }
    for (head, tail) in [("P^(", ")(ℂ)"), ("ℂP^(", ")")] {
        if let Some(n) = squeezed.strip_prefix(head).and_then(|r| r.strip_suffix(tail)) {
            return whole(n, world).map(CProj);
        }
    }
    if let Some(s) = interval(t, world) {
        return Some(s);
    }
    if let Some(inner) = t.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')) {
        return written(inner, world, go);
    }
    if let Some(r) = t.strip_prefix('∂') {
        return match go(r)?.settled() {
            Ball(n) => Some(ball_edge(n - 1)),
            Surface(_, _, b) if b > 0 => Some(Disjoint(vec![Sphere(1); b])),
            _ => None,
        };
    }
    if let Some((b, e)) = powered(t) {
        let n = whole(e, world)?;
        // 名前 S・D・T・B は、自分で決めた行があれば、その冪
        if let Some(r) = name(b).and_then(|b| world.named(&b)) {
            let s = go(&r)?;
            return (n > 0).then(|| Product(vec![s; n]));
        }
        return match b {
            "ℝ" => Some(if n == 0 { Points(1) } else { Open(n) }),
            "ℂ" => Some(if n == 0 { Points(1) } else { Open(2 * n) }),
            "S" => Some(ball_edge(n)),
            "D" | "B" => Some(if n == 0 { Points(1) } else { Ball(n) }),
            "T" => (n > 0).then(|| Product(vec![Sphere(1); n])),
            _ if b.starts_with(['[', '(']) => go(b).filter(|_| n > 0).map(|s| Product(vec![s; n])),
            _ => None,
        };
    }
    None
}

fn coprime(a: i64, b: i64) -> bool {
    let (mut a, mut b) = (a, b.rem_euclid(a));
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a == 1
}

fn interval(t: &str, world: &dyn World) -> Option<Space> {
    let (a, b) = (t.chars().next()?, t.chars().next_back()?);
    if !"[(".contains(a) || !"])".contains(b) || matching(t) != Some(t.len() - 1) {
        return None;
    }
    let [l, r] = split(&t[1..t.len() - 1], |c| c == ',')[..] else { return None };
    let (low, high) = (matches!(l, "-∞" | "- ∞"), r == "∞");
    if !low && !high || !low && r != "∞" {
        // 端の大小が決まらなければ、区間かどうかも分からない
        if !(world.number(l)? < world.number(r)?) {
            return None;
        }
    }
    let (left, right) = (a == '[' && !low, b == ']' && !high);
    Some(match (left, right) {
        (true, true) => Ball(1),
        (false, false) => Open(1),
        _ => Half,
    })
}

/// 集合の書き方: 点の並び `⦃0,1⦄`、`(x,y)∣(x,y)∈[0,1]×[0,1]`、$x^2+y^2=1$ などの球面・球体、`x∣(x∈ℝ^(3))∧(@norm(x)=1)`
fn written(inner: &str, world: &dyn World, go: &dyn Fn(&str) -> Option<Space>) -> Option<Space> {
    let sides = split(inner, |c| c == '∣');
    let [head, cond] = sides[..] else { return (sides.len() == 1).then(|| points(inner, world)).flatten().map(Points) };
    let head = tight(head);
    let vars: Vec<String> = match head.strip_prefix('(').and_then(|h| h.strip_suffix(')')) {
        Some(h) => h.split(',').map(String::from).collect(),
        None => vec![head.clone()],
    };
    if vars.iter().any(|v| name(v).is_none()) {
        return None;
    }
    let mut room: Option<Space> = None;
    let mut rule: Option<String> = None;
    for c in split(cond, |c| c == '∧') {
        let c = tight(bare(c));
        if let Some(r) = c.strip_prefix(&format!("{head}∈")) {
            if room.replace(go(r)?.settled()).is_some() {
                return None;
            }
        } else if rule.replace(c).is_some() {
            return None;
        }
    }
    let Some(rule) = rule else { return room };
    let dims = match room {
        Some(Open(n)) => n,
        None if vars.len() > 1 => vars.len(),
        _ => return None,
    };
    // 関係の字で分ける（1 < x²+y² < 4 は 3 つに）
    let (mut pieces, mut signs): (Vec<String>, Vec<String>) = (vec![String::new()], Vec::new());
    for c in rule.chars() {
        if "=<>≤≥≠".contains(c) {
            if pieces.last().is_some_and(String::is_empty) && !signs.is_empty() {
                signs.last_mut()?.push(c);
            } else {
                signs.push(c.to_string());
                pieces.push(String::new());
            }
        } else {
            pieces.last_mut()?.push(c);
        }
    }
    // 長さか、長さの 2 乗。中心は、数だけずらしてもよい
    let square = |t: &str, v: &str| {
        let t = t.strip_suffix("^(2)")?;
        let t = bare(t);
        (t == v || t.strip_prefix(v).is_some_and(|c| c.starts_with(['+', '-']) && world.number(c.trim_start_matches('+')).is_some())).then_some(())
    };
    let measured = |left: &str| if vars.len() == 1 {
        let v = &vars[0];
        dims > 1 && [format!("@norm({v})"), format!("abs({v})"), format!("@norm({v})^(2)"), format!("abs({v})^(2)")].contains(&left.to_string())
    } else {
        let terms = split(left, |c| c == '+');
        dims == vars.len() && terms.len() == dims && vars.iter().zip(&terms).all(|(v, t)| square(t, v).is_some())
    };
    let sphere = || ball_edge(dims - 1);
    match (pieces.as_slice(), signs.as_slice()) {
        ([left, right], [sign]) if measured(left) => {
            let r = world.number(right)?;
            match sign.as_str() {
                // 原点だけを除いたもの
                "≠" | ">" if r == 0.0 => Some(Product(vec![sphere(), Open(1)])),
                _ if !(r > 0.0) => None,
                "=" => Some(sphere()),
                "<=" | "≤" => Some(Ball(dims)),
                "<" => Some(Open(dims)),
                ">" => Some(Product(vec![sphere(), Open(1)])),
                ">=" | "≥" => Some(Product(vec![sphere(), Half])),
                _ => None,
            }
        }
        // 球殻・円環
        ([low, left, high], [a, b]) if measured(left) => {
            let (low, high) = (world.number(low)?, world.number(high)?);
            if !(0.0 <= low && low < high) {
                return None;
            }
            let open = |s: &str| match s {
                "<" => Some(true),
                "<=" | "≤" => Some(false),
                _ => None,
            };
            let (a, b) = (open(a)?, open(b)?);
            if low == 0.0 && !a {
                return Some(if b { Open(dims) } else { Ball(dims) });
            }
            Some(Product(vec![sphere(), if a && b { Open(1) } else if a || b { Half } else { Ball(1) }]))
        }
        _ => None,
    }
}

/// 並べた点の個数。数なら同じ値は 1 つに数え、文字どうしは違う点とする
fn points(inner: &str, world: &dyn World) -> Option<usize> {
    let mut seen: Vec<String> = Vec::new();
    for p in split(inner, |c| c == ',') {
        if p.is_empty() {
            return None;
        }
        let key = world.number(p).map_or_else(|| tight(p), |v| format!("{v}"));
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    Some(seen.len())
}

/// `{0}` の 1 要素の波括弧は、保存した行では小数部分の命令で届く
fn listed(t: &str) -> Option<&str> {
    let t = t.trim();
    t.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')).or_else(|| t.strip_prefix("@fracpart(").and_then(|r| r.strip_suffix(')'))).filter(|r| !r.contains('∣'))
}

/// 除く点のうち、図形 `left` に入っているものの個数。入っているかが分からない点があれば None
///
/// 座標を書いた点は、$\mathbb R^n$ と $S^n$ でだけ確かめる（円板 $x^2+y^2<4$ から遠くの点を除いても、形は変わらない）。
/// 値を決めていない文字の点 $p$ は、図形の中の点とする
fn removed(left: &str, inner: &str, world: &dyn World) -> Option<usize> {
    let mut place = tight(bare(left));
    for _ in 0..8 {
        let Some(r) = name(&place).and_then(|n| world.named(&n)) else { break };
        place = tight(bare(&r));
    }
    let flat = if place.starts_with("[-∞,∞]") && split(&place, |c| c == '×').iter().all(|f| *f == "[-∞,∞]") {
        Some(split(&place, |c| c == '×').len())
    } else {
        place.strip_prefix('ℝ').and_then(|r| if r.is_empty() { Some(1) } else { whole(r.strip_prefix('^')?, world) })
    };
    let round = place.strip_prefix("S^").and_then(|r| whole(r, world)).filter(|_| world.named("S").is_none());
    let mut seen: Vec<String> = Vec::new();
    for p in split(inner, |c| c == ',') {
        let mut p = tight(p);
        if let Some(r) = name(&p).and_then(|n| world.named(&n)) {
            p = tight(&r);
        }
        let tuple = p.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|r| split(r, |c| c == ',').len() > 1);
        let at: Option<Vec<f64>> = match tuple {
            Some(r) => Some(split(r, |c| c == ',').into_iter().map(|c| world.number(c)).collect::<Option<_>>()?),
            None => world.number(&p).map(|v| vec![v]),
        };
        let key = match at {
            // 値の無い文字
            None if name(&p).is_some() => p,
            None => return None,
            Some(v) => {
                let origin = v == [0.0];
                match (flat, round) {
                    (Some(n), _) if v.len() == n => {}
                    // ℝⁿ∖{0} の 0 は原点
                    (Some(_), _) if origin => {}
                    (_, Some(n)) if v.len() == n + 1 => {
                        if (v.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() > 1e-12 {
                            continue;
                        }
                    }
                    _ if place == "ℂ" && v.len() == 1 => {}
                    _ => return None,
                }
                // 原点は、0 と書いても (0, 0) と書いても 1 つ
                if v.iter().all(|x| *x == 0.0) { "0".into() } else { v.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(",") }
            }
        };
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    Some(seen.len())
}

/// $X\setminus A$
fn without(left: &str, right: &str, world: &dyn World, go: &dyn Fn(&str) -> Option<Space>) -> Option<Space> {
    let x = go(left)?.settled();
    if let Some(inner) = listed(right) {
        let k = removed(left, inner, world)?;
        return match x {
            Open(n) => Some(Minus(Box::new(Sphere(n)), k + 1)),
            Sphere(_) | Proj(_) | CProj(_) | Lens(..) | Surface(_, _, 0) => Some(Minus(Box::new(x), k)),
            Product(ref v) if v.iter().all(|s| matches!(s, Sphere(_) | Proj(_) | CProj(_) | Surface(_, _, 0))) => Some(Minus(Box::new(x), k)),
            _ => None,
        };
    }
    // ℝⁿ から座標の部分空間 ℝᵏ を除いたもの
    match (x, go(right)?.settled()) {
        (Open(n), Open(k)) if k < n => Some(Product(vec![ball_edge(n - k - 1), Open(k + 1)])),
        _ => None,
    }
}

/// $X/A$（A を 1 点に）・$\mathbb R^n/\mathbb Z^n$・$S^n/(x\sim-x)$
fn divided(left: &str, right: &str, world: &dyn World, go: &dyn Fn(&str) -> Option<Space>) -> Option<Space> {
    let r = bare(right);
    let base = go(left).map(Space::settled);
    if r.contains('∼') {
        let t = tight(r);
        let flips = |s: &str| s.split_once('∼').is_some_and(|(a, b)| b.strip_prefix('-').is_some_and(|b| bare(b) == a) || a.strip_prefix('-').is_some_and(|a| bare(a) == b));
        return match base {
            Some(Sphere(n)) if flips(&t) => Some(Proj(n)),
            _ => None,
        };
    }
    let lattice = |t: &str| -> Option<usize> {
        let t = bare(t);
        if let Some((b, e)) = powered(t) {
            return (bare(b) == "ℤ").then(|| whole(e, world)).flatten();
        }
        let scale = t.strip_suffix('ℤ')?.trim();
        (scale.is_empty() || world.number(scale).is_some_and(|v| v != 0.0)).then_some(1)
    };
    if let Some(n) = split(r, |c| c == '×').into_iter().try_fold(0, |n, t| Some(n + lattice(t)?)) {
        // 割る前が ℝⁿ と書いてあるときだけ
        return (tight(left).starts_with('ℝ') && base? == Open(n) && n > 0).then(|| Product(vec![Sphere(1); n]));
    }
    let x = base?;
    let a = match listed(r) {
        Some(inner) => {
            let k = points(inner, world)?;
            if let (Ball(1), [p, q]) = (&x, &split(inner, |c| c == ',')[..]) {
                // 区間の両端
                let ends = bare(left).strip_prefix('[').and_then(|t| t.strip_suffix(']')).map(|t| split(t, |c| c == ',').iter().map(|e| world.number(e)).collect::<Vec<_>>());
                let (p, q) = (world.number(p), world.number(q));
                if p.is_some() && q.is_some() && ends.is_some_and(|e| e == [p, q] || e == [q, p]) {
                    return Some(Sphere(1));
                }
            }
            Points(k)
        }
        None => go(r)?.settled(),
    };
    // 積の片側の端 Y×{0}: 錐
    if let (Product(_), Some((k, _))) = (&x, outside(r, |c| c == '×').last()) {
        let parts = split(left, |c| c == '×');
        let (y, end) = (tight(&r[..*k]), &r[k + '×'.len_utf8()..]);
        let last = parts.last()?;
        let front = tight(left.trim_end().strip_suffix(last)?.trim_end().strip_suffix('×')?);
        if tight(bare(&front)) == tight(bare(&y)) && interval(bare(last), world) == Some(Ball(1)) {
            let ends = split(&bare(last)[1..bare(last).len() - 1], |c| c == ',').iter().map(|e| world.number(e)).collect::<Vec<_>>();
            let at = listed(bare(end)).and_then(|e| world.number(e));
            if at.is_some() && ends.contains(&at) {
                return Some(Cone(Box::new(go(&front)?)));
            }
        }
        return None;
    }
    let shown = || format!("{}/{}", show(left), show(r));
    match (&x, &a) {
        _ if x == a => Some(Points(1)),
        (_, Points(1)) => Some(x),
        (Ball(n), Sphere(k)) if k + 1 == *n && (tight(r) == format!("S^({k})") || tight(r) == format!("∂{}", tight(left))) => Some(Sphere(*n)),
        (Ball(1), Points(2)) if tight(r) == format!("∂{}", tight(left)) => Some(Sphere(1)),
        (Sphere(n), Sphere(k)) if k + 1 == *n => Some(Wedge(vec![Sphere(*n); 2])),
        // k < n なら S^k は S^n の中で 1 点に縮むので、S^n ∨ S^{k+1} とホモトピー同値
        (Sphere(n), Sphere(k)) if k < n => Some(Like(shown(), Box::new(Wedge(vec![Sphere(*n), Sphere(k + 1)])))),
        (Sphere(n), Points(k)) if *n > 0 => Some(Like(shown(), Box::new(Wedge(std::iter::once(Sphere(*n)).chain(vec![Sphere(1); k - 1]).collect())))),
        _ => None,
    }
}

/// $X\cup_fD^2$・$D^n\cup_{S^{n-1}}D^n$
fn attached(left: &str, by: &str, right: &str, world: &dyn World, go: &dyn Fn(&str) -> Option<Space>) -> Option<Space> {
    let (a, b) = (go(left)?.settled(), go(right)?.settled());
    if let (Ball(n), Ball(m), Some(edge)) = (&a, &b, go(by).map(Space::settled)) {
        return (n == m && *n > 0 && edge == ball_edge(n - 1)).then_some(Sphere(*n));
    }
    let n = match (&a, &b) {
        (Sphere(1), Ball(2)) | (Ball(2), Sphere(1)) => by.parse::<i64>().ok().or_else(|| world.degree(by))?,
        _ => return None,
    };
    Some(Discs(1, vec![vec![(0, if n < 0 { -1 } else { 1 }); n.unsigned_abs() as usize]]))
}

/// 連結和
fn joined(list: Vec<Space>) -> Option<Space> {
    let list: Vec<Space> = list.into_iter().map(Space::settled).collect();
    let flat: Option<Vec<(bool, usize)>> = list.iter().map(|s| match s {
        Sphere(2) => Some((true, 0)),
        Proj(2) => Some((false, 1)),
        Surface(o, g, 0) => Some((*o, *g)),
        Product(v) if matches!(v.as_slice(), [Sphere(1), Sphere(1)]) => Some((true, 1)),
        _ => None,
    }).collect();
    if let Some(v) = flat {
        let orientable = v.iter().all(|x| x.0);
        // 向き付けできないものが混ざれば、トーラス 1 個は射影平面 2 個分
        let g = v.iter().map(|(o, g)| if *o && !orientable { 2 * g } else { *g }).sum();
        return Some(Surface(orientable, g, 0));
    }
    let dims: Vec<Option<usize>> = list.iter().map(|s| s.traits().closed_manifold()).collect();
    let n = dims[0]?;
    if n < 3 || dims.iter().any(|d| *d != Some(n)) {
        return None;
    }
    let rest: Vec<Space> = list.into_iter().filter(|s| *s != Sphere(n)).collect();
    Some(match rest.len() {
        0 => Sphere(n),
        1 => rest.into_iter().next()?,
        _ => Joined(rest),
    })
}

/// 位相の性質。分からないものは None
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Traits {
    pub compact: Option<bool>,
    /// 境界があってもよい多様体なら、次元。Some(None) は、多様体でないと分かるもの
    pub manifold: Option<Option<usize>>,
    pub edge: Option<bool>,
}

impl Traits {
    fn of(compact: bool, dim: usize, edge: bool) -> Traits {
        Traits { compact: Some(compact), manifold: Some(Some(dim)), edge: Some(edge) }
    }

    pub fn closed_manifold(&self) -> Option<usize> {
        self.manifold.flatten().filter(|_| self.compact == Some(true) && self.edge == Some(false))
    }
}

impl Space {
    /// 同相な形のうち、決めた 1 つに書き直す
    pub fn settled(self) -> Space {
        match self {
            Sphere(0) => Points(2),
            Ball(0) | Open(0) | Proj(0) | CProj(0) => Points(1),
            Proj(1) => Sphere(1),
            CProj(1) => Sphere(2),
            Surface(true, 0, 0) => Sphere(2),
            Surface(true, 0, 1) => Ball(2),
            Surface(true, 0, 2) => Product(vec![Ball(1), Sphere(1)]),
            Surface(true, 1, 0) => Product(vec![Sphere(1), Sphere(1)]),
            Surface(false, 1, 0) => Proj(2),
            Lens(1, _) => Sphere(3),
            Lens(2, _) => Proj(3),
            Lens(p, q) => {
                // L(p,q) ≅ L(p,q') は q' ≡ ±q^{±1} (mod p) のときだけ
                let inverse = (1..p).find(|r| (r * q).rem_euclid(p) == 1).unwrap_or(q);
                Lens(p, [q, p - q, inverse, p - inverse].into_iter().min().unwrap_or(q))
            }
            Minus(x, 0) => x.settled(),
            Minus(x, k) => match (x.settled(), k) {
                (Sphere(n), 1) => Open(n),
                (Sphere(1), k) => Disjoint(vec![Open(1); k]).settled(),
                (Sphere(n), 2) => Product(vec![Sphere(n - 1), Open(1)]).settled(),
                (x, k) => Minus(Box::new(x), k),
            },
            Product(v) => {
                let (mut open, mut ball, mut points, mut half, mut out) = (0, 0, 1, 0, Vec::new());
                let mut stack: Vec<Space> = v;
                while let Some(s) = stack.pop() {
                    match s.settled() {
                        Product(v) => stack.extend(v),
                        Points(k) => points *= k,
                        Open(n) => open += n,
                        Ball(n) => ball += n,
                        Half => half += 1,
                        s => out.push(s),
                    }
                }
                // [0,∞)×ℝ と [0,∞)×[0,∞) は、どちらも半平面。[0,1]×[0,∞) も
                if half > 0 {
                    out.push(Half);
                    open += half - 1 + ball;
                    ball = 0;
                }
                if open > 0 {
                    out.push(Open(open));
                }
                if ball > 0 {
                    out.push(Ball(ball));
                }
                if let Some(k) = out.iter().position(|s| matches!(s, Disjoint(_))) {
                    // 直和との積は、直和に分かれる
                    let Disjoint(parts) = out.remove(k) else { unreachable!() };
                    return Disjoint(parts.into_iter().map(|p| Product(std::iter::once(p).chain(out.iter().cloned()).chain((points != 1).then_some(Points(points))).collect())).collect()).settled();
                }
                out.sort();
                let one = match out.len() {
                    0 => return Points(points),
                    1 => out.remove(0),
                    _ => Product(out),
                };
                if points == 1 { one } else { Disjoint(vec![one; points]).settled() }
            }
            Wedge(v) => {
                let mut out = Vec::new();
                for s in v {
                    match s.settled() {
                        Wedge(v) => out.extend(v),
                        Points(1) => {}
                        s => out.push(s),
                    }
                }
                out.sort();
                match out.len() {
                    0 => Points(1),
                    1 => out.remove(0),
                    _ => Wedge(out),
                }
            }
            Disjoint(v) => {
                let (mut points, mut out) = (0, Vec::new());
                for s in v {
                    match s.settled() {
                        Disjoint(v) => v.into_iter().for_each(|s| if let Points(k) = s { points += k } else { out.push(s) }),
                        Points(k) => points += k,
                        s => out.push(s),
                    }
                }
                if points > 0 {
                    out.push(Points(points));
                }
                out.sort();
                if out.len() == 1 { out.remove(0) } else { Disjoint(out) }
            }
            Suspension(x) => match x.settled() {
                Points(1) => Ball(1),
                Points(2) => Sphere(1),
                Sphere(n) => Sphere(n + 1),
                Ball(n) => Ball(n + 1),
                x => Suspension(Box::new(x)),
            },
            Cone(x) => match x.settled() {
                Points(1) => Ball(1),
                Points(2) => Ball(1),
                Sphere(n) => Ball(n + 1),
                Ball(n) => Ball(n + 1),
                x => Cone(Box::new(x)),
            },
            Joined(mut v) => {
                v.sort();
                Joined(v)
            }
            // 円板を語 a⁰・a^{±1}・a^{±2} で貼ったもの
            Discs(1, w) if w.len() == 1 && w[0].is_empty() => Wedge(vec![Sphere(1), Sphere(2)]),
            Discs(1, w) if w.len() == 1 && w[0].len() == 1 => Ball(2),
            Discs(1, w) if w.len() == 1 && w[0].len() == 2 => Proj(2),
            Discs(1, w) if w.len() == 1 && w[0][0].1 < 0 => Discs(1, vec![w[0].iter().map(|x| (x.0, 1)).collect()]),
            s => s,
        }
    }

    /// 同相と限らない書き方（[`Like`]）が入っているか
    pub fn loose(&self) -> bool {
        match self {
            Like(..) => true,
            Minus(x, _) | Suspension(x) | Cone(x) => x.loose(),
            Product(v) | Wedge(v) | Disjoint(v) | Joined(v) => v.iter().any(Space::loose),
            _ => false,
        }
    }

    pub fn traits(&self) -> Traits {
        match self {
            Points(_) => Traits::of(true, 0, false),
            Ball(n) => Traits::of(true, *n, true),
            Open(n) => Traits::of(false, *n, false),
            Half => Traits::of(false, 1, true),
            Sphere(n) | Proj(n) => Traits::of(true, *n, false),
            CProj(n) => Traits::of(true, 2 * n, false),
            Lens(..) => Traits::of(true, 3, false),
            Surface(_, _, b) => Traits::of(true, 2, *b > 0),
            Minus(x, _) => Traits { compact: Some(false), ..x.traits() },
            Product(v) => {
                let all: Vec<Traits> = v.iter().map(Space::traits).collect();
                let dims = all.iter().map(|t| t.manifold.flatten()).try_fold(0, |a, d| Some(a + d?));
                Traits {
                    compact: all.iter().map(|t| t.compact).try_fold(true, |a, c| Some(a && c?)),
                    manifold: dims.map(Some),
                    edge: dims.and(all.iter().map(|t| t.edge).try_fold(false, |a, e| Some(a || e?))),
                }
            }
            Disjoint(v) => {
                let all: Vec<Traits> = v.iter().map(Space::traits).collect();
                let first = all[0].manifold.flatten();
                Traits {
                    compact: all.iter().map(|t| t.compact).try_fold(true, |a, c| Some(a && c?)),
                    manifold: first.filter(|_| all.iter().all(|t| t.manifold.flatten() == first)).map(Some),
                    edge: all.iter().map(|t| t.edge).try_fold(false, |a, e| Some(a || e?)),
                }
            }
            Wedge(v) => {
                let all: Vec<Traits> = v.iter().map(Space::traits).collect();
                // 縁の無い多様体（1 次元以上）を 1 点でつなぐと、その点のまわりはユークリッド空間でない
                let pinched = all.iter().filter(|t| t.edge == Some(false) && t.manifold.flatten().is_some_and(|d| d > 0)).count() > 0;
                Traits { compact: all.iter().map(|t| t.compact).try_fold(true, |a, c| Some(a && c?)), manifold: pinched.then_some(None), edge: None }
            }
            Joined(v) => v[0].traits(),
            Suspension(x) | Cone(x) => Traits { compact: x.traits().compact, ..Traits::default() },
            Discs(..) => Traits { compact: Some(true), ..Traits::default() },
            Like(..) => Traits::default(),
        }
    }

    pub fn text(&self) -> String {
        let group = |s: &Space| if matches!(s, Product(_) | Wedge(_) | Disjoint(_) | Joined(_) | Minus(..)) { format!("({})", s.text()) } else { s.text() };
        let join = |v: &[Space], by: &str| v.iter().map(group).collect::<Vec<_>>().join(by);
        match self {
            Points(1) => "1 点".into(),
            Points(k) => format!("{k} 点"),
            Ball(1) => "閉区間".into(),
            Ball(n) => format!("D{}", raised(*n)),
            Open(1) => "ℝ".into(),
            Open(n) => format!("ℝ{}", raised(*n)),
            Half => "[0, ∞)".into(),
            Sphere(n) => format!("S{}", raised(*n)),
            Proj(n) => format!("ℝP{}", raised(*n)),
            CProj(n) => format!("ℂP{}", raised(*n)),
            Lens(p, q) => format!("L({p}, {q})"),
            Surface(o, g, b) => {
                let name = match (o, g) {
                    (true, 0) => "球面".into(),
                    (true, 1) => "トーラス".into(),
                    (true, g) => format!("種数 {g} の閉曲面"),
                    (false, 1) if *b == 1 => return "メビウスの帯".into(),
                    (false, 1) => "射影平面".into(),
                    (false, 2) => "クラインの壺".into(),
                    (false, k) => format!("射影平面 {k} 個の連結和"),
                };
                if *b == 0 { name } else { format!("{name}から円板を {b} 個除いた形") }
            }
            Minus(x, k) => format!("{} から {k} 点を除いた形", x.text()),
            Product(v) if v.iter().all(|s| *s == Sphere(1)) => format!("T{}", raised(v.len())),
            Product(v) => join(v, " × "),
            Wedge(v) => join(v, " ∨ "),
            Disjoint(v) => join(v, " ⊔ "),
            Joined(v) => join(v, " # "),
            Suspension(x) => format!("Σ{}", group(x)),
            Cone(x) => format!("C{}", group(x)),
            Discs(k, w) => {
                let base = if *k == 1 { "S¹".to_string() } else { format!("S¹ {k} 個の 1 点の和") };
                match w.as_slice() {
                    [w] if *k == 1 => format!("{base} に円板を {} 回巻いて貼った形", w.len()),
                    w => format!("{base} に円板を {} 枚貼った形", w.len()),
                }
            }
            Like(t, _) => t.clone(),
        }
    }
}

/// `S^(2)/(x∼-x)` は ℝP²
fn projective(mut t: String) -> String {
    while let Some(e) = t.find("/(x∼-x)") {
        let Some(k) = t[..e].rfind("S^(").filter(|k| t[*k..e].ends_with(')') && !t[*k + 3..e - 1].contains(['(', ')'])) else { return t };
        t.replace_range(e..e + "/(x∼-x)".len(), "");
        t.replace_range(k..k + 1, "ℝP");
    }
    t
}

/// 計算エンジンの文を、説明に出す形に（`S^(2)∖⦃p,q⦄` は `S²∖{p, q}`）
pub(crate) fn show(t: &str) -> String {
    let t = tight(t).replace("{Sigma}", "Σ").replace("{pi}", "π").replace("{chi}", "χ").replace("{tilde_H}", "H̃").replace("@fracpart(", "⦃(").replace('⋕', " # ").replace("[-∞,∞]", "ℝ").replace("ℝ×ℝ×ℝ", "ℝ³").replace("ℝ×ℝ", "ℝ²").replace("/(∼)", "/∼").replace("/(∼)", "/∼");
    // ℤ×ℤ は ℤ²（ℤ/2ℤ×ℤ/6ℤ の中の字は触らない）
    let t = match split(&t, |c| c == '×').as_slice() {
        v if v.len() > 1 && v.iter().all(|f| *f == "ℤ") => format!("ℤ^({})", v.len()),
        _ => t.clone(),
    };
    let t = projective(t);
    let mut out = String::new();
    let mut rest = t.as_str();
    while let Some(c) = rest.chars().next() {
        let small = |mark: &str, f: &dyn Fn(usize) -> String| -> Option<(String, usize)> {
            let r = rest.strip_prefix(mark)?;
            let (inner, len) = match r.strip_prefix('(') {
                Some(r) => (r.split(')').next()?, r.split(')').next()?.len() + 2),
                None => (r.split(|c: char| !c.is_ascii_digit()).next()?, r.split(|c: char| !c.is_ascii_digit()).next()?.len()),
            };
            Some((f(inner.parse().ok()?), mark.len() + len))
        };
        if let Some((s, n)) = small("^", &raised).or_else(|| small("_", &lowered)) {
            out.push_str(&s);
            rest = &rest[n..];
            continue;
        }
        match c {
            '⦃' => out.push('{'),
            '⦄' => out.push('}'),
            ',' => out.push_str(", "),
            '-' => out.push('−'),
            '×' | '∨' | '⊔' | '⨿' | '∧' => out.push_str(&format!(" {c} ")),
            c => out.push(c),
        }
        rest = &rest[c.len_utf8()..];
    }
    out
}
