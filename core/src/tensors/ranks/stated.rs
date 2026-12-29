//! 階数を、教科書の定義の式のまま書いた行。
//!
//! | 書き方 | 答え |
//! |---|---|
//! | $\exists a_1,\dots,c_2\in\mathbb R^2,\ T=a_1\otimes b_1\otimes c_1+a_2\otimes b_2\otimes c_2$ | CP 階数が 2 以下か |
//! | $\exists a,b,c,\ \forall i,j,k,\ T_{ijk}=a_ib_jc_k$・$T_{ijk}=\sum_{r=1}^{2}A_{ir}B_{jr}C_{kr}$ | 同じ（番号の成分で） |
//! | $\forall a,b,c,\ T\ne a\otimes b\otimes c$・$\neg\exists\cdots$ | その否定 |
//! | $\exists a,\ T=a\otimes a\otimes a$ | 対称で、階数 1 以下か（偶数本の軸の実数では、符号も） |
//! | $\exists u,v,\ P=u\otimes v-v\otimes u$ | 交代で、階数 2 以下か |
//! | $\forall\varepsilon>0,\ \exists S\in\mathbb R^{2\times2\times2},\ \operatorname{rank}(S)\le2\land\lVert T-S\rVert<\varepsilon$ | 境界階数が 2 以下か |
//!
//! ベクトルを探して決めるのではなく、「そういう和で書ける ⇔ 階数が項の数以下」の言い換えだけを使う。だから、量化したベクトルが
//! 1 度ずつ別々に出てくる和（と、上の 2 つの形）のほかは、決められないと書く

use fieldnum::tensor_ranks::{index, Over};

use super::expr::Halt;
use super::rows::{grouped, Sheet};
use super::{answers, surds, Given};
use crate::expand::screen_name;
use crate::scene::Scene;

/// 量化した文字の動く所
#[derive(Debug, Clone, PartialEq)]
enum Space {
    /// 数の並び（ベクトルなら軸 1 本、行列なら 2 本、数なら 0 本）
    Cells(Over, Vec<usize>),
    /// 番号
    Places(Vec<usize>),
    /// 正の数
    Positive,
}

#[derive(Debug, Clone)]
struct Bound {
    all: bool,
    /// 計算エンジンの名前（`a_1` は `a1`）
    name: String,
    space: Space,
}

/// 名前の書き方をそろえる（`a_1`・`a_(1)` → `a1`、`{lambda}_1` → `lambda1`）
fn plain(name: &str) -> String {
    name.chars().filter(|c| !matches!(c, '_' | '(' | ')' | ' ' | '{' | '}')).collect()
}

fn space(text: &str) -> Option<Space> {
    let t: String = text.chars().filter(|c| *c != ' ').collect();
    if t == "(0,∞)" {
        return Some(Space::Positive);
    }
    if let Some(inner) = t.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')) {
        return inner.split(',').map(|n| n.parse().ok()).collect::<Option<Vec<usize>>>().map(Space::Places);
    }
    if t.split('×').all(|p| p == "[-∞,∞]") {
        let n = t.split('×').count();
        return Some(Space::Cells(Over::Real, if n == 1 { Vec::new() } else { vec![n] }));
    }
    let (over, rest) = match t.strip_prefix('ℝ') {
        Some(r) => (Over::Real, r),
        None => (Over::Complex, t.strip_prefix('ℂ')?),
    };
    if rest.is_empty() {
        return Some(Space::Cells(over, Vec::new()));
    }
    let power = rest.strip_prefix("^(")?.strip_suffix(')')?;
    let shape = power.split('×').map(|n| n.parse().ok().filter(|n| *n > 0)).collect::<Option<Vec<usize>>>()?;
    Some(Space::Cells(over, shape))
}

