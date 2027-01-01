//! 行の答え（文書 40 の D9）: 値の文・等式と所属の真偽・∀ で決めた数の集合。
//!
//! 等式は、次数と番号ごとの係数の差に直して、すべて 0 かを見る。文字（スライダー・決めていない定数）が残れば、0 になる条件を答える。
//! 式のままの塊（$\sin t$ など）が残る差は、ここでは決めずに [`Shown::judge`] に渡し、描く所が厳密値の道で決める

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use fieldnum::canonical::Ring;
use fieldnum::exterior::tensor::Flaw;

use super::read::{Env, Multilinear, Reader};
use super::say::{below, space, Sign, Style};
use super::value::{say, Elem, Field, Got, Grade, Halt, How, Kind, Map, Space, Ten, Value};
use super::scalar::C;
use super::{Part, Shown};
use crate::exact::canonical::real_roots;
use crate::exact::num::{self, Rat};
use crate::exact::poly::Poly;
use crate::expand::{pretty_name, screen_name};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 0 になるはずの係数: 見せる名前（「e₁∧e₂ の係数」）と差
pub(super) type Gap = (String, C);

/// 文 1 つ（等式・所属）を、0 になるはずの係数の並びに
pub(super) enum Claim {
    Gaps(Vec<Gap>),
    /// 型・次元で決まる答え（真か偽か・理由）
    Fixed(bool, String),
}

/// 交代でない理由の文
pub(super) fn flaw(r: &Reader, name: &str, f: &Multilinear) -> Option<String> {
    let (table, found) = f.parts.values().find_map(|t| fieldnum::exterior::tensor::flaw(&r.s.ring, t).map(|x| (t, x)))?;
    let n = pretty_name(name);
    let call = |w: &[usize]| format!("{n}({})", w.iter().map(|k| format!("e{}", below(k + 1))).collect::<Vec<_>>().join(", "));
    let at = |w: &Vec<usize>| table.terms.get(w).map_or("0".into(), |c| Style::Plain.coef(&r.s, c));
    Some(match found {
        Flaw::Same { word, .. } => format!("{n} は交代ではありません（同じベクトルを入れても 0 になりません: {} = {}）。∧ からの線型写像は決まりません", call(&word), at(&word)),
        Flaw::Swap { at: (i, j), word } => {
            let mut other = word.clone();
            other.swap(i, j);
            format!("{n} は交代ではありません（入れ替えても符号だけの違いになりません: {} = {}、{} = {}）。∧ からの線型写像は決まりません", call(&word), at(&word), call(&other), at(&other))
        }
    })
}

fn shape(e: &Elem) -> String {
    match e.x.degree() {
        Some(None) => "0".into(),
        Some(Some(0)) => "数".into(),
        Some(Some(1)) => "ベクトル".into(),
        Some(Some(k)) => format!("{k} 次の元"),
        None => "次数の混じった元".into(),
    }
}

