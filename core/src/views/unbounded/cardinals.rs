//! 濃度の行 $\lvert\mathbb N\rvert=\lvert\mathbb Q\rvert$・$\aleph_0<2^{\aleph_0}$・$\exists f:\mathbb N\to\mathbb Q$ 全単射（文書 42 の ST9）。計算は `cardinals.rs`。
//!
//! - 集合の濃度は、形から決まるものだけ: 数の集合・区間・有限個の直積・冪集合・$X^{\mathbb N}$・合併と差・番号の式の像・割り切れる整数・
//!   段で決めた集合の極限。ほかは、数直線の集合を「整数・整数でない有理数・無理数」ごとの区間に分けて（`measure::classes`）決める。
//!   決まらなければ断る。途中まで数えて「無限」とは言わない
//! - 両辺とも有限なら、前からある個数の道（$\lvert A\rvert$ が有限集合の個数）
//! - 可算の行は、番号の付け方（全単射）の図: ℤ は 0, 1, −1, 2, −2, …、ℤ² は渦巻き、ℕ² と ℚ は斜めの道

use super::{open, truth};
use crate::cardinals::{Card, Fact};
use crate::exact::num::{gcd, Int};
use crate::scene::{Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::textbook::padic::{parsed, relations};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, quoted, split};
use crate::views::{Row, Shaped};

const ALEPH: &str = "{aleph}_";
const CONTINUUM: &str = "{frak_c}";

/// 集合の文の、番号の付け方の図
#[derive(Debug, Clone, Copy, PartialEq)]
enum Path {
    Whole,
    Plane,
    Quarter,
    Fractions,
}

fn lines() -> Vec<String> {
    crate::expand::current_defs().views.lines().iter().map(|l| l.trim().to_string()).collect()
}

/// 名前の定義の行の右辺
fn defined(name: &str) -> Option<String> {
    let found = lines().iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_deref() == Some(name)).map(|(_, r)| r.trim().to_string()));
    if found.is_some() {
        crate::expand::note_used(name);
    }
    found
}