/// 全体を包む括弧を外す
fn bare(text: &str) -> &str {
    let mut t = text.trim();
    loop {
        let c: Vec<char> = t.chars().collect();
        match grouped(&c, 0).filter(|_| c.first() == Some(&'(')) {
            Some((end, _)) if end == c.len() => t = t[1..t.len() - 1].trim(),
            _ => return t,
        }
    }
}

/// 頭の ¬ と量化を外す。否定・量化・残り
fn quantifiers(line: &str) -> Option<(bool, Vec<Bound>, String)> {
    let mut rest = bare(line).to_string();
    let mut not = false;
    while let Some(r) = rest.strip_prefix('¬') {
        not = !not;
        rest = bare(r).to_string();
    }
    let mut out = Vec::new();
    loop {
        let all = if rest.starts_with("@exists(") { false } else if rest.starts_with("@forall(") { true } else { break };
        let c: Vec<char> = rest.chars().collect();
        let (end, args) = grouped(&c, 7)?;
        let inner = args.join(",");
        // 動く所を書かない ∃λ は、実数
        let (names, place) = inner.split_once('∈').unwrap_or((&inner, "ℝ"));
        let space = space(place)?;
        out.extend(names.split(',').map(|n| Bound { all, name: plain(n), space: space.clone() }));
        rest = c[end..].iter().collect::<String>().trim().trim_start_matches(',').trim().to_string();
        rest = bare(&rest).to_string();
    }
    (!out.is_empty()).then_some((not, out, rest))
}