/// 差の係数の並び
fn gaps(r: &Reader, a: &Value, b: &Value) -> Got<Claim> {
    let named = |key: &[usize], tensor: bool| if key.is_empty() { "数の部分".into() } else { format!("{} の係数", Style::Plain.basis(key, tensor)) };
    let zero = |v: &Value| matches!(v, Value::Num(c) if r.s.ring.is_zero(c));
    // 0 は、どの型の 0 とも比べられる
    let words = |t: &Ten| Claim::Gaps(t.x.terms.iter().map(|(k, c)| (named(k, true), c.clone())).collect());
    let whole = |m: &Map| -> Got<Claim> {
        let Some(t) = m.table(&r.s)? else {
            let How::Scalar(c) = &m.how else { return Err(Halt::Not) };
            return Ok(Claim::Gaps(vec![("倍率".into(), c.clone())]));
        };
        Ok(Claim::Gaps(t.rows.iter().enumerate().flat_map(|(i, row)| row.iter().enumerate().map(move |(j, c)| (format!("行列の {} 行 {} 列", i + 1, j + 1), c.clone()))).collect()))
    };
    match (a, b) {
        (Value::Space(Space { kind: Kind::Clifford(Some(a)), n, field, .. }), Value::Space(Space { kind: Kind::Clifford(Some(b)), n: m, field: k, .. })) if n == m && field == k => {
            Ok(Claim::Gaps(a.rows.iter().flatten().zip(b.rows.iter().flatten()).map(|(x, y)| ("計量の成分".into(), r.s.ring.sub(x, y))).collect()))
        }
        (Value::Space(p), Value::Space(q)) => {
            // 次数の並び。Λ¹V は V と、V^{⊗1} も V と同じ
            let degrees = |s: &super::value::Space| -> Option<Vec<usize>> {
                match s.kind {
                    Kind::Base | Kind::Tensors(1) => Some(vec![1]),
                    Kind::Power(k) => Some(vec![k]),
                    Kind::Whole => Some((0..=s.n).collect()),
                    Kind::Graded(lo, hi) => Some((lo..=hi.min(s.n)).collect()),
                    _ => None,
                }
            };
            let texts = format!("左は {}、右は {}", space(p, Style::Plain), space(q, Style::Plain));
            let parts = match (degrees(p), degrees(q)) {
                (Some(a), Some(b)) => a.into_iter().filter(|k| *k <= p.n).eq(b.into_iter().filter(|k| *k <= q.n)),
                _ => p.kind == q.kind,
            };
            if p.field == q.field && p.n == q.n && p.dual == q.dual && parts {
                return Ok(Claim::Fixed(true, texts));
            }
            let sizes = (p.dimension()?, q.dimension()?);
            let more = match sizes {
                _ if p.field == q.field && p.n == q.n && p.dual != q.dual => "。V と双対 V* は、次元が同じでも別の空間です".to_string(),
                (Some(m), Some(n)) if p.field == q.field && m == n => format!("。次元は同じ {m} ですが、別の空間です（同型 ≅ なら成り立ちます）"),
                (Some(m), Some(n)) => format!("（次元は {m} と {n}）"),
                _ => String::new(),
            };
            Ok(Claim::Fixed(false, format!("{texts}{more}")))
        }
        (Value::Space(_) | Value::General(_), Value::Space(_) | Value::General(_)) => {
            let general = |v: &Value| match v {
                Value::General(g) => Some(g.clone()),
                Value::Space(s) => super::general::General::of(&r.s, s),
                _ => None,
            };
            let (Some(p), Some(q)) = (general(a), general(b)) else { return say("次元が文字の空間と、この空間は比べられません") };
            let texts = format!("左は {}、右は {}", p.text(&r.s, Style::Plain), q.text(&r.s, Style::Plain));
            Ok(match p.differs(&r.s, &q) {
                None => Claim::Fixed(true, texts),
                Some(why) => Claim::Fixed(false, format!("{texts}。{why}")),
            })
        }
        (Value::Space(_) | Value::General(_) | Value::Ideal(_), _) | (_, Value::Space(_) | Value::General(_) | Value::Ideal(_)) => say(format!("{}と{}は比べられません", a.what(), b.what())),
        (Value::Map(m), Value::Map(n)) => whole(&m.plus(&r.s, n, true)?),
        (Value::Map(m), o) | (o, Value::Map(m)) if zero(o) => whole(m),
        // 成分 1 つの行列 Λ²A Λ²B と数 det(AB)。文字の無いものは、数の行列の道が答える
        (Value::Map(m), Value::Num(c)) | (Value::Num(c), Value::Map(m)) if m.grade != Grade::K(1) => match m.table(&r.s)? {
            Some(t) if t.cols == 1 && t.rows.len() == 1 && (r.s.rational(c).is_none() || r.s.rational(&t.rows[0][0]).is_none()) => Ok(Claim::Gaps(vec![("成分".into(), r.s.ring.sub(&t.rows[0][0], c))])),
            _ => say(format!("{}と{}は比べられません", a.what(), b.what())),
        },
        (Value::Map(_), _) | (_, Value::Map(_)) => say(format!("{}と{}は比べられません", a.what(), b.what())),
        (Value::Class(_), _) | (_, Value::Class(_)) => match a.plus(&r.s, b, true) {
            Ok(Value::Class(t)) => Ok(words(&t)),
            _ => say(format!("{}と{}は比べられません（類どうしを比べてください）", a.what(), b.what())),
        },
        (Value::Ten(t), o) | (o, Value::Ten(t)) if zero(o) => Ok(words(t)),
        (Value::Ten(_), Value::Elem(e)) | (Value::Elem(e), Value::Ten(_)) if !e.is_degree(1) => say("テンソル ⊗ と外積 ∧ の元は、別の空間の元なので比べられません（類 [u⊗v] なら ∧ と比べられます）"),
        (Value::Ten(_), _) | (_, Value::Ten(_)) => match a.plus(&r.s, b, true)? {
            Value::Ten(t) => Ok(words(&t)),
            _ => Err(Halt::Not),
        },
        _ => {
            let (Some(p), Some(q)) = (a.element(&r.s), b.element(&r.s)) else { return Err(Halt::Not) };
            p.join(&q)?;
            let dual = p.side(&q)?;
            let (x, sign) = r.terms(&Elem { dim: p.dim.or(q.dim), x: p.x.sub(&r.s.ring, &q.x), dual });
            // 次数が違い、どちらも 0 でないと分かっているとき
            if let (Some(Some(m)), Some(Some(n))) = (p.x.degree(), q.x.degree()) {
                let sure = |e: &Elem| e.x.terms.values().any(|c| matches!(r.s.rational(c), Some(q) if !q.is_zero()));
                if m != n && (sure(&p) || sure(&q)) {
                    return Ok(Claim::Fixed(false, format!("左は {}（{}）、右は {}（{}）", r.plain(&p), shape(&p), r.plain(&q), shape(&q))));
                }
            }
            Ok(Claim::Gaps(x.terms.iter().map(|(k, c)| (if k.is_empty() { "数の部分".into() } else { format!("{} の係数", Style::Plain.basis(k, sign)) }, c.clone())).collect()))
        }
    }
}

/// 元が空間に入るか
fn member(r: &Reader, x: &Value, v: &Value) -> Got<Claim> {
    if let Value::General(g) = v {
        let missing = r.s.named(&[&g.n]).into_iter().find(|n| !r.sheet.params.contains_key(n));
        return say(format!("{} の値を決めてください（空間の次元に使っています）", screen_name(&missing.unwrap_or("次数".into()))));
    }
    let Value::Space(v) = v else { return Err(Halt::Not) };
    let name = space(v, Style::Plain);
    let zero = matches!(x, Value::Num(c) if r.s.ring.is_zero(c));
    let small = |dim: Option<usize>, top: Option<usize>| -> Option<String> {
        if let Some(n) = dim.filter(|n| *n != v.n) {
            return Some(format!("{n} 次元の空間の元なので、{name} の元ではありません"));
        }
        top.filter(|k| *k >= v.n).map(|k| format!("e{} は {} 次元の空間にありません", below(k + 1), v.n))
    };
    let rest = |terms: Vec<(Vec<usize>, C)>, tensor: bool, keep: &dyn Fn(usize) -> bool| -> Claim {
        Claim::Gaps(terms.into_iter().filter(|(k, _)| !keep(k.len())).map(|(k, c)| (if k.is_empty() { "数の部分".into() } else { format!("{} の係数", Style::Plain.basis(&k, tensor)) }, c)).collect())
    };
    // ℚ の空間に、文字や √2 の係数があると、ここでは決まらない
    let rational = |e: &Elem| v.field != Field::Q || e.x.terms.values().all(|c| r.s.rational(c).is_some());
    match (x, &v.kind) {
        (Value::Num(_), Kind::Clifford(_)) => Ok(Claim::Fixed(true, format!("数は {name} の元です"))),
        (Value::Elem(e), Kind::Clifford(_)) if !e.dual => Ok(match small(e.dim, e.top()) {
            Some(why) => Claim::Fixed(false, why),
            None => Claim::Fixed(true, format!("{} は {name} の元です", r.plain(e))),
        }),
        _ if zero => Ok(Claim::Fixed(true, format!("0 は {name} の元です"))),
        (Value::Elem(e), Kind::Base | Kind::Power(_) | Kind::Whole | Kind::Graded(..)) if e.dual && !v.dual && !e.x.terms.keys().all(Vec::is_empty) => Ok(Claim::Fixed(false, format!("双対の側の元なので、{name} の元ではありません"))),
        (Value::Num(_) | Value::Elem(_) | Value::Ten(_), _) if v.dual && !matches!(x, Value::Elem(e) if e.dual) => Ok(Claim::Fixed(false, format!("ベクトルの側の元なので、双対の側の {name} の元ではありません"))),
        (Value::Num(_) | Value::Elem(_), Kind::Base | Kind::Power(_) | Kind::Whole | Kind::Graded(..)) => {
            let Some(e) = x.element(&r.s) else { return Err(Halt::Not) };
            if let Some(why) = small(e.dim, e.top()) {
                return Ok(Claim::Fixed(false, why));
            }
            if !rational(&e) {
                return say("係数の文字が有理数かどうかは、ここでは決められません");
            }
            let terms: Vec<_> = e.x.terms.into_iter().collect();
            Ok(match v.kind {
                Kind::Base => rest(terms, false, &|k| k == 1),
                Kind::Power(d) => rest(terms, false, &|k| k == d),
                Kind::Graded(lo, hi) => rest(terms, false, &|k| (lo..=hi).contains(&k)),
                _ => Claim::Gaps(Vec::new()),
            })
        }
        (Value::Ten(_) | Value::Elem(_) | Value::Num(_), Kind::Tensors(_) | Kind::Free) => {
            let Some(t) = Ten::of(x, &r.s) else { return Ok(Claim::Fixed(false, format!("外積代数の元は、テンソルの空間 {name} の元ではありません"))) };
            if let Some(why) = small(t.dim, t.top()) {
                return Ok(Claim::Fixed(false, why));
            }
            let terms: Vec<_> = t.x.terms.into_iter().collect();
            Ok(match v.kind {
                Kind::Tensors(d) => rest(terms, true, &|k| k == d),
                _ => Claim::Gaps(Vec::new()),
            })
        }
        (Value::Ten(_), _) => Ok(Claim::Fixed(false, format!("テンソル ⊗ は、{name} の元ではありません（類 [u⊗v] が外積の元です）"))),
        (Value::Class(_), Kind::Divided) => Ok(Claim::Fixed(true, format!("{name} の類です"))),
        (Value::Map(_), _) => say("写像は、空間の元ではありません"),
        _ => say(format!("{}が {name} に入るかは、比べられません", x.what())),
    }
}