/// 集合の文の濃度。形から決まらなければ None
fn set(text: &str, depth: usize) -> Option<Card> {
    let t = bare(text);
    if depth > 12 {
        return None;
    }
    let go = |t: &str| set(t, depth + 1);
    match t {
        "ℕ" | "ℤ" | "ℚ" => return Some(Card::Beth(0)),
        "ℝ" | "ℂ" => return Some(Card::Beth(1)),
        "∅" => return Some(Card::Finite(0)),
        _ => {}
    }
    if let Some(name) = name_of(t) {
        return go(&defined(&name)?);
    }
    // 合併・差・共通部分（いちばん外）
    let ops = outside(t, |c| "∪∩∖".contains(c));
    if let Some((k, op)) = ops.last() {
        if let Some(c) = line(t) {
            return Some(c);
        }
        let (a, b) = (go(&t[..*k])?, go(&t[k + op.len_utf8()..])?);
        return match op {
            '∪' if a.infinite() || b.infinite() => a.add(b).ok(),
            // 大きい無限集合から小さい集合を除いても、濃度は変わらない
            '∖' if a.infinite() && b.below(a) == Fact::Yes => Some(a),
            _ => None,
        };
    }
    let factors = split(t, |c| c == '×');
    if factors.len() > 1 {
        return factors.iter().map(|f| go(f)).try_fold(Card::Finite(1), |a, b| a.mul(b?).ok());
    }
    // 冪集合
    if let Some(inner) = ["{cal_P}", "{scr_P}", "{frak_P}", "{wp}"].iter().find_map(|p| t.strip_prefix(p)) {
        return Card::Finite(2).pow(go(inner)?).ok();
    }
    // 可算個の直積
    if let Some((_, body)) = super::products::head(t, &lines().iter().map(String::as_str).collect::<Vec<_>>()) {
        return if body.contains("_(") { None } else { go(&body)?.pow(Card::Beth(0)).ok() };
    }
    // X^Y・X^(ℕ)・X^(3)
    if let Some((k, _)) = outside(t, |c| c == '^').last() {
        let (base, up) = (&t[..*k], bare(&t[k + 1..]));
        let low = match base.trim().parse::<u64>() {
            Ok(n) => Card::Finite(n),
            Err(_) => go(base)?,
        };
        return match up.parse::<u64>() {
            Ok(n) => low.pow(Card::Finite(n)).ok(),
            // 次元の文字 n（1 以上の整数）: 無限集合なら κⁿ = κ
            Err(_) if low.infinite() && matches!(up, "n" | "m" | "d" | "k") && !crate::expand::is_defined(up) => Some(low),
            Err(_) => low.pow(go(up)?).ok(),
        };
    }
    // 数を 1 つ添えた ℚ[√2]・ℚ(√2)・ℤ[i]: 可算個の式の値
    if t.starts_with(['ℚ', 'ℤ']) {
        let r = t[3..].trim();
        if let Some(inner) = ["@gauss(", "[", "("].iter().find_map(|h| r.strip_prefix(h)).and_then(|r| r.strip_suffix([')', ']'])) {
            if !inner.contains([',', 'ℝ', 'ℂ']) && parsed(inner).is_some_and(|e| {
                let mut vars = Vec::new();
                e.collect_vars(&mut vars);
                vars.is_empty()
            }) {
                return Some(Card::Beth(0));
            }
        }
    }
    // aℤ・b+aℤ・aℕ
    if let Some(head) = t.strip_suffix(['ℤ', 'ℕ']) {
        let k = head.rsplit('+').next().unwrap_or("").trim_matches(['(', ')', ' ', '-']);
        if k.is_empty() || k.parse::<f64>().is_ok_and(|v| v != 0.0) {
            return Some(Card::Beth(0));
        }
    }
    if let Some(inner) = braced(t) {
        if let Some((point, cond)) = inner.split_once('∣') {
            if let Some(c) = built(point.trim(), cond.trim()) {
                return Some(c);
            }
        } else if inner.contains('…') {
            // 終わりの無い列挙は、教科書の段が等差の条件に直す。残ったものは決めない
            return None;
        } else {
            return crate::views::set_of_sets::set_of(t).ok()?.count().map(|n| Card::Finite(n as u64));
        }
    }
    // 段で決めた集合の極限
    if t.starts_with("@bigcap(") {
        let s = crate::views::limits::stages(&crate::parser::parse_set(t, &crate::expand::names()).ok()?).filter(|s| !s.or)?;
        let a = crate::views::recursion::limit::system(&s.recursion)?.attractor()?;
        let (lo, hi) = a.hull()?;
        // 2 点以上なら、孤立点の無いコンパクト集合
        return Some(if lo == hi { Card::Finite(1) } else { Card::Beth(1) });
    }
    line(t)
}

/// 条件が「素数」だけの集合 $\{p\mid p\text{ は素数}\}$ か（範囲 $p\in\mathbb N,\mathbb Z$ はあってもよい）
pub(crate) fn primes(point: &str, parts: &[&str]) -> bool {
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let own = format!("isprime({point})=1");
    point.len() == 1 && parts.iter().filter(|p| tight(p) == own).count() == 1 && parts.iter().all(|p| tight(p) == own || ["ℕ", "ℤ"].iter().any(|s| tight(p) == format!("{point}∈{s}")))
}