/// 括弧の外の区切りで分ける。区切りの文字も返す（頭の区切りは空の文字）
pub(super) fn split(text: &str, by: &[char]) -> Vec<(Option<char>, String)> {
    let (mut depth, mut out) = (0i32, vec![(None, String::new())]);
    for c in text.chars() {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        if depth == 0 && by.contains(&c) {
            out.push((Some(c), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push(c);
        }
    }
    out
}

/// 和の 1 項: 符号と係数を掛けた数の符号・軸の順のベクトルの名前・そのほかの量化した数
#[derive(Debug, Clone, PartialEq)]
struct Piece {
    minus: bool,
    vectors: Vec<Factor>,
    scalars: Vec<String>,
}

/// ベクトル 1 本: 量化した名前と、行列の列なら列の番号
#[derive(Debug, Clone, PartialEq)]
struct Factor {
    name: String,
    column: Option<usize>,
}

/// 掛け算の並び `2λ_1a_(r)`・`A_(ir)B_(jr)` を、数と「名前・添字」に
pub(super) fn factors(text: &str) -> Option<(Option<f64>, Vec<(String, String)>)> {
    let c: Vec<char> = text.chars().map(|c| if c == '*' { ' ' } else { c }).collect();
    let (mut k, mut number, mut out) = (0, None, Vec::new());
    while k < c.len() {
        if c[k] == ' ' {
            k += 1;
            continue;
        }
        if c[k].is_ascii_digit() {
            let end = (k..c.len()).find(|j| !c[*j].is_ascii_digit() && c[*j] != '.').unwrap_or(c.len());
            number = Some(number.unwrap_or(1.0) * c[k..end].iter().collect::<String>().parse::<f64>().ok()?);
            k = end;
            continue;
        }
        let end = if c[k] == '{' { k + c[k..].iter().position(|x| *x == '}')? + 1 } else if c[k].is_alphabetic() {
            // 括弧の無いギリシャ文字の名前 mu
            let run: String = c[k..].iter().take_while(|x| x.is_ascii_alphabetic()).collect();
            if crate::parser::is_greek_letter(&run) { k + run.len() } else { k + 1 }
        } else {
            return None;
        };
        let name: String = c[k..end].iter().collect();
        k = end;
        let mut below = String::new();
        if c.get(k) == Some(&'_') {
            if c.get(k + 1) == Some(&'(') {
                let (to, args) = grouped(&c, k + 1)?;
                below = args.concat().replace(' ', "");
                k = to;
            } else {
                let to = (k + 1..c.len()).find(|j| !c[*j].is_ascii_digit()).unwrap_or(c.len());
                below = c[k + 1..to].iter().collect();
                k = to;
            }
        }
        out.push((name, below));
    }
    Some((number, out))
}

/// 和の式を項に。`axes` は成分の書き方の番号の文字（⊗ の書き方なら空）
fn pieces(text: &str, axes: &[char], known: &dyn Fn(&str) -> Option<Space>) -> Option<Vec<Piece>> {
    let mut out = Vec::new();
    for (sign, part) in split(text, &['+', '-', '−']) {
        let part = part.trim();
        if part.is_empty() {
            if sign.is_none() { continue } else { return None }
        }
        let minus = matches!(sign, Some('-' | '−'));
        // Σ_{r=1}^{R}
        let (body, runs) = match part.strip_prefix("@sum(") {
            Some(_) => {
                let c: Vec<char> = part.chars().collect();
                let (end, args) = grouped(&c, 4)?;
                let [r, a, b] = &args[..] else { return None };
                let (a, b): (usize, usize) = (a.parse().ok()?, b.parse().ok()?);
                let r = Some(r.chars().next()?).filter(|_| r.chars().count() == 1)?;
                if b < a || b - a > 10_000 {
                    return None;
                }
                (c[end..].iter().collect::<String>(), (a..=b).map(|k| Some((r, k))).collect())
            }
            None => (part.to_string(), vec![None]),
        };
        let body = bare(&body);
        for run in runs {
            let turn = |below: &str| match run {
                Some((r, k)) if below.chars().eq([r]) => k.to_string(),
                _ => below.to_string(),
            };
            let mut piece = Piece { minus, vectors: Vec::new(), scalars: Vec::new() };
            let mut placed: Vec<(usize, Factor)> = Vec::new();
            for (_, p) in split(body, &['⊗']) {
                // a^(⊗3): 同じベクトルを 3 度
                let (p, times) = match p.trim().strip_suffix(')').and_then(|q| q.split_once("^(⊗")) {
                    Some((q, n)) => (q.to_string(), n.parse::<usize>().ok()?),
                    None => (p, 1),
                };
                let (number, list) = factors(bare(&p))?;
                if number.is_some_and(|n| n == 0.0) {
                    return None;
                }
                let mut vectors = 0;
                for (name, below) in list {
                    if axes.is_empty() {
                        let name = name + &turn(&below);
                        match known(&name)? {
                            Space::Cells(_, s) if s.is_empty() => piece.scalars.push(name),
                            Space::Cells(_, s) if s.len() == 1 => {
                                vectors += 1;
                                piece.vectors.extend(std::iter::repeat_n(Factor { name, column: None }, times));
                            }
                            _ => return None,
                        }
                        continue;
                    }
                    let own = below.chars().next().and_then(|i| axes.iter().position(|a| *a == i));
                    match (own, known(&name)) {
                        (Some(axis), Some(Space::Cells(_, s))) if s.len() == 1 && below.chars().count() == 1 => placed.push((axis, Factor { name, column: None })),
                        // 行列の列 A_(ir)
                        (Some(axis), Some(Space::Cells(_, s))) if s.len() == 2 => {
                            let column = turn(&below.chars().skip(1).collect::<String>()).parse().ok().filter(|k| (1..=s[1]).contains(k))?;
                            placed.push((axis, Factor { name, column: Some(column) }));
                        }
                        (None, _) => {
                            let name = name + &turn(&below);
                            known(&name).filter(|s| matches!(s, Space::Cells(_, s) if s.is_empty()))?;
                            piece.scalars.push(name);
                        }
                        _ => return None,
                    }
                }
                if axes.is_empty() && vectors != 1 {
                    return None;
                }
            }
            if !axes.is_empty() {
                placed.sort_by_key(|p| p.0);
                if placed.iter().map(|p| p.0).ne(0..axes.len()) {
                    return None;
                }
                piece.vectors = placed.into_iter().map(|p| p.1).collect();
            }
            out.push(piece);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// 番号の成分 `T_(ijk)` の、名前と番号の文字
fn component(text: &str) -> Option<(String, Vec<char>)> {
    let (None, list) = factors(text)? else { return None };
    let [(name, below)] = &list[..] else { return None };
    let letters: Vec<char> = below.chars().collect();
    let apart = (0..letters.len()).all(|k| letters[k].is_ascii_lowercase() && !letters[..k].contains(&letters[k]));
    (apart && letters.len() >= 2).then(|| (name.clone(), letters))
}

/// 定義の式のまま書いた行の答え。ここの形でなければ None
pub(super) fn read(line: &str, sheet: &Sheet) -> Result<Option<Scene>, String> {
    if !line.contains("@exists(") && !line.contains("@forall(") {
        return Ok(None);
    }
    if let Some(s) = equivalent(line, sheet)? {
        return Ok(Some(s));
    }
    let Some((not, bounds, body)) = quantifiers(line) else { return Ok(None) };
    if let Some(s) = largest(not, &bounds, &body) {
        return Ok(Some(s));
    }
    if let Some(s) = near(not, &bounds, &body, sheet)? {
        return Ok(Some(s));
    }
    let (places, cells): (Vec<&Bound>, Vec<&Bound>) = bounds.iter().partition(|b| matches!(b.space, Space::Places(_)));
    // 番号の ∀ は、ベクトルの後ろだけ
    let Some(first) = cells.first() else { return Ok(None) };
    if cells.iter().any(|b| b.all != first.all || !matches!(b.space, Space::Cells(..))) || bounds[..cells.len()].iter().any(|b| matches!(b.space, Space::Places(_))) {
        return Ok(None);
    }
    let sign = if first.all { '≠' } else { '=' };
    let sides = split(&body, &[sign]);
    let [(None, left), (Some(_), right)] = &sides[..] else { return Ok(None) };
    if split(&body, &['∧', '∨', '⇒', '⇔', '<', '>', ',']).len() > 1 {
        return Ok(None);
    }
    let known = |n: &str| bounds.iter().rev().find(|b| b.name == plain(n)).map(|b| b.space.clone());
    for (whole, sum) in [(left, right), (right, left)] {
        let whole = whole.trim();
        let part = component(whole);
        // 番号の成分の書き方は、∀i,j,k があるか、番号の量化を省いたもの（≠ では省けない）
        let part = part.filter(|p| if first.all { false } else { places.is_empty() || places.len() == p.1.len() && places.iter().all(|b| b.all && p.1.iter().any(|c| b.name.chars().eq([*c]))) });
        if part.is_none() && !places.is_empty() {
            continue;
        }
        let axes = part.as_ref().map_or(Vec::new(), |p| p.1.clone());
        let Some(terms) = pieces(sum, &axes, &known) else { continue };
        let name = part.as_ref().map_or(whole.to_string(), |p| p.0.clone());
        // 量化した名前そのものは、決めたテンソルでない
        if known(&name).is_some() {
            continue;
        }
        let t = match sheet.tensor(&name, 2) {
            Ok((v, Some(t))) => (v, t),
            Ok((v, None)) => return Err(format!("{} の値が決まっていないので、決められません", v.constants().err().unwrap_or_default().iter().map(|n| screen_name(n)).collect::<Vec<_>>().join("・"))),
            Err(Halt::Fail(e)) => return Err(e),
            Err(Halt::Not) => continue,
        };
        // 書いた番号の範囲が、軸の全部か
        for b in &places {
            let axis = axes.iter().position(|c| b.name.chars().eq([*c])).filter(|k| *k < t.1.shape.len());
            let Some(axis) = axis else { return Ok(None) };
            if b.space != Space::Places((1..=t.1.shape[axis]).collect()) {
                return Err(format!("{} の範囲が、{} の軸 {} の番号 1〜{} の全部ではないので、階数では決められません", b.name, screen_name(&name), axis + 1, t.1.shape[axis]));
            }
        }
        let used = sheet.shortest(&name, &t.0, &t.1);
        return written(&t.1, &terms, &known, not != first.all, used).map(Some);
    }
    Ok(None)
}

/// 短い書き方と定義の式を結んだ行 $\operatorname{rank}(T)\le2\iff\exists a_1,\dots$。両側を別々に答えて、真偽を合わせる。
/// 左の頭が括弧の無い量化なら、量化が ⇔ の右まで続くので、分けない
fn equivalent(line: &str, sheet: &Sheet) -> Result<Option<Scene>, String> {
    let parts = split(line, &['⇔', '⇒']);
    let [(None, l), (Some(sign), r)] = &parts[..] else { return Ok(None) };
    if l.trim_start().starts_with("@exists(") || l.trim_start().starts_with("@forall(") || l.trim_start().starts_with("¬@") {
        return Ok(None);
    }
    let side = |t: &str| -> Result<Option<(Option<bool>, Scene)>, String> {
        let Some(s) = super::rows::answered(bare(t), sheet)? else { return Ok(None) };
        let truth = if s.kind.starts_with("成り立つ（真）") { Some(true) } else if s.kind.starts_with("成り立たない（偽）") { Some(false) } else if s.kind.starts_with("真か偽か") { None } else { return Ok(None) };
        Ok(Some((truth, s)))
    };
    let (Some((a, first)), Some((b, second))) = (side(l)?, side(r)?) else { return Ok(None) };
    let truth = match (sign, a, b) {
        ('⇔', Some(a), Some(b)) => Some(a == b),
        ('⇒', Some(false), _) | ('⇒', _, Some(true)) => Some(true),
        ('⇒', Some(true), Some(false)) => Some(false),
        _ => None,
    };
    let word = |t: Option<bool>| match t { Some(true) => "真", Some(false) => "偽", None => "決められない" };
    let head = match truth { Some(true) => "成り立つ（真）", Some(false) => "成り立たない（偽）", None => "真か偽か、ここでは決められません" };
    let mut s = Scene::new(format!("{head}。左は{}、右は{}", word(a), word(b)));
    s.note(format!("左: {}", first.kind));
    s.note(format!("右: {}", second.kind));
    Ok(Some(s))
}

/// $2\times2\times2$ の全体での、いちばん大きい CP 階数 3: $\forall S,\ \operatorname{rank}(S)\le r$・$\exists S,\ \operatorname{rank}(S)=r$。
/// 0〜3 のどれも出てくる（0・単純テンソル・$e_1^{\otimes3}+e_2^{\otimes3}$・$e_1\otimes e_1\otimes e_2+\cdots$）
fn largest(not: bool, bounds: &[Bound], body: &str) -> Option<Scene> {
    let [Bound { all, name, space: Space::Cells(over, shape) }] = bounds else { return None };
    if *shape != [2, 2, 2] {
        return None;
    }
    let t: String = bare(body).chars().filter(|c| *c != ' ').collect();
    let own = match over { Over::Real => "{rankreal}", Over::Complex => "{rankcomplex}" };
    let rest = t.strip_prefix("@rank").or_else(|| t.strip_prefix(own))?;
    let rest = rest.strip_prefix(&format!("({name})")).or_else(|| rest.strip_prefix(name.as_str()))?;
    let (sign, r) = ["<=", ">=", "<", ">", "=", "≠"].iter().find_map(|s| Some((*s, rest.strip_prefix(s)?.parse::<usize>().ok()?)))?;
    let holds = |k: usize| match sign { "<=" => k <= r, ">=" => k >= r, "<" => k < r, ">" => k > r, "=" => k == r, _ => k != r };
    let truth = (if *all { (0..=3).all(holds) } else { (0..=3).any(holds) }) != not;
    let mut s = Scene::new(format!("{}。形 2×2×2 の、{}の CP 階数は 0・1・2・3 のどれか（どれも出てくる）", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }, answers::field(*over)));
    s.note("展開の階数が全部 2 のときは、det(uA + vB) の判別式の符号で 2 か 3。そうでなければ行列の階数と同じで 2 以下");
    Some(s)
}

/// 「この形の和で書ける」の真偽。`flip` なら否定
fn written(t: &Given, terms: &[Piece], known: &dyn Fn(&str) -> Option<Space>, flip: bool, used: Option<(usize, bool)>) -> Result<Scene, String> {
    let d = t.shape.len();
    let name = if t.name.is_empty() { "左辺" } else { &t.name };
    let mut over = None;
    for p in terms {
        if p.vectors.len() != d {
            return Err(format!("{name} の軸は {d} 本なのに、右辺に軸が {} 本の項があるので、比べられません", p.vectors.len()));
        }
        for (axis, v) in p.vectors.iter().enumerate() {
            let Some(Space::Cells(f, s)) = known(&v.name) else { return Err("動く所の分からないベクトルがあります".into()) };
            if s[0] != t.shape[axis] {
                return Err(format!("{} の成分は {} 個、{name} の軸 {} の長さは {} なので、比べられません", screen_name(&v.name), s[0], axis + 1, t.shape[axis]));
            }
            if *over.get_or_insert(f) != f {
                return Err("実数のベクトルと複素数のベクトルが混ざった和は、階数では決められません".into());
            }
        }
        for s in &p.scalars {
            if !matches!(known(s), Some(Space::Cells(f, _)) if over == Some(f) || f == Over::Real) {
                return Err("実数のベクトルに複素数の係数を掛けた和は、階数では決められません".into());
            }
        }
    }
    let over = over.unwrap_or(Over::Real);
    let field = answers::field(over);
    let r = terms.len();
    let say = |truth: Option<bool>, why: String| match truth.map(|t| t != flip) {
        Some(true) => format!("成り立つ（真）。{why}"),
        Some(false) => format!("成り立たない（偽）。{why}"),
        None => format!("真か偽か、ここでは決められません。{why}"),
    };
    if over == Over::Real && t.complex() {
        let mut s = Scene::new(say(Some(false), format!("{name} の成分に実数でない数があるので、実数のベクトルだけでは書けない")));
        s.note("複素数のベクトル（∈ ℂⁿ）なら、書けるかもしれない");
        return Ok(s);
    }
    let mut seen: Vec<&Factor> = Vec::new();
    let mut scalars: Vec<&String> = Vec::new();
    let fresh = terms.iter().all(|p| p.vectors.iter().all(|v| { let new = !seen.contains(&v); seen.push(v); new }) && p.scalars.iter().all(|s| { let new = !scalars.contains(&s); scalars.push(s); new }));
    let answer = answers::rank(t, over, used)?;
    let b = answers::bounds(t, over, used)?;
    let at_most = |r: usize| if b.high <= r { Some(true) } else if b.low > r { Some(false) } else { None };
    let known_rank = b.exact().map_or(format!("{} 以上 {} 以下", b.low, b.high), |r| r.to_string());
    let (truth, why) = if fresh {
        let why = match at_most(r) {
            Some(true) => format!("{name} の{field}の CP 階数は {known_rank} なので、{r} 項の和で書ける"),
            Some(false) => format!("{name} の{field}の CP 階数は {known_rank} なので、{r} 項の和では書けない"),
            None => format!("{name} の{field}の CP 階数は {known_rank}。{r} 項で書けるかは分からない"),
        };
        (at_most(r), why)
    } else if let [p] = terms.iter().filter(|p| p.vectors.iter().all(|v| *v == p.vectors[0])).collect::<Vec<_>>()[..] {
        if r > 1 {
            return Err(repeated());
        }
        power(t, p, over, at_most(1))
    } else if let ([p, q], 2) = (terms, d) {
        let swapped = p.vectors[0] == q.vectors[1] && p.vectors[1] == q.vectors[0] && p.minus != q.minus && p.scalars.is_empty() && q.scalars.is_empty();
        if !swapped {
            return Err(repeated());
        }
        let turned = |k: usize| { let at = index(&t.shape, k); at[1] * t.shape[1] + at[0] };
        let odd = (0..t.items.len()).position(|k| !t.items[k].add(&t.items[turned(k)]).is_zero());
        match odd {
            Some(k) => (Some(false), format!("右辺は番号を入れ替えると符号が変わるのに、{name} の成分 {} は {}", answers::place(&index(&t.shape, k)), t.items[k].shown())),
            None => (at_most(2), format!("{name} は交代（番号を入れ替えると符号が変わる）で、階数は {known_rank}。1 つの u∧v で書けるのは、階数が 2 以下のときだけ")),
        }
    } else {
        return Err(repeated());
    };
    let mut s = Scene::new(say(truth, why));
    answer.notes.into_iter().for_each(|n| s.note(n));
    Ok(s)
}

fn repeated() -> String {
    "同じベクトルを何度も使う和は、CP 階数だけでは決められません（決めるのは、どのベクトルも 1 度だけの和・a⊗a⊗a・u⊗v−v⊗u）".into()
}

/// $T=c\,a\otimes\cdots\otimes a$ と書けるか: 対称で階数 1 以下。偶数本の軸の実数では、対角の成分の符号も
fn power(t: &Given, p: &Piece, over: Over, simple: Option<bool>) -> (Option<bool>, String) {
    let name = if t.name.is_empty() { "左辺" } else { &t.name };
    let d = t.shape.len();
    let swapped = |k: usize, axis: usize| { let mut at = index(&t.shape, k); at.swap(axis, axis + 1); fieldnum::tensor_ranks::flat(&t.shape, &at) };
    if let Some((k, _)) = (0..t.items.len()).flat_map(|k| (0..d - 1).map(move |a| (k, a))).find(|(k, a)| t.items[*k] != t.items[swapped(*k, *a)]) {
        return (Some(false), format!("右辺は番号を入れ替えても同じなのに、{name} は成分 {} で違う", answers::place(&index(&t.shape, k))));
    }
    if simple != Some(true) {
        return (simple, format!("{name} は対称だが、単純テンソル 1 つでは書けない"));
    }
    // 1 つの向きの累乗 c·v⊗…⊗v。対角の成分は c·vᵢ^d
    let sign = (0..t.shape[0]).map(|i| surds::sign(&t.items[fieldnum::tensor_ranks::flat(&t.shape, &vec![i; d])]).unwrap_or(0)).find(|s| *s != 0).unwrap_or(0);
    let wrong = over == Over::Real && d.is_multiple_of(2) && p.scalars.is_empty() && sign != 0 && (sign < 0) != p.minus;
    if wrong {
        (Some(false), format!("{name} は対称で階数 1 だが、軸が {d} 本（偶数）なので、対角の成分の符号が右辺と合わない"))
    } else {
        (Some(true), format!("{name} は対称で、階数は 1 以下。1 つのベクトルの累乗で書ける"))
    }
}

/// 境界階数の定義: $\forall\varepsilon>0\ \exists S,\ \operatorname{rank}(S)\le r\land\lVert T-S\rVert<\varepsilon$
fn near(not: bool, bounds: &[Bound], body: &str, sheet: &Sheet) -> Result<Option<Scene>, String> {
    let [e, s] = bounds else { return Ok(None) };
    let (Space::Positive, Space::Cells(over, shape)) = (&e.space, &s.space) else { return Ok(None) };
    if !e.all || s.all || shape.len() < 2 {
        return Ok(None);
    }
    let parts = split(body, &['∧']);
    let [(_, one), (_, two)] = &parts[..] else { return Ok(None) };
    let tight = |t: &str| -> String { bare(t).chars().filter(|c| *c != ' ').collect() };
    let (one, two) = (tight(one), tight(two));
    let (rank, far) = if one.starts_with("@norm(") { (two, one) } else { (one, two) };
    // rank(S) ≤ r
    let own = match over { Over::Real => "{rankreal}", Over::Complex => "{rankcomplex}" };
    let Some(rest) = rank.strip_prefix("@rank").or_else(|| rank.strip_prefix(own)) else { return Ok(None) };
    let Some(rest) = rest.strip_prefix(&format!("({})", s.name)).or_else(|| rest.strip_prefix(&s.name)) else { return Ok(None) };
    let limit = match (rest.strip_prefix("<="), rest.strip_prefix('<')) {
        (Some(r), _) => r.parse::<usize>().ok(),
        (_, Some(r)) => r.parse::<usize>().ok().and_then(|r| r.checked_sub(1)),
        _ => None,
    };
    let Some(r) = limit else { return Ok(None) };
    // ‖T − S‖ < ε
    let c: Vec<char> = far.chars().collect();
    let Some((end, args)) = grouped(&c, 5).filter(|_| far.starts_with("@norm(")) else { return Ok(None) };
    let tail: String = c[end..].iter().collect();
    if plain(tail.trim_start_matches("<=").trim_start_matches('<')) != e.name || !tail.starts_with('<') {
        return Ok(None);
    }
    let inside = args.join(",");
    let sides = split(&inside, &['-', '−']);
    let [(None, a), (Some(_), b)] = &sides[..] else { return Ok(None) };
    let name = if *b == s.name { a } else if *a == s.name { b } else { return Ok(None) };
    let (v, t) = match sheet.tensor(name, 2) {
        Ok((v, Some(t))) => (v, t),
        Err(Halt::Fail(e)) => return Err(e),
        _ => return Ok(None),
    };
    if t.shape != *shape {
        return Err(format!("{} の形は {}、{} の形は {} なので、差を作れません", screen_name(name), answers::size(&t.shape), s.name, answers::size(shape)));
    }
    let used = sheet.shortest(name, &v, &t);
    let b = answers::border(&t, *over, used)?;
    let truth = if b.high <= r { Some(true) } else if b.low > r { Some(false) } else { None };
    let answer = answers::border_rank(&t, *over, used)?;
    let mut out = Scene::new(match truth.map(|t| t != not) {
        Some(true) => format!("成り立つ（真）。{}", answer.kind),
        Some(false) => format!("成り立たない（偽）。{}", answer.kind),
        None => format!("真か偽か、ここでは決められません。{}", answer.kind),
    });
    answer.notes.into_iter().for_each(|n| out.note(n));
    Ok(Some(out))
}

/// 番号の ∀ を外した等式 $\forall i,j,k\in\{1,2\},\ T_{ijk}=T_{jik}$。範囲が、どのテンソルでも軸の全部のときだけ（外した文は、土台が読む）
pub(super) fn everywhere(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.trim_start().starts_with("@forall(") {
        return None;
    }
    let (false, bounds, body) = quantifiers(line)? else { return None };
    let [(None, l), (Some(_), r)] = &split(&body, &['='])[..] else { return None };
    let mut met = 0;
    for side in [l, r] {
        for (_, part) in split(side, &['+', '-', '−']) {
            for (name, below) in factors(&part)?.1 {
                let letters: Vec<char> = below.chars().collect();
                if letters.len() < 2 {
                    return None;
                }
                let (_, t) = sheet.tensor(&name, 3).ok()?;
                let t = t.filter(|t| t.shape.len() == letters.len())?;
                for (c, n) in letters.iter().zip(&t.shape) {
                    let b = bounds.iter().find(|b| b.name.chars().eq([*c]))?;
                    if !b.all || b.space != Space::Places((1..=*n).collect()) {
                        return None;
                    }
                }
                met += 1;
            }
        }
    }
    (met >= 2).then_some(body)
}