/// 頭の ∀ を環境に入れて、中身の始まりを返す
pub(super) fn quantified(r: &Reader, t: &Scan, mut a: usize, b: usize, env: &mut Env, names: &mut Vec<String>) -> Got<usize> {
    while t.tok(a) == Some(&Tok::Op("forall".into())) {
        let close = t.close(a + 1).filter(|e| *e < b).ok_or(Halt::Not)?;
        let Some(Tok::Var(v)) = t.tok(a + 2) else { return Err(Halt::Not) };
        let v = v.clone();
        let x = if let Some(m) = r.any_matrix(&v, t, a + 3, close)? {
            r.sure.set(true);
            Value::Map(m)
        } else if t.tok(a + 3) == Some(&Tok::Sym('∈')) {
            match r.range(t, a + 4, close, env)? {
                Value::Space(s) => generic(r, &v, &s)?,
                Value::Num(c) if close == a + 5 && matches!(t.tok(a + 4), Some(Tok::Var(n)) if n.chars().count() == 1) && (a..b).any(|k| t.tok(k) == Some(&Tok::Sym('∧'))) && !(a..b).any(|k| matches!(t.tok(k), Some(Tok::Sym('⇔' | '⇒' | '→')))) && r.s.named(&[&c]).iter().any(|n| !r.sheet.params.contains_key(n)) => {
                    r.sure.set(true);
                    let n = Style::Plain.coef(&r.s, &c);
                    return say(format!("{n} が決まっていません。ベクトルの空間なら {n}=ℝ^3 のように決めてください"));
                }
                _ => return Err(Halt::Not),
            }
        } else if close == a + 3 {
            Value::Num(r.s.letter(super::scalar::Letter::Moving(v.clone())))
        } else {
            return Err(Halt::Not);
        };
        names.push(screen_name(&v));
        env.insert(v, x);
        a = close + 1;
        if t.tok(a) == Some(&Tok::Comma) {
            a += 1;
        }
    }
    Ok(a)
}

/// 空間の全部を動く元（係数を、動く文字にする）
pub(super) fn generic(r: &Reader, name: &str, s: &super::value::Space) -> Got<Value> {
    let k = match s.kind {
        // 数
        Kind::Base if s.n == 1 && !s.dual => return Ok(Value::Num(r.s.letter(super::scalar::Letter::Moving(name.into())))),
        Kind::Base => 1,
        Kind::Power(k) => k,
        _ => return say("∀ で動かせるのは、V の元と Λ^k V の元です"),
    };
    let keys = fieldnum::exterior::keys(s.n, k, 512).ok_or(Halt::Big)?;
    let mut x = fieldnum::exterior::Ext::zero();
    for key in keys {
        let at = key.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join("");
        x.put(&r.s.ring, key, r.s.letter(super::scalar::Letter::Moving(format!("{name}_{at}"))));
    }
    Ok(Value::Elem(Elem { dim: Some(s.n), x, dual: s.dual }))
}