/// 条件で書いた集合のうち、番号の式の像・割り切れる整数・素数
fn built(point: &str, cond: &str) -> Option<Card> {
    let parts: Vec<&str> = split(cond, |c| c == '∧').into_iter().map(bare).collect();
    // 素数は無限個（ユークリッド）
    if primes(point, &parts) {
        return Some(Card::Beth(0));
    }
    if crate::textbook::accumulation::countable_image(point, cond) {
        return Some(Card::Beth(0));
    }
    let (first, rest) = parts.split_first()?;
    let (v, over) = first.split_once('∈')?;
    let (v, over) = (v.trim(), bare(over));
    let whole = matches!(over, "ℕ" | "ℤ") || over.starts_with("ℤ∩[") && over.ends_with(",∞)");
    if !whole || v.chars().count() != 1 {
        return None;
    }
    if rest.is_empty() {
        // 番号の多項式・べきの像: 同じ値は有限回しか出ない
        let e = parsed(point)?;
        return growing(&e, v).then_some(Card::Beth(0));
    }
    // k ∣ an + b だけ
    let [one] = rest else { return None };
    if point != v {
        return None;
    }
    let (k, e) = match one.split_once('∣') {
        Some((k, e)) => (k.trim().parse::<i64>().ok()?, e.to_string()),
        None => {
            let inner = one.strip_prefix("mod")?.trim_start().strip_prefix('(')?.strip_suffix(")=0")?;
            let (e, k) = inner.rsplit_once(',')?;
            (k.trim().parse::<i64>().ok()?, e.to_string())
        }
    };
    let e = parsed(&e)?;
    if !(1..=10_000).contains(&k) || !integral(&e, v) {
        return None;
    }
    // 余りは n を k だけ進めると元に戻る: 1 周のどこかで割り切れれば、無限個
    let hit = (0..k).any(|n| at(&e, v, n).is_some_and(|x| x.rem_euclid(k) == 0));
    Some(if hit { Card::Beth(0) } else { Card::Finite(0) })
}

/// 整数の係数の多項式の値
fn at(e: &crate::parser::Expr, v: &str, n: i64) -> Option<i64> {
    use crate::parser::{BinOp, Expr};
    match e {
        Expr::Num(x) => Some(*x as i64),
        Expr::Var(w) if w == v => Some(n),
        Expr::Neg(a) => at(a, v, n)?.checked_neg(),
        Expr::Bin(op, a, b) => {
            let (a, b) = (at(a, v, n)?, at(b, v, n)?);
            match op {
                BinOp::Add => a.checked_add(b),
                BinOp::Sub => a.checked_sub(b),
                BinOp::Mul => a.checked_mul(b),
                BinOp::Pow => a.checked_pow(u32::try_from(b).ok()?),
                _ => None,
            }
        }
        _ => None,
    }
}

fn integral(e: &crate::parser::Expr, v: &str) -> bool {
    use crate::parser::{BinOp, Expr};
    match e {
        Expr::Num(x) => x.fract() == 0.0,
        Expr::Var(w) => w == v,
        Expr::Neg(a) => integral(a, v),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => integral(a, v) && integral(b, v),
        Expr::Bin(BinOp::Pow, a, k) => integral(a, v) && matches!(**k, Expr::Num(k) if (0.0..=8.0).contains(&k) && k.fract() == 0.0),
        _ => false,
    }
}

/// 番号 v の、定数でない 1 つの項の式 $c\,v^k$・$c\,b^v$・$c/v^k$ と、それに定数を足したもの
fn growing(e: &crate::parser::Expr, v: &str) -> bool {
    use crate::parser::{BinOp, Expr};
    let constant = |e: &Expr| {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.is_empty()
    };
    let nonzero = |e: &Expr| constant(e) && crate::belongs::exact_rational(e, &Default::default()).is_some_and(|q| q != crate::exact::num::Rat::ZERO);
    match e {
        Expr::Var(w) => w == v,
        Expr::Neg(a) => growing(a, v),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => growing(a, v) && constant(b) || constant(a) && growing(b, v),
        Expr::Bin(BinOp::Mul, a, b) => growing(a, v) && nonzero(b) || nonzero(a) && growing(b, v),
        Expr::Bin(BinOp::Div, a, b) => growing(a, v) && nonzero(b) || nonzero(a) && growing(b, v),
        Expr::Bin(BinOp::Pow, a, k) => match (&**a, &**k) {
            (Expr::Var(w), Expr::Num(k)) => w == v && *k != 0.0,
            (Expr::Num(b), Expr::Var(w)) => w == v && *b > 1.0,
            _ => false,
        },
        _ => false,
    }
}

/// 数直線の集合を、整数・整数でない有理数・無理数ごとの区間に分けて
fn line(text: &str) -> Option<Card> {
    let s = crate::parser::parse_set(text, &crate::expand::names()).ok()?;
    if crate::logic::arity(&s, &crate::expand::set_def).ok()? > 1 {
        return None;
    }
    let all = crate::line_set::Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true);
    let [whole, fractions, rest] = crate::views::measure::classes(&s, all, &crate::expand::sliders()).ok()?;
    let wide = |e: &crate::views::measure::Ends| match e {
        (Some((a, _)), Some((b, _))) => a.cmp(b) == std::cmp::Ordering::Less,
        _ => true,
    };
    if rest.iter().any(wide) {
        return Some(Card::Beth(1));
    }
    if fractions.iter().any(wide) || whole.iter().any(|e| e.0.is_none() || e.1.is_none()) {
        return Some(Card::Beth(0));
    }
    // 有限個の点
    let points = |v: &[crate::views::measure::Ends]| v.iter().map(|e| if let (Some((a, _)), Some((b, _))) = e { (b.v.floor() - a.v.ceil()) as i64 + 1 } else { 0 }).sum::<i64>();
    let single = |v: &[crate::views::measure::Ends]| v.len() as i64;
    u64::try_from(points(&whole) + single(&fractions) + single(&rest)).ok().map(Card::Finite)
}

/// 濃度の式の値（読めなければ None・計算できなければ Err）
fn value(text: &str) -> Option<Result<Card, String>> {
    let t = bare(text);
    for (sign, f) in [('+', Card::add as fn(Card, Card) -> Result<Card, String>), ('*', Card::mul)] {
        let parts = split(t, |c| c == sign);
        if parts.len() > 1 {
            let v: Vec<Result<Card, String>> = parts.iter().map(|p| value(p)).collect::<Option<_>>()?;
            return Some(v.into_iter().reduce(|a, b| f(a?, b?))?);
        }
    }
    // 続けて書いた因数
    let mut rest = t;
    let mut out: Option<Result<Card, String>> = None;
    while !rest.is_empty() {
        let (own, after): (Result<Card, String>, &str) = if let Some(r) = rest.strip_prefix(ALEPH) {
            let (k, r) = if r.starts_with('(') {
                let e = crate::views::set_of_sets::thin(r)?;
                (&r[1..e], &r[e + 1..])
            } else {
                r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len()))
            };
            (Ok(Card::aleph(k.trim().parse().ok()?)), r)
        } else if let Some(r) = rest.strip_prefix(CONTINUUM) {
            (Ok(Card::Beth(1)), r)
        } else if let Some(r) = ["abs", "{count}", "{card}", "{omicron}"].iter().find_map(|h| rest.strip_prefix(h)) {
            let r = r.trim_start();
            let (inner, after) = if r.starts_with('(') {
                let e = crate::views::set_of_sets::thin(r)?;
                (&r[1..e], &r[e + 1..])
            } else {
                let c = r.chars().next().filter(|c| "ℕℤℚℝℂ".contains(*c))?;
                r.split_at(c.len_utf8())
            };
            (set(inner, 0).ok_or_else(|| format!("{} の濃度は、形から決められません", quoted(inner.trim()))), after)
        } else if rest.starts_with('(') {
            let e = crate::views::set_of_sets::thin(rest)?;
            (value(&rest[1..e])?, &rest[e + 1..])
        } else {
            let k = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
            (Ok(Card::Finite(rest[..k].parse().ok()?)), &rest[k..])
        };
        let mut after = after.trim_start();
        let mut own = own;
        if let Some(r) = after.strip_prefix('^') {
            let r = r.trim_start();
            let e = if r.starts_with('(') { matching(r)? + 1 } else { r.chars().next()?.len_utf8() };
            let up = value(&r[..e])?;
            own = own.and_then(|a| a.pow(up?));
            after = r[e..].trim_start();
        }
        out = Some(match out {
            None => own,
            Some(a) => a.and_then(|a| a.mul(own?)),
        });
        rest = after;
    }
    out
}