/// 文 1 つ（字句 a..b）。∀ の文字は環境に入れる
pub(super) fn claim(r: &Reader, t: &Scan, a: usize, b: usize, env: &Env, names: &mut Vec<String>) -> Got<Vec<Claim>> {
    let mut env = env.clone();
    let a = quantified(r, t, a, b, &mut env, names)?;
    // 関係の位置
    let mut depth = 0i32;
    let mut marks = Vec::new();
    for k in a..b {
        match t.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
            Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠' | '∈' | '∉' | '≅')) if depth == 0 => marks.push(k),
            Some(Tok::Rel(_) | Tok::Comma | Tok::Sym('∨' | '⇒' | '⇔' | '¬' | '∣')) if depth == 0 => return Err(Halt::Not),
            _ => {}
        }
    }
    if marks.is_empty() {
        return Err(Halt::Not);
    }
    if let Some(p) = conjunction(r, t, a, b, &marks, &env) {
        // 外積も基底も無ければ、ふつうの文（i は虚数単位）。論理の道で
        if !r.basis.get() && !(a..b).any(|k| k != p && t.tok(k) == Some(&Tok::Sym('∧'))) {
            return Err(Halt::Not);
        }
        let mut out = claim(r, t, a, p, &env, names)?;
        out.extend(claim(r, t, p + 1, b, &env, names)?);
        return Ok(out);
    }
    let mut out = Vec::new();
    let mut from = a;
    let mut left = r.range(t, from, marks[0], &env)?;
    for (i, &k) in marks.iter().enumerate() {
        from = k + 1;
        let right = r.range(t, from, marks.get(i + 1).copied().unwrap_or(b), &env)?;
        let flip = |c: Claim, r: &Reader| -> Got<Claim> {
            match c {
                Claim::Fixed(v, why) => Ok(Claim::Fixed(!v, why)),
                // ≠ は、文字が無いときだけ
                Claim::Gaps(g) if g.iter().all(|x| r.s.rational(&x.1).is_some()) => {
                    let hit = g.into_iter().find(|x| !r.s.ring.is_zero(&x.1));
                    Ok(match hit {
                        Some((at, c)) => Claim::Fixed(true, format!("{at}の差が {}", Style::Plain.coef(&r.s, &c))),
                        None => Claim::Fixed(false, "差が 0 です".into()),
                    })
                }
                Claim::Gaps(_) => say("≠・∉ の文は、文字の無い式で使えます（= の文にすると、成り立つ条件を答えます）"),
            }
        };
        out.push(match t.tok(k) {
            Some(Tok::Rel(_)) => {
                r.sides.replace(Some((left.clone(), right.clone())));
                gaps(r, &left, &right)?
            }
            Some(Tok::Sym('≠')) => flip(gaps(r, &left, &right)?, r)?,
            Some(Tok::Sym('∈')) => member(r, &left, &right)?,
            Some(Tok::Sym('∉')) => flip(member(r, &left, &right)?, r)?,
            _ => match (&left, &right) {
                (Value::Space(p), Value::Space(q)) => match (p.dimension()?, q.dimension()?) {
                    (Some(m), Some(n)) if p.field == q.field => Claim::Fixed(m == n, format!("次元は {m} と {n}（同じ体の上の有限次元の空間は、次元が同じときだけ同型）")),
                    _ => return say("同型かは、同じ体の上の有限次元の空間どうしで答えます"),
                },
                _ => return Err(Halt::Not),
            },
        });
        left = right;
    }
    Ok(out)
}

/// 2 つの関係にはさまれた式 $\mathbf u=\mathbf v\land\mathbf w=0$ の ∧ が、外積でなく「かつ」なら、その位置。
/// 外積と読むと 0 や数との積になるか、左の辺と次数が合わないのに、切った左側なら合うとき
fn conjunction(r: &Reader, t: &Scan, a: usize, b: usize, marks: &[usize], env: &Env) -> Option<usize> {
    let read = |x: usize, y: usize| r.range(t, x, y, env).ok();
    let degree = |v: &Value| v.element(&r.s).and_then(|e| e.x.degree()).flatten();
    let nothing = |v: &Value| v.element(&r.s).is_some_and(|e| e.x.terms.values().all(|c| r.s.ring.is_zero(c)));
    for (i, w) in marks.windows(2).enumerate() {
        let (from, to) = (w[0] + 1, w[1]);
        let cuts: Vec<usize> = (from..to).filter(|k| t.tok(*k) == Some(&Tok::Sym('∧')) && t.around(*k).iter().all(|o| *o < a)).collect();
        if cuts.is_empty() {
            continue;
        }
        let left = read(if i == 0 { a } else { marks[i - 1] + 1 }, w[0]);
        let whole = read(from, to);
        for p in cuts {
            let (Some(x), Some(y)) = (read(from, p), read(p + 1, to)) else { continue };
            let numbers = degree(&x) == Some(0) && degree(&y) == Some(0);
            let next = read(to + 1, marks.get(i + 2).copied().unwrap_or(b)).and_then(|v| degree(&v));
            let fits = |v: Option<&Value>| match (left.as_ref().and_then(&degree), v.and_then(&degree)) {
                (Some(m), Some(n)) => m == n,
                _ => true,
            };
            let apart = !fits(whole.as_ref()) && fits(Some(&x)) || next.is_some_and(|n| whole.as_ref().and_then(&degree).is_some_and(|w| w != n) && degree(&y) == Some(n));
            if nothing(&x) || nothing(&y) || numbers || degree(&x) == Some(0) && left.as_ref().and_then(&degree) == Some(0) || apart {
                return Some(p);
            }
        }
    }
    None
}

/// 文字の条件「t = 0 のとき」と、文字のとる値で決まる答え
enum Condition {
    Always,
    Never(String),
    When(String),
}

/// 1 文字の式を、多項式に
fn univariate(c: &C) -> Option<(u32, Poly)> {
    let letters = c.letters();
    let [v] = letters.into_iter().collect::<Vec<_>>()[..] else { return None };
    let top = c.terms.keys().flatten().map(|x| x.1).max()? as usize;
    let mut out = vec![Rat::ZERO; top + 1];
    c.terms.iter().for_each(|(m, q)| out[m.first().map_or(0, |x| x.1 as usize)] = q.clone());
    Some((v, Poly(out)))
}

/// 整数の係数・1 番目の項が正の形にして、同じ条件を 1 つに
fn tidy(r: &Reader, c: &C) -> C {
    if r.field.p().is_some() {
        return c.clone();
    }
    let below = c.terms.values().fold(num::Int::ONE, |l, q| num::lcm(&l, &q.denominator().clone().into()));
    let above = c.terms.values().fold(num::Int::ZERO, |g, q| num::gcd(&g, &(q.clone() * Rat::from(below.clone())).numerator().clone()));
    // 見せるときの 1 番目の項（次数の高い項）の符号
    let first = c.terms.iter().max_by_key(|(m, _)| (m.iter().map(|x| x.1).sum::<u32>(), std::cmp::Reverse((*m).clone()))).map_or(1, |(_, q)| num::sign(q));
    let by = Rat::from_parts(below * num::Int::from(first), num::Nat::ONE) / Rat::from(if above.is_zero() { num::Int::ONE } else { above });
    r.s.ring.mul(&r.s.ring.number(by), c)
}