/// 辺の中の、個数の式の中身
fn counted(side: &str) -> Option<&str> {
    let t = bare(side);
    let r = ["abs", "{count}", "{card}"].iter().find_map(|h| t.strip_prefix(h))?.trim();
    if r.starts_with('(') && matching(r) == Some(r.len() - 1) { Some(bare(r)) } else { (r.chars().count() == 1).then_some(r) }
}

fn path_of(text: &str) -> Option<Path> {
    let t: String = bare(text).chars().filter(|c| !c.is_whitespace()).collect();
    match t.as_str() {
        "ℤ" => Some(Path::Whole),
        "ℚ" => Some(Path::Fractions),
        "ℤ×ℤ" | "ℤ^(2)" => Some(Path::Plane),
        "ℕ×ℕ" | "ℕ^(2)" => Some(Path::Quarter),
        _ => None,
    }
}

fn numbering(p: Path) -> &'static str {
    match p {
        Path::Whole => "ℤ の番号: 0, 1, −1, 2, −2, …（1 番が 0、2k 番が k、2k+1 番が −k）",
        Path::Plane => "ℤ² の番号: 原点から渦巻きに 1 つずつ。どの点にも、いつか番号が付きます",
        Path::Quarter => "ℕ² の番号: m + n が同じ斜めの線を、小さい方から順に。(m, n) は (m+n−2)(m+n−1)/2 + n 番",
        Path::Fractions => "正の有理数の番号: 分子 + 分母の小さい斜めの線から順に、約分できるもの（○）を飛ばす。0 と負の数も、間にはさめば番号が付きます",
    }
}

/// 濃度が違うことの理由
fn strict(a: Card, b: Card) -> Option<&'static str> {
    let (a, b) = if a.below(b) == Fact::Yes { (a, b) } else { (b, a) };
    match (a, b) {
        (Card::Beth(0), Card::Beth(1)) => Some("対角線論法: 番号の付いた列のどれとも 1 か所ずつ違う元が作れるので、番号は付けきれません"),
        (Card::Beth(_), Card::Beth(_)) => Some("どの集合 X でも |X| < |𝒫(X)|（X から 𝒫(X) への写像では、{x ∣ x ∉ f(x)} に届きません）"),
        _ => None,
    }
}

/// 式の文を、説明に出す形に
fn shown(text: &str) -> String {
    let mut t = text.trim().to_string();
    while let Some(k) = t.find("abs(") {
        let open = k + "abs".len();
        let Some(end) = matching(&t[open..]).map(|e| e + open) else { break };
        let inner = t[open + 1..end].trim().to_string();
        t.replace_range(k..=end, &format!("|{inner}|"));
    }
    super::tidy(&t.replace("{aleph}_0", "ℵ₀").replace("{aleph}_", "ℵ_").replace(CONTINUUM, "𝔠").replace("{cal_P}", "𝒫").replace("{count}", "#"))
}

const READ: &str = "|A| は集合の濃度（全単射があるとき等しい）と読みました";

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if let Some(rest) = text.trim().strip_prefix("@mapexists(") {
        return maps(row, rest);
    }
    let named = text.contains(ALEPH) || text.contains(CONTINUUM);
    let sized = (text.contains("abs(") || text.contains("{count}") || text.contains("{card}")) && text.contains(['ℕ', 'ℤ', 'ℚ', 'ℝ', 'ℂ', '[', '{', '∣', '⦃']) || text.contains("abs(") && text.chars().any(char::is_uppercase);
    if !named && !sized || text.starts_with('@') || !outside(text, |c| "∧∨⇒⇔∈".contains(c)).is_empty() {
        return Ok(Shaped::No);
    }
    // 自分で決めた ℵ・𝔠（分割の端 aleph_0<…<aleph_n も）
    if row.params.keys().any(|k| k.starts_with("aleph") || k == "frak_c") || lines().iter().any(|l| l.starts_with(CONTINUUM) && l[CONTINUUM.len()..].trim_start().starts_with('=')) {
        return Ok(Shaped::No);
    }
    let (sides, rels) = relations(text).unwrap_or_else(|| (vec![text.to_string()], Vec::new()));
    let Some(values) = sides.iter().map(|s| value(s)).collect::<Option<Vec<_>>>() else { return Ok(Shaped::No) };
    // 有限だけの行は、前からある個数の道。濃度が読めないときも、ℵ・𝔠・無限の集合の無い行は渡す
    let infinite = values.iter().any(|v| v.as_ref().is_ok_and(|c| c.infinite()));
    if !named && !infinite {
        return Ok(Shaped::No);
    }
    let paths: Vec<Path> = sides.iter().filter_map(|s| counted(s)).filter_map(path_of).collect();
    if rels.is_empty() {
        let c = values.into_iter().next().ok_or("濃度の式を読めません")??;
        // 数直線・平面の集合の |A| は、前から、長さ・面積（可算無限なら ∞）の値。値は変えず、可算なら番号の図を重ねる
        let plain = !named && text.contains("abs(") && !["^(ℕ)", "{cal_P}", "{scr_P}", "{frak_P}", "{wp}", "@", "∣", "{count}", "{card}"].iter().any(|w| text.contains(w));
        let measured = !named && text.contains("abs(") && text.contains('∣') && c != Card::Beth(0);
        // #(A) の値は、数える測度（∞ も）のまま
        let counting = !named && text.split("{count}").nth(1).is_some_and(|r| r.trim_start().starts_with('('));
        // 番号の図が無い集合（ℚ ∩ [0,1]）に空の図を重ねると、前からの図が消える
        if measured || counting || plain && (c != Card::Beth(0) || paths.is_empty()) {
            return Ok(Shaped::No);
        }
        if plain {
            let mut s = Scene::new(String::new());
            s.note(format!("濃度は {}", c.text()));
            finish(row, &mut s, &paths);
            return Ok(Shaped::Over(s));
        }
        let mut s = Scene::new(format!("濃度 {} = {}", shown(&sides[0]), c.text()));
        s.note(READ);
        finish(row, &mut s, &paths);
        return Ok(Shaped::Scene(s));
    }
    // 無限集合と、ふつうの数の比べ |[0,1]| = 1 は、長さのつもりかもしれない。前からある道が、λ(A) と書くように言う
    let number = |s: &String| s.trim().chars().all(|c| c.is_ascii_digit() || c == '.');
    if !named && sides.iter().any(number) && values.iter().any(|v| v.as_ref().is_ok_and(|c| c.infinite())) {
        return Ok(Shaped::No);
    }
    let mut cards = Vec::new();
    for v in &values {
        match v {
            Ok(c) => cards.push(*c),
            Err(e) => return Ok(Shaped::Scene(open(e))),
        }
    }
    let facts: Vec<Fact> = rels
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let (a, b) = (cards[k], cards[k + 1]);
            let not = |f: Fact| match f {
                Fact::Yes => Fact::No,
                Fact::No => Fact::Yes,
                f => f,
            };
            match *r {
                "=" => a.equals(b),
                "≠" => not(a.equals(b)),
                "<" => a.below(b),
                ">" => b.below(a),
                "<=" => a.at_most(b),
                _ => b.at_most(a),
            }
        })
        .collect();
    let mut s = if facts.contains(&Fact::No) {
        truth(false, "")
    } else if facts.contains(&Fact::Independent) {
        let mut s = open("この公理からは決まりません");
        s.note("連続体仮説 ℵ₁ = 2^ℵ₀ と、それに似た等号・不等号は、選択公理つきの集合論（ZFC）からは真とも偽とも示せないことが分かっています");
        s
    } else {
        truth(true, "")
    };
    let told: Vec<String> = cards.iter().enumerate().map(|(k, c)| if cards.len() == 2 { format!("{}は {}", ["左", "右"][k], c.text()) } else { c.text() }).collect();
    s.note(told.join("、"));
    if let Some(why) = cards.windows(2).find_map(|w| if w[0].equals(w[1]) == Fact::No && w[0].infinite() && w[1].infinite() { strict(w[0], w[1]) } else { None }) {
        s.note(why);
    } else if cards.windows(2).all(|w| w[0] == Card::Beth(1) && w[1] == Card::Beth(1)) {
        s.note("どちらも、{0,1}^ℕ（0 と 1 の列の全体）と 1 対 1 に対応させられます（開いた区間と ℝ は tan、列の列は桁を交互に並べる）");
    }
    s.note(READ);
    finish(row, &mut s, &paths);
    Ok(Shaped::Scene(s))
}