/// すべて 0 になる条件
fn condition(r: &Reader, items: &[C]) -> Condition {
    if items.iter().any(|c| r.s.rational(c).is_some_and(|q| !q.is_zero())) {
        return Condition::Never(String::new());
    }
    let mut list: Vec<C> = Vec::new();
    for c in items.iter().filter(|c| !r.s.ring.is_zero(c)) {
        let c = tidy(r, c);
        if !list.contains(&c) {
            list.push(c);
        }
    }
    if list.is_empty() {
        return Condition::Always;
    }
    let refs: Vec<&C> = list.iter().collect();
    let names = r.s.named(&refs);
    let shown = names.iter().map(|n| screen_name(n)).collect::<Vec<_>>();
    if let Some(p) = r.field.p() {
        // 𝔽_p の文字は、全部の値を試せる
        let ids: Vec<u32> = { let mut v: Vec<u32> = list.iter().flat_map(|c| c.letters()).collect(); v.sort_unstable(); v.dedup(); v };
        let count = (p as usize).checked_pow(ids.len() as u32).filter(|c| *c <= 4096);
        if let Some(values) = count.and_then(|_| fieldnum::exterior::tensor::words(p as usize, ids.len(), 4096)) {
            let good: Vec<String> = values
                .into_iter()
                .filter(|w| list.iter().all(|c| r.s.ring.is_zero(&ids.iter().zip(w).fold(c.clone(), |c, (v, x)| r.s.ring.replace(&c, *v, &r.s.int(*x as i64))))))
                .map(|w| if w.len() == 1 { w[0].to_string() } else { format!("({})", w.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")) })
                .collect();
            let head = if shown.len() == 1 { shown[0].clone() } else { format!("({})", shown.join(", ")) };
            return match good.len() {
                0 => Condition::Never(format!("{head} が 𝔽{} のどの元でも", below(p as usize))),
                n if n <= 8 => Condition::When(format!("{head} = {} のとき", good.join("・"))),
                _ => Condition::When(list.iter().map(|c| format!("{} = 0", Style::Plain.coef(&r.s, c))).collect::<Vec<_>>().join("・") + " のとき"),
            };
        }
    }
    // どれかが、同じ 1 文字だけの式: 共通の根
    let single: Vec<(u32, Poly)> = list.iter().filter_map(univariate).collect();
    if single.len() == list.len() && single.iter().all(|x| x.0 == single[0].0) {
        let common = single.iter().skip(1).fold(single[0].1.clone(), |g, x| crate::exact::poly::gcd(&g, &x.1));
        if common.deg() == 0 || real_roots(&common, None) == 0 {
            return Condition::Never(format!("{} がどんな実数でも", shown[0]));
        }
        if common.deg() == 1 {
            let root = -common.0[0].clone() / common.0[1].clone();
            return Condition::When(format!("{} = {} のとき", shown[0], Style::Plain.rat(&root)));
        }
        let zero: C = C { terms: common.0.iter().enumerate().filter(|(_, q)| !q.is_zero()).map(|(k, q)| (if k == 0 { Vec::new() } else { vec![(single[0].0, k as u32)] }, q.clone())).collect_tree() };
        return Condition::When(format!("{} = 0 のとき", Style::Plain.coef(&r.s, &tidy(r, &zero))));
    }
    let all: Vec<String> = list.iter().take(4).map(|c| format!("{} = 0", Style::Plain.coef(&r.s, c))).collect();
    let more = if list.len() > 4 { format!("（ほか {} 個の条件も）", list.len() - 4) } else { String::new() };
    Condition::When(format!("{}{more} のとき", all.join("・")))
}

/// 動く文字の係数ごとに分ける（どの元でも 0 ⇔ 係数がすべて 0）
pub(super) fn spread(r: &Reader, gaps: Vec<Gap>) -> Vec<Gap> {
    gaps.into_iter().flat_map(|(at, c)| c.split(|v| r.s.moves(v)).into_values().map(move |c| (at.clone(), c)).collect::<Vec<_>>()).filter(|(_, c)| !r.s.ring.is_zero(c)).collect()
}

/// 偽の等式の、両辺の値と、右が 1 つの基底の倍なら正しい倍率
fn correction(r: &Reader) -> String {
    let sides = r.sides.borrow();
    let Some((a, b)) = sides.as_ref() else { return String::new() };
    let (Some(a), Some(b)) = (a.element(&r.s), b.element(&r.s)) else { return String::new() };
    let fixed = |e: &Elem| e.x.terms.values().all(|c| !c.letters().iter().any(|v| r.s.moves(*v)) && !r.s.opaque(c));
    let (p, q) = (r.plain(&a), r.plain(&b));
    if !fixed(&a) || !fixed(&b) || p.chars().count() + q.chars().count() > 90 {
        return String::new();
    }
    // 左が、右の基底の倍
    let key = b.x.terms.keys().next().filter(|k| r.scaled.get() && b.x.terms.len() == 1 && !k.is_empty() && a.x.terms.keys().all(|j| j == *k));
    let right = key.map_or(String::new(), |k| format!("。正しい倍率は {}", Style::Plain.coef(&r.s, &a.x.at(&r.s.ring, k))));
    format!("。左は {p}、右は {q}{right}")
}

/// 倍率を決める行 $T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2$ を、写像 `m` で解いた $D$ の値
pub(super) fn multiplier(r: &Reader, name: &str, letter: &str, line: &str, m: &Map) -> Got<C> {
    let t = Scan::new(line).ok_or(Halt::Not)?;
    let own = r.s.letter(super::scalar::Letter::Moving(format!("{name}(·)")));
    let id = own.letters().into_iter().next().ok_or(Halt::Not)?;
    let env = Env::from([(letter.to_string(), Value::Map(m.clone())), (format!("{name}()"), Value::Num(own))]);
    let mut gaps = Vec::new();
    for c in claim(r, &t, 0, t.len_tokens(), &env, &mut Vec::new())? {
        match c {
            Claim::Gaps(g) => gaps.extend(g.into_iter().map(|g| g.1)),
            Claim::Fixed(true, _) => {}
            Claim::Fixed(false, why) => return say(format!("{name}({letter}) を決める式が成り立ちません（{why}）")),
        }
    }
    let n = crate::expand::pretty_name(name);
    match solved(r, &gaps, id, &format!("{n}({letter})"))? {
        Only::One(c) => Ok(c),
        Only::Empty => say(format!("{n} を決める式を満たす数はありません（左が、右の倍になっていません）")),
        Only::All => say(format!("{n} を決める式は、どの数でも成り立つので、1 つに決まりません")),
    }
}

/// 真偽の行の答え。`scope` は「どの u, v でも」「どの番号 i, j でも」
pub(super) fn verdict(r: &Reader, claims: Vec<Claim>, scope: &str) -> Shown {
    // 1/x（クリフォードの積の逆元・文字の行列の逆行列）は、全体に x を掛けて消してから比べる。x ≠ 0 なので、x の因子は落としてよい
    let known = if r.cliff.is_some() { Vec::new() } else { r.s.divisors() };
    let claims: Vec<Claim> = claims.into_iter().map(|c| match c {
        Claim::Gaps(g) => Claim::Gaps(g.into_iter().map(|(at, c)| (at, r.s.stripped(&r.s.cleared(&c), &known))).collect()),
        c => c,
    }).collect();
    let mut gaps: Vec<Gap> = Vec::new();
    let mut why = Vec::new();
    for c in claims {
        match c {
            Claim::Fixed(false, w) => return Shown { kind: format!("成り立たない（偽）。{w}"), ..Shown::default() },
            Claim::Fixed(true, w) => why.push(w),
            Claim::Gaps(g) => gaps.extend(g),
        }
    }
    let raw = gaps.clone();
    let gaps = spread(r, gaps);
    let refs: Vec<&C> = gaps.iter().map(|g| &g.1).collect();
    let add: Vec<String> = r.s.named(&refs).into_iter().filter(|n| !r.sheet.params.contains_key(n)).collect();
    let uses = r.s.named(&refs);
    let head = if scope.is_empty() { String::new() } else { format!("{scope}、") };
    if gaps.is_empty() {
        let tail = if why.is_empty() { String::new() } else { format!("。{}", why.join("・")) };
        let scope = if scope.is_empty() { String::new() } else { format!("。{scope}") };
        return Shown { kind: format!("成り立つ（真）{scope}{tail}"), ..Shown::default() };
    }
    let known = |c: &C| r.s.rational(c).filter(|q| !q.is_zero());
    // 数の違いが 1 つでもあれば偽
    if let Some((at, c)) = gaps.iter().find(|g| known(&g.1).is_some()) {
        let moving = raw.iter().find(|g| g.0 == *at && r.s.rational(&g.1).is_none()).map(|g| Style::Plain.coef(&r.s, &g.1));
        // 行列の成分が全部動く等式の、長い差は、反例で見せる
        let whole = raw.iter().find(|g| g.0 == *at).map(|g| &g.1);
        if let Some((place, value)) = whole.filter(|_| moving.as_ref().is_some_and(|m| m.chars().count() > 100)).and_then(|c| super::grades::counterexample(r, c)) {
            return Shown { kind: format!("成り立たない（偽）。例えば {place} のとき、{at}の差（左 − 右）が {value}"), uses, ..Shown::default() };
        }
        let gap = moving.map_or_else(|| Style::Plain.coef(&r.s, c), |m| format!("{m}（いつも 0 ではない）"));
        return Shown { kind: format!("成り立たない（偽）。{at}の差（左 − 右）が {gap}{}", correction(r)), uses, ..Shown::default() };
    }
    // 次元の等式 dim Λ^k V = C(n,k): 0 以上の整数の文字について
    if let [(_, c)] = gaps.as_slice() {
        if super::general::counts(&r.s, c) {
            let names = uses.iter().map(|n| screen_name(n)).collect::<Vec<_>>().join(", ");
            let kind = match super::general::vanishes(&r.s, c) {
                super::general::Same::Yes => format!("成り立つ（真）。どの 0 以上の整数 {names} でも"),
                super::general::Same::No(place, gap) => format!("成り立たない（偽）。{place} のとき、差（左 − 右）が {gap}"),
                super::general::Same::Unknown => "真か偽か、この方法では決められません（小さい整数では合っていますが、どの整数でもとは示せません）".into(),
            };
            return Shown { kind, uses: Vec::new(), ..Shown::default() };
        }
    }
    if gaps.iter().any(|g| r.s.opaque(&g.1)) {
        let judge = gaps.iter().map(|(at, c)| (at.clone(), Style::Engine.coef(&r.s, c))).collect();
        return Shown { kind: String::new(), judge, uses, add, ..Shown::default() };
    }
    let items: Vec<C> = gaps.iter().map(|g| g.1.clone()).collect();
    let kind = match condition(r, &items) {
        Condition::Always => "成り立つ（真）".into(),
        Condition::Never(s) if s.is_empty() => format!("成り立たない（偽）。{}の差（左 − 右）が {}", gaps[0].0, Style::Plain.coef(&r.s, &gaps[0].1)),
        Condition::Never(s) => format!("成り立たない（偽）。{s}、{}の差（左 − 右）{} が 0 になりません", gaps[0].0, Style::Plain.coef(&r.s, &gaps[0].1)),
        Condition::When(s) => {
            // スライダーが全部決まっていれば、今の値での答えも
            let now: Option<Vec<C>> = items.iter().map(|c| r.s.at_sliders(c, r.sheet.params)).collect();
            let now = now.filter(|v| v.iter().all(|c| r.s.rational(c).is_some())).map(|v| v.iter().all(|c| r.s.ring.is_zero(c)));
            let values = || uses.iter().filter_map(|n| r.sheet.params.get(n).map(|v| format!("{} = {}", screen_name(n), crate::critical::num_text(v.re)))).collect::<Vec<_>>().join("・");
            match now {
                Some(true) => format!("{head}{s}だけ成り立つ。今の値（{}）では真", values()),
                Some(false) => format!("{head}{s}だけ成り立つ。今の値（{}）では偽", values()),
                None => format!("{head}{s}だけ成り立つ"),
            }
        }
    };
    Shown { kind, uses, add, ..Shown::default() }
}

/// 値の行の答え
pub(super) fn value(r: &Reader, v: &Value) -> Got<Shown> {
    let s = &r.s;
    let over = if r.field.p().is_some() { format!("（{} の上）", r.field.plain()) } else { String::new() };
    let mut out = Shown::default();
    let coefs: Vec<&C> = match v {
        Value::Num(c) => vec![c],
        Value::Elem(e) => e.x.terms.values().collect(),
        Value::Ten(t) | Value::Class(t) => t.x.terms.values().collect(),
        Value::Map(Map { how: How::Induced(m) | How::Table(m), .. }) => m.rows.iter().flatten().collect(),
        Value::Map(Map { how: How::Scalar(c), .. }) => vec![c],
        _ => Vec::new(),
    };
    out.uses = s.named(&coefs);
    out.add = out.uses.iter().filter(|n| !r.sheet.params.contains_key(*n)).cloned().collect();
    let opaque = coefs.iter().any(|c| s.opaque(c));
    match v {
        Value::Num(c) => {
            out.kind = format!("数 {}{over}", Style::Plain.coef(s, c));
            out.latex = Some(Style::Latex.coef(s, c));
        }
        Value::Elem(_) | Value::Ten(_) | Value::Class(_) => {
            let (kind, terms, sign) = match v {
                Value::Elem(e) => {
                    let kind = match e.x.degree() {
                        Some(None) => "外積代数の元".into(),
                        Some(Some(0)) => "数".into(),
                        Some(Some(1)) => "ベクトル".into(),
                        Some(Some(k)) => format!("{k} 次の外積の元"),
                        None => "次数の混じった、外積代数の元".into(),
                    };
                    if e.dual { (match e.x.degree() { Some(Some(1)) => "双対 V* の元".into(), Some(Some(k)) if k > 1 => format!("双対の側の {k} 次の元"), _ => kind }, &e.x.terms, Sign::Dual) } else { (kind, &e.x.terms, Sign::Wedge) }
                }
                Value::Ten(t) => (t.x.degree().flatten().map_or("テンソル".into(), |k| format!("{k} 階のテンソル")), &t.x.terms, Sign::Tensor),
                Value::Class(t) => ("商 T(V)/I の類".into(), &t.x.terms, Sign::Tensor),
                _ => return Err(Halt::Not),
            };
            let wrap = |t: String, latex: bool| if !matches!(v, Value::Class(_)) { t } else if latex { format!("\\left[{t}\\right]") } else { format!("[{t}]") };
            out.kind = format!("{kind} {}{over}", wrap(Style::Plain.terms(s, terms.iter(), sign), false));
            out.latex = Some(wrap(Style::Latex.terms(s, terms.iter(), sign), true));
            if opaque && !matches!(v, Value::Class(_)) {
                let mut keys: Vec<_> = terms.iter().collect();
                keys.sort_by_key(|(k, _)| k.len());
                out.parts = keys.into_iter().map(|(k, c)| Part { plain: Style::Plain.basis(k, sign), latex: Style::Latex.basis(k, sign), coef: Style::Engine.coef(s, c) }).collect();
                out.kind = kind;
            } else {
                // スライダーの今の値
                let now: Option<BTreeMap<Vec<usize>, C>> = terms.iter().map(|(k, c)| s.at_sliders(c, r.sheet.params).map(|c| (k.clone(), c))).collect();
                if let Some(now) = now.filter(|n| n != terms && !out.uses.is_empty() && out.add.is_empty()) {
                    let now = now.into_iter().filter(|(_, c)| !s.ring.is_zero(c)).collect_tree();
                    let text = wrap(Style::Plain.terms(s, now.iter(), sign), false);
                    out.notes.push(format!("スライダーの今の値では {text}"));
                }
            }
        }
        Value::Map(m) => {
            let name = match m.grade {
                Grade::K(k) => format!("Λ{} の写像", super::say::raised(k)),
                Grade::All => "Λ のすべての次数の写像".into(),
            };
            match (&m.how, m.grade) {
                (How::Scalar(c), _) => {
                    out.kind = format!("恒等写像の {} 倍", Style::Plain.coef(s, c));
                    out.latex = Some(format!("{}\\,\\mathrm{{id}}", Style::Latex.coef(s, c)));
                }
                (How::Induced(a) | How::Table(a), Grade::All) => out.kind = format!("{name}（もとの写像は {}×{} の行列）", a.rows.len(), a.cols),
                (_, Grade::K(k)) => {
                    let Some(t) = m.table(s)? else { return Err(Halt::Not) };
                    let size = m.sizes().map_or(String::new(), |(a, b)| {
                        let f = r.field.plain();
                        format!(" Λ{0}({f}{1}) → Λ{0}({f}{2})", super::say::raised(k), super::say::raised(a), super::say::raised(b))
                    });
                    out.kind = format!("{name}{size}（基底 e_I についての {}×{} の行列）{over}", t.rows.len(), t.cols);
                    if t.rows.is_empty() || t.cols == 0 {
                        out.notes.push("次数が次元より大きいので、0 次元の空間の写像です".into());
                    } else if t.rows.len() <= 10 && t.cols <= 10 {
                        out.latex = Some(super::symbolic::latex(s, &t));
                        if t.cols > 1 {
                            out.notes.push(format!("列の順は {}", order(t.cols, k, m.sizes().map(|x| x.0))));
                        }
                    } else {
                        out.notes.push("行列が大きいので、成分は並べていません".into());
                    }
                }
            }
        }
        Value::Space(v) => {
            let name = space(v, Style::Plain);
            out.latex = Some(space(v, Style::Latex));
            out.kind = match (&v.kind, v.dimension()?) {
                (Kind::Base, _) => format!("{} 次元の空間 {name}", v.n),
                (Kind::Free, None) => format!("テンソル代数 {name} = ⨁ V⊗…⊗V（次数 r の部分は {}ʳ 次元。全部では無限次元）", v.n),
                (Kind::Divided, _) => {
                    let d = r.divided.borrow().clone();
                    let sizes: Vec<String> = d.map(|d| (0..=4).map_while(|k| d.by.dimension(&s.ring.base, k, 300)).map(|n| n.to_string()).collect()).unwrap_or_default();
                    format!("テンソル代数の商 {name}（外積代数ではない。次数 0, 1, 2, … の次元は {}, …）", sizes.join(", "))
                }
                (Kind::Clifford(_), Some(n)) => format!("クリフォード代数 {name}（{n} 次元）"),
                (_, Some(n)) => format!("空間 {name}（{n} 次元）"),
                _ => format!("空間 {name}"),
            };
            // 体 𝔽₇ だけの行: 逆元の一覧
            if let (Kind::Base, 1, super::value::Field::P(p)) = (&v.kind, v.n, &v.field) {
                out.notes.extend(crate::rings::inverses(&crate::rings::ring::Ring::modulo(*p)));
            }
        }
        Value::General(g) => {
            out.kind = format!("空間 {}（次元 {}）", g.text(s, Style::Plain), g.dimension(s).map_or("は、式で書けません".into(), |d| Style::Plain.coef(s, &d)));
            out.latex = Some(g.text(s, Style::Latex));
            out.uses = s.named(&[&g.n]);
        }
        Value::Ideal(i) => {
            let n = i.relations.iter().filter(|r| !r.is_zero()).count();
            out.kind = format!("両側イデアル（{} 次元の空間のテンソル代数の中。関係 {n} 個で生成）", i.n);
        }
    }
    out.notes.extend(super::symbolic::needed(r));
    Ok(out)
}

/// 基底の並びの文 `e₁∧e₂, e₁∧e₃, e₂∧e₃`
fn order(count: usize, k: usize, n: Option<usize>) -> String {
    let n = n.or_else(|| (k..=k + count).find(|n| fieldnum::exterior::binomial(*n, k) == Some(count as u128)));
    n.and_then(|n| fieldnum::exterior::keys(n, k, 10_000)).unwrap_or_default().iter().map(|i| Style::Plain.basis(i, false)).collect::<Vec<_>>().join(", ")
}

/// 条件で決めた数の集合 $\{a\mid\forall z\in\Lambda^nV,\ (\Lambda^nT)z=az\}$ の答え
pub(super) enum Only {
    /// ただ 1 つの元
    One(C),
    Empty,
    /// 体の全部
    All,
}

/// 集合 `⦃a∣文∧文…⦄`（字句 a..b）の、文字 a の 1 次の条件を解く
pub(super) fn only(r: &Reader, t: &Scan, open: usize, close: usize) -> Got<(String, Only)> {
    let (Some(Tok::Var(a)), true) = (t.tok(open + 1).cloned(), t.tok(open + 2) == Some(&Tok::Sym('∣'))) else { return Err(Halt::Not) };
    // 括弧の外の ∧ で分けた文。∧ が外積かもしれないので、分けて読めなければ、つないで読む
    let mut items: Vec<Claim> = Vec::new();
    let letter = r.s.letter(super::scalar::Letter::Moving(a.clone()));
    let id = letter.letters().into_iter().next().ok_or(Halt::Not)?;
    let env = Env::from([(a.clone(), Value::Num(letter))]);
    fn conditions(r: &Reader, t: &Scan, a: usize, b: usize, env: &Env, out: &mut Vec<Claim>) -> Got<()> {
        // 全体を包む括弧
        if t.tok(a) == Some(&Tok::LParen) && t.close(a) == Some(b - 1) {
            return conditions(r, t, a + 1, b - 1, env, out);
        }
        let mut names = Vec::new();
        // 数の範囲 a∈ℝ
        if let (Some(Tok::Var(v)), Some(Tok::Sym('∈')), Some(Tok::Sym('ℝ' | 'ℚ' | 'ℂ')), true) = (t.tok(a), t.tok(a + 1), t.tok(a + 2), b == a + 3) {
            if env.contains_key(v) {
                return Ok(());
            }
        }
        match claim(r, t, a, b, env, &mut names) {
            Ok(v) => {
                out.extend(v);
                return Ok(());
            }
            Err(e) => {
                let mut depth = 0;
                for k in a..b {
                    match t.tok(k) {
                        Some(Tok::LParen | Tok::LBracket | Tok::Sym('⦃')) => depth += 1,
                        Some(Tok::RParen | Tok::RBracket | Tok::Sym('⦄')) => depth -= 1,
                        Some(Tok::Sym('∧')) if depth == 0 => {
                            let before = out.len();
                            if conditions(r, t, a, k, env, out).is_ok() && conditions(r, t, k + 1, b, env, out).is_ok() {
                                return Ok(());
                            }
                            out.truncate(before);
                        }
                        _ => {}
                    }
                }
                Err(e)
            }
        }
    }
    conditions(r, t, open + 3, close, &env, &mut items)?;
    let mut gaps = Vec::new();
    for c in items {
        match c {
            Claim::Fixed(true, _) => {}
            Claim::Fixed(false, _) => return Ok((a, Only::Empty)),
            Claim::Gaps(g) => gaps.extend(g.into_iter().map(|g| g.1)),
        }
    }
    Ok((a.clone(), solved(r, &gaps, id, &screen_name(&a))?))
}

/// すべて 0 になる `gaps` の、文字 `id`（1 次）の値
fn solved(r: &Reader, gaps: &[C], id: u32, a: &str) -> Got<Only> {
    // ほかの動く文字の係数ごとに、a の式
    let equations: Vec<C> = gaps.iter().flat_map(|c| c.split(|v| v != id && r.s.moves(v)).into_values()).filter(|c| !r.s.ring.is_zero(c)).collect();
    if equations.is_empty() {
        return Ok(Only::All);
    }
    // αa + β = 0 で、α が 0 でない数の式
    let found = equations.iter().find_map(|c| {
        let parts = c.split(|v| v == id);
        let slope = parts.get(&vec![(id, 1)]).and_then(|c| r.s.rational(c)).filter(|q| !q.is_zero())?;
        if parts.keys().any(|m| m.first().is_some_and(|x| x.1 > 1)) {
            return None;
        }
        let rest = parts.get(&Vec::new()).cloned().unwrap_or_default();
        Some(r.s.ring.mul(&r.s.ring.number(r.s.ring.base.of(&(-Rat::ONE / slope))?), &rest))
    });
    let Some(root) = found else {
        // a の入らない、0 でない数の条件
        if equations.iter().any(|c| r.s.rational(c).is_some()) {
            return Ok(Only::Empty);
        }
        return say(format!("{a} の条件が、{a} について 1 次の式になりません"));
    };
    let left: Vec<C> = equations.iter().map(|c| r.s.ring.replace(c, id, &root)).filter(|c| !r.s.ring.is_zero(c)).collect();
    if left.is_empty() {
        return Ok(Only::One(root));
    }
    match condition(r, &left) {
        Condition::Never(_) => Ok(Only::Empty),
        Condition::When(s) => say(format!("元があるかは、文字の値で変わります（{s}だけ、ただ 1 つの元 {}）", Style::Plain.coef(&r.s, &root))),
        Condition::Always => Ok(Only::One(root)),
    }
}