/// `@mapexists(種類;A;B)`: 全単射・単射・全射があるか
fn maps(row: &Row, rest: &str) -> Result<Shaped, String> {
    let rest = rest.trim().strip_suffix(')').ok_or("括弧が閉じていません")?;
    let [kind, a, b] = split(rest, |c| c == ';')[..] else { return Err("写像の書き方が読めません".into()) };
    let (Some(x), Some(y)) = (set(a, 0), set(b, 0)) else {
        return Ok(Shaped::Scene(open("集合の濃度が、形から決められません")));
    };
    let empty = |c: Card| c == Card::Finite(0);
    let (fact, what) = match kind {
        "bijective" => (x.equals(y), "全単射"),
        "injective" => (x.at_most(y), "単射"),
        "surjective" => (if empty(y) { if empty(x) { Fact::Yes } else { Fact::No } } else { y.at_most(x) }, "全射"),
        _ => (if empty(y) && !empty(x) { Fact::No } else { Fact::Yes }, "写像"),
    };
    let mut s = match fact {
        Fact::Yes => truth(true, &format!("{what} {} → {} があります", quoted(a), quoted(b))),
        Fact::No => truth(false, &format!("{what} {} → {} はありません", quoted(a), quoted(b))),
        Fact::Independent => open("この公理からは決まりません"),
    };
    s.note(format!("|{}| は {}、|{}| は {}", quoted(a), x.text(), quoted(b), y.text()));
    if fact == Fact::No && x.infinite() && y.infinite() {
        s.notes.extend(strict(x, y).map(String::from));
    }
    if what == "写像" {
        s.note("写像があるだけなら、終域が空でなければいつも成り立ちます。同じ大きさかを言うのは全単射です（行の後ろに「全単射」と書いてください）");
    }
    let paths: Vec<Path> = [a, b].iter().filter_map(|t| path_of(t)).collect();
    finish(row, &mut s, if fact == Fact::Yes { &paths } else { &[] });
    Ok(Shaped::Scene(s))
}

fn finish(row: &Row, s: &mut Scene, paths: &[Path]) {
    let Some(p) = paths.first() else { return };
    s.note(numbering(*p));
    if row.draw {
        picture(row, s, *p);
    }
}

/// 番号の順の点（格子の座標と、番号を付けない点か）
fn walk(p: Path, n: usize) -> Vec<([i64; 2], bool)> {
    let mut out = Vec::new();
    let mut count = 0;
    match p {
        Path::Whole => {
            for k in 0..n as i64 {
                out.push(([if k % 2 == 1 { (k + 1) / 2 } else { -k / 2 }, 0], false));
            }
        }
        Path::Plane => {
            let (mut at, mut d) = ([0i64, 0], [1i64, 0]);
            let (mut leg, mut left, mut turns) = (1, 1, 0);
            for _ in 0..n {
                out.push((at, false));
                at = [at[0] + d[0], at[1] + d[1]];
                left -= 1;
                if left == 0 {
                    d = [-d[1], d[0]];
                    turns += 1;
                    leg += i64::from(turns % 2 == 0);
                    left = leg;
                }
            }
        }
        Path::Quarter | Path::Fractions => {
            'all: for sum in 2.. {
                for k in 1..sum {
                    let at = [sum - k, k];
                    let skip = p == Path::Fractions && gcd(&Int::from(at[0]), &Int::from(at[1])) != Int::ONE;
                    out.push((at, skip));
                    count += usize::from(!skip);
                    if count == n {
                        break 'all;
                    }
                }
            }
        }
    }
    out
}

fn picture(row: &Row, s: &mut Scene, p: Path) {
    let n = row.settings.number("ubcount", 25.0).round().clamp(2.0, 400.0) as usize;
    let put = |x: f64, y: f64| -> P3 { if row.flat { row.place(&[x, y, 0.0]) } else { row.place(&[x, 0.0, y]) } };
    let steps = walk(p, n);
    let px = crate::views::numbers::pixel(row);
    let at = |q: &[i64; 2]| put(q[0] as f64, q[1] as f64);
    let taken: Vec<&[i64; 2]> = steps.iter().filter(|s| !s.1).map(|s| &s.0).collect();
    // 道
    let mut road: Vec<P3> = Vec::new();
    let mut ends = vec![0usize];
    if p == Path::Whole {
        // 数直線の上は、上と下の半円で行き来する
        for (k, w) in taken.windows(2).enumerate() {
            let (a, b) = (w[0][0] as f64, w[1][0] as f64);
            let (c, r) = ((a + b) / 2.0, (b - a) / 2.0);
            let up = if k % 2 == 0 { 1.0 } else { -1.0 };
            road.extend((0..=24).map(|j| f64::from(j) * std::f64::consts::PI / 24.0).map(|t| put(c - r * t.cos(), up * r.abs() * 0.45 * t.sin())));
            road.push(BREAK);
            ends.push(road.len());
        }
    } else {
        for w in taken.windows(2) {
            road.extend([at(w[0]), at(w[1]), BREAK]);
            ends.push(road.len());
        }
    }
    let line = s.line(Layer::new(Role::Aux, &road));
    let dots: Vec<P3> = taken.iter().map(|q| at(q)).collect();
    let layer = s.point(Layer::new(Role::Closed, &dots));
    let skipped: Vec<P3> = steps.iter().filter(|s| s.1).map(|s| at(&s.0)).collect();
    if !skipped.is_empty() {
        s.point(Layer::new(Role::Open, &skipped).named("約分できる（飛ばす）"));
    }
    let named = |q: &[i64; 2]| match p {
        Path::Whole => q[0].to_string().replace('-', "−"),
        Path::Fractions => format!("{}/{}", q[0], q[1]),
        _ => format!("({}, {})", q[0], q[1]).replace('-', "−"),
    };
    // 番号は、点の間が字より広いときだけ
    if 1.0 / px > 34.0 {
        for (k, q) in taken.iter().enumerate() {
            let o = at(q);
            let shift = put(9.0 * px, 7.0 * px);
            let zero = put(0.0, 0.0);
            let dy = if p == Path::Whole { [0.0, 0.0, 0.0] } else { [0.0; 3] };
            s.labels.push(Label { at: [o[0] + shift[0] - zero[0] + dy[0], o[1] + shift[1] - zero[1], o[2] + shift[2] - zero[2]], text: (k + 1).to_string(), role: Role::Main });
        }
    }
    let count = taken.len();
    let tracks = vec![
        Track { target: Target::Lines(line), part: Part::Shown, data: (0..count).flat_map(|k| [0.0, ends[k] as f64]).collect() },
        Track { target: Target::Points(layer), part: Part::Shown, data: (0..count).flat_map(|k| [0.0, (k + 1) as f64]).collect() },
    ];
    let texts = taken.iter().enumerate().map(|(k, q)| format!("{} 番: {}", k + 1, named(q))).collect();
    s.frames = Some(Frames { name: "番号".into(), times: (1..=count).map(|k| k as f64).collect(), at: count - 1, tracks, texts });
    s.note(format!("図は {count} 番まで。番号は限りなく続きます（▶ で 1 つずつ）"));
}
