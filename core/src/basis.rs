//! 座標平面の回転 $R_{xw}(\theta)$・標準の単位ベクトル $e_i$・有限個の頂点の集合 $\{\pm e_i\mid1\le i\le4\}$。
//!
//! 行の文を、行列 `⟦cos(θ),0,0,-sin(θ);…⟧`・組 `(0,1,0,0)`・点の並び `⦃(1,0,0,0),(-1,0,0,0),…⦄` に書き直してから、今までの道に渡す。
//! 定義の行（`M=R_{xw}(20°)`・`A={±e_i}`）も同じに直すので、名前で使える。
//!
//! - 回転の向きの約束: $R_{ij}(\theta)$ は $x_i'=x_i\cos\theta-x_j\sin\theta$、$x_j'=x_i\sin\theta+x_j\cos\theta$（表示の設定の回転と同じ）
//! - $R$・$e_1$ を利用者が決めていれば（定義・スライダー）、そちら。外積・⊕・群・環の行の $e_i$ は、その機能の元なので触らない
//! - 大きさ n は書いてあることだけから決める（表示の次元にはよらない）: つながった行（名前で使い合う行）に出る座標・番号・組の成分の数・$\mathbb R^n$ のいちばん大きいもの
//!   どれも無く、単位ベクトルだけなら、整数のスライダー n の値（$n=5$ の $e_1\cos t+e_2\sin t$ は 5 成分。n が番号より小さければ使わない）
//! - 集合の中の ± は、1 つずつ別々に選ぶ（$(\pm1,\pm1)$ は 4 点）。∓ があれば、± とそろえて選ぶ

use crate::eval::Params;
use crate::generic::body::Scan;
use crate::numbered::MAX_DIMS;
use crate::parser::Tok;

/// 並べる点の数の上限
pub(crate) const MAX_POINTS: usize = 4096;

/// 点の数が多すぎるときの誤り
pub(crate) fn too_many(count: f64) -> String {
    let shown = if count < 1e15 { format!("{count:.0} 個") } else { "とても多く".into() };
    format!("点が{}{shown}あります。並べて描けるのは {MAX_POINTS} 個までです", if count < 1e15 { " " } else { "" })
}

/// 単位ベクトルの書き方をそろえる: 数 e と読まれる `e_(i)` は名前 `{vec_e}_(i)` に、`{vec_e}_1` は `e_1` に
pub(crate) fn uniform(text: &str) -> String {
    const BOLD: &str = "{vec_e}_";
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(r) = rest.strip_prefix(BOLD).filter(|r| r.starts_with(|c: char| c.is_ascii_digit())) {
            out.push_str("e_");
            rest = r;
        } else if rest.starts_with("e_(") && !out.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '{' | '@')) {
            out.push_str(BOLD);
            rest = &rest[2..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 名前 `name`（か番号の付いた `name1`・`name_(n)`）が、ほかの物の名前になっているか
fn taken(name: &str, lines: &[&str], params: &Params) -> bool {
    let own = |v: &str| v.strip_prefix(name).is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()));
    params.keys().any(|k| own(k))
        || lines.iter().any(|l| {
            let l = l.strip_prefix("@arrow").unwrap_or(l);
            let Some(s) = Scan::new(l) else { return false };
            let Some(Tok::Var(v)) = s.tok(0) else { return false };
            // R_{xw}(θ) = … は、R の定義でなく回転の等式
            if !own(v) || turn(&s, 0).is_some() {
                return false;
            }
            let mut end = 1;
            if s.tok(end) == Some(&Tok::Sub) {
                end = s.close(2).map_or(end, |e| e + 1);
            }
            if s.tok(end) == Some(&Tok::LParen) {
                end = s.close(end).map_or(end, |e| e + 1);
            }
            // e_2∈A は、e の宣言でなく所属の文
            matches!(s.tok(end), Some(Tok::Rel(crate::parser::Rel::Eq) | Tok::Sym('∼' | '⇔' | '⊆' | '⊂'))) || v == name && end == 1 && s.tok(end) == Some(&Tok::Sym('∈'))
        })
        // 中置の関係 a R b
        || lines.iter().any(|l| l.contains('⇔') && Scan::new(l).is_some_and(|s| s.uses(name).any(|k| k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_))))))
}

/// 平面の添字 `xw`・`xw_2`・`x_1x_4`・`1,4`・`14` の、2 つの座標の番号（0 から）
fn plane(sub: &str) -> Option<(usize, usize)> {
    let t = squeezed(sub);
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let index = |d: &str| d.parse::<usize>().ok().filter(|n| (1..=MAX_DIMS).contains(n)).map(|n| n - 1);
    if let Some((a, b)) = t.split_once(',').filter(|(a, b)| digits(a) && digits(b)) {
        return Some((index(a)?, index(b)?));
    }
    if t.len() == 2 && digits(&t) {
        return Some((index(&t[..1])?, index(&t[1..])?));
    }
    let cs: Vec<char> = t.chars().filter(|c| !matches!(c, '_' | '(' | ')' | '{' | '}')).collect();
    let mut found = Vec::new();
    let mut k = 0;
    while k < cs.len() {
        let letter = cs[k];
        k += 1;
        let from = k;
        while k < cs.len() && cs[k].is_ascii_digit() {
            k += 1;
        }
        let d: String = cs[from..k].iter().collect();
        found.push(match (letter, d.is_empty()) {
            ('x', false) => index(&d)?,
            ('x', true) => 0,
            ('y', true) => 1,
            ('z', true) => 2,
            ('w', true) => 3,
            ('w', false) => index(&d)? + 3,
            _ => return None,
        });
    }
    match found.as_slice() {
        [a, b] if a.max(b) < &MAX_DIMS => Some((*a, *b)),
        _ => None,
    }
}

/// 字句 `k` から始まる回転 `R_(xw)(θ)`・`R_12(θ)`: 座標の番号 2 つ・角度の文・終わりの字句
fn turn(s: &Scan, k: usize) -> Option<(usize, usize, String, usize)> {
    let Some(Tok::Var(v)) = s.tok(k) else { return None };
    let (sub, open) = if v == "R" && s.tok(k + 1) == Some(&Tok::Sub) {
        let end = s.close(k + 2)?;
        (s.chars(s.end(k + 2), s.start(end)), end + 1)
    } else {
        (v.strip_prefix('R').filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))?.to_string(), k + 1)
    };
    let (i, j) = plane(&sub)?;
    if s.tok(open) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(open)?;
    let args = s.arguments(open, end);
    (args.len() == 1 && !args[0].is_empty()).then(|| (i, j, args[0].clone(), end))
}

/// 単位ベクトルの名前 `e1`・`vec_e1`（\mathbf e_1・\vec e_1）の番号
fn unit(name: &str) -> Option<usize> {
    let d = name.strip_prefix("vec_").unwrap_or(name).strip_prefix('e')?;
    (!d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).then(|| d.parse().ok()).flatten()
}

/// 番号の文字で書いた単位ベクトル `e_(i)` の頭か（字句 `k` が e で、次が添字）
fn lettered(s: &Scan, k: usize) -> bool {
    let e = match s.tok(k) {
        Some(Tok::Const(_)) => s.chars(s.start(k), s.end(k)).trim() == "e",
        Some(Tok::Var(v)) => matches!(v.as_str(), "e" | "vec_e"),
        _ => false,
    };
    e && s.tok(k + 1) == Some(&Tok::Sub)
}

/// 外積・⊕・群など、$e_i$ がほかの物の元になる一覧か
fn other_units(lines: &[&str]) -> bool {
    // 集合の条件の「かつ」⦃…∣(1<=i<=4)∧(i≠j)⦄ は、外積ではない
    let head = |l: &str| if l.contains('⦃') { l.split('∣').next().unwrap_or(l).to_string() } else { l.to_string() };
    lines.iter().any(|l| {
        ["⊗", "⊕", "⊙", "{Lambda}", "{Cl}", "@exterior", "@ring", "@group", "@operator", "@axiom", "{SB}", "{SV}"].iter().any(|w| l.contains(w)) || head(l).contains(['∧', '∨'])
    })
}

/// 行の一覧で、e_i を標準の単位ベクトルと読むか（e を別の物の名前にした行・外積などの元にする行が無い）
pub(crate) fn standard(lines: &[&str], params: &Params) -> bool {
    !taken("e", lines, params) && !taken("vec_e", lines, params) && !other_units(lines)
}

/// 組の字句（関数・命令・名前の引数でない、カンマのある丸括弧）の成分の数と、行列の行の数の最大。`matrices` は行列の名前（`M(1,0)` は積）
fn widest(s: &Scan, matrices: &[String]) -> usize {
    let product = |k: usize| match k.checked_sub(1).and_then(|j| s.tok(j)) {
        Some(Tok::Var(v)) => matrices.contains(v),
        Some(Tok::Func(_) | Tok::Op(_) | Tok::Sub | Tok::Prime) => false,
        _ => true,
    };
    let tuples = (0..s.len_tokens())
        .filter(|&k| s.tok(k) == Some(&Tok::LParen) && product(k))
        .filter_map(|k| s.close(k).filter(|&e| s.tok(e) == Some(&Tok::RParen)).map(|e| s.arguments(k, e).len()))
        .filter(|n| *n > 1);
    let rows = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::LMat)).filter_map(|k| {
        let level = s.around(k).len() + 1;
        Some((k..s.close(k)?).filter(|&j| s.tok(j) == Some(&Tok::Semi) && s.around(j).len() == level).count() + 1)
    });
    tuples.chain(rows).max().unwrap_or(0)
}

/// ℝ^(n)・[-1,1]^(n)・⦃…⦄×⦃…⦄ の成分の数の最大
fn powers(text: &str) -> usize {
    let t = squeezed(text);
    let raised = ["ℝ^(", "]^(", "⦄^("].iter().flat_map(|w| t.split(w).skip(1)).filter_map(|r| r.split_once(')')?.0.parse::<usize>().ok()).filter(|n| *n <= MAX_DIMS).max().unwrap_or(0);
    let product = if t.contains(['[', '⦃']) && t.contains('×') { t.matches('×').count() + 1 } else { 0 };
    raised.max(if product <= MAX_DIMS { product } else { 0 })
}

/// 行の左辺の名前（`v=…`・`p(t)=…`）
fn defined(s: &Scan) -> Option<String> {
    // 宣言 x∈ℝ^(4)・(x_1,…,x_4)∈ℝ^(4) は、x の大きさを決める
    let declares = s.find_outside(|t| *t == Tok::Sym('∈')).is_some_and(|k| k == 1 && s.tok(0) == Some(&Tok::Var("x".into())) || k > 1 && s.tok(1) == Some(&Tok::Var("x1".into())) && s.close(0) == Some(k - 1));
    if declares {
        return Some("x".into());
    }
    let Some(Tok::Var(v)) = s.tok(0) else { return None };
    let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1)? + 1 } else { 1 };
    (s.tok(end) == Some(&Tok::Rel(crate::parser::Rel::Eq))).then(|| v.clone())
}

thread_local! {
    /// 大きさをスライダー n で決めた単位ベクトルがあれば、その n
    static BY_LETTER: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// 成分が `count` 個の組の大きさが、書いてある番号でなくスライダー n から決まったか（$n=5$ の $e_1\cos t+e_2\sin t$。
/// 後ろの 0 の成分は、描くときに落としてよい）
pub(crate) fn sized_by_letter(count: usize) -> bool {
    BY_LETTER.with(|b| b.get()) == Some(count)
}

/// 行ごとの大きさ n: 名前で使い合う行をまとめて、いちばん大きいもの。2 つ目は、スライダー n で決めたか
fn sizes(lines: &[&str], own: &[usize], letter: Option<usize>) -> Vec<(usize, bool)> {
    let scans: Vec<Option<Scan>> = lines.iter().map(|l| Scan::new(l)).collect();
    let heads: Vec<Option<String>> = scans.iter().map(|s| defined(s.as_ref()?)).collect();
    let matrices: Vec<String> = heads
        .iter()
        .zip(&scans)
        .filter_map(|(h, s)| h.clone().filter(|_| s.as_ref().is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::LMat) || turn(s, k).is_some()))))
        .collect();
    let mut group: Vec<usize> = (0..lines.len()).collect();
    for (k, s) in scans.iter().enumerate() {
        let Some(s) = s else { continue };
        for n in s.names() {
            for (j, _) in heads.iter().enumerate().filter(|(j, h)| *j != k && h.as_deref() == Some(n.as_str())) {
                let (a, b) = (group[k], group[j]);
                group.iter_mut().filter(|g| **g == a).for_each(|g| *g = b);
            }
        }
    }
    let written: Vec<usize> = scans.iter().enumerate().map(|(k, s)| s.as_ref().map_or(0, |s| widest(s, &matrices).max(powers(lines[k])))).collect();
    let most = |k: usize, need: &[usize]| (0..lines.len()).filter(|&j| group[j] == group[k]).map(|j| need[j]).max().unwrap_or(0);
    // 外積 e_1×e_2 は 3 成分
    let cross: Vec<usize> = lines.iter().map(|l| usize::from(l.contains('×') || l.contains("@cross"))).collect();
    (0..lines.len())
        .map(|k| {
            let (units, other) = (most(k, own), most(k, &written));
            match letter.filter(|n| units > 0 && other == 0 && *n >= units && most(k, &cross) == 0) {
                Some(n) => (n, true),
                None => (units.max(other).clamp(2, MAX_DIMS), false),
            }
        })
        .collect()
}

fn tuple(k: usize, n: usize) -> String {
    format!("({})", (1..=n).map(|j| if j == k { "1" } else { "0" }).collect::<Vec<_>>().join(","))
}

/// 回転の行列の文
fn matrix(i: usize, j: usize, angle: &str, n: usize) -> String {
    let rows: Vec<String> = (0..n)
        .map(|r| {
            let cell = |c: usize| match (r == i, r == j, c == i, c == j) {
                (true, _, true, _) | (_, true, _, true) => format!("cos({angle})"),
                (true, _, _, true) => format!("-sin({angle})"),
                (_, true, true, _) => format!("sin({angle})"),
                _ => if r == c { "1".into() } else { "0".into() },
            };
            (0..n).map(cell).collect::<Vec<_>>().join(",")
        })
        .collect();
    format!("⟦{}⟧", rows.join(";"))
}

/// 名前 `v`（`i` は虚数単位の字句で届く）を数 `by` に替えた文
pub(crate) fn put(text: &str, v: &str, by: usize) -> Option<String> {
    replaced(text, v, &format!("({by})"))
}

/// 文 `text` の文字 `v`（虚数単位と同じ字の i も）を、名前 `to` に替えた文
pub(crate) fn renamed(text: &str, v: &str, to: &str) -> Option<String> {
    replaced(text, v, &format!(" {{{to}}} "))
}

/// 文 `text` の文字 `v` を、文 `by` に替えた文
pub(crate) fn replaced(text: &str, v: &str, by: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let hit = match s.tok(k) {
            Some(Tok::Var(n)) => n == v,
            Some(Tok::Const(_)) => v == "i" && s.chars(s.start(k), s.end(k)).trim() == "i",
            _ => false,
        };
        if hit {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(by);
            from = s.end(k);
        }
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

fn value(text: &str, params: &Params) -> Option<f64> {
    crate::equation::eval_constant_with(text, params).ok().map(|v| v.0).filter(|v| v.is_finite())
}

/// 番号の条件 `i=1,…,4` を `1<=i<=4` に。ほかの条件は、そのまま
fn spelled(cond: &str, name: &str) -> String {
    let t = squeezed(cond);
    let ends = || {
        let parts: Vec<&str> = t.strip_prefix(name)?.strip_prefix('=')?.split(',').collect();
        let [first @ .., "…", last] = parts.as_slice() else { return None };
        let first: Vec<usize> = first.iter().map(|v| v.parse().ok()).collect::<Option<_>>()?;
        first.windows(2).all(|w| w[1] == w[0] + 1).then(|| format!("{}<={name}<={last}", first[0]))
    };
    ends().unwrap_or_else(|| cond.into())
}

/// 番号の条件が、番号を数に替えた後で成り立つか。読めない条件なら None
fn holds(cond: &str, params: &Params) -> Option<bool> {
    let t = cond.trim();
    let bare = |t: &str| -> Option<String> {
        let s = Scan::new(t)?;
        (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1)).then(|| s.chars(s.end(0), s.start(s.len_tokens() - 1)))
    };
    for by in [',', '∧'] {
        let parts = crate::views::split_outside(t, by)?;
        if parts.len() > 1 {
            return parts.iter().try_fold(true, |ok, p| Some(ok & holds(&p.text, params)?));
        }
    }
    if let Some(inner) = bare(t) {
        return holds(&inner, params);
    }
    if let Some((v, set)) = t.split_once('∈') {
        let (v, set) = (value(v, params)?, squeezed(set));
        if matches!(set.as_str(), "ℕ" | "ℤ") {
            return Some(v.fract() == 0.0);
        }
        if let Some(list) = set.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')) {
            return list.split(',').map(|i| value(i, params)).collect::<Option<Vec<_>>>().map(|l| l.contains(&v));
        }
        let (a, b) = set.strip_prefix("ℤ∩[")?.strip_suffix(']')?.split_once(',')?;
        return Some(value(a, params)? <= v && v <= value(b, params)?);
    }
    let s = Scan::new(t)?;
    let (mut sides, mut ops, mut from) = (Vec::new(), Vec::new(), 0);
    for k in 0..s.len_tokens() {
        let op = match s.tok(k) {
            Some(Tok::Rel(r)) => Some(Some(*r)),
            Some(Tok::Sym('≠')) => Some(None),
            _ => None,
        };
        if let Some(op) = op {
            sides.push(value(&s.chars(from, s.start(k)), params)?);
            ops.push(op);
            from = s.end(k);
        }
    }
    if ops.is_empty() {
        return None;
    }
    sides.push(value(&s.chars(from, s.len()), params)?);
    use crate::parser::Rel;
    Some(ops.iter().zip(sides.windows(2)).all(|(op, w)| match op {
        None => w[0] != w[1],
        Some(Rel::Eq) => w[0] == w[1],
        Some(Rel::Lt) => w[0] < w[1],
        Some(Rel::Le) => w[0] <= w[1],
        Some(Rel::Gt) => w[0] > w[1],
        Some(Rel::Ge) => w[0] >= w[1],
        #[allow(unreachable_patterns)]
        _ => false,
    }))
}

/// 添字の数 `e_((1)+1)` を `e_2` に。番号が残っていれば None
fn settled(text: &str, params: &Params) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(text) else { return Ok(None) };
    let Some(k) = (0..s.len_tokens()).find(|&k| lettered(&s, k)) else { return Ok(Some(text.into())) };
    let Some(end) = s.close(k + 2) else { return Ok(None) };
    let Some(v) = value(&s.chars(s.end(k + 2), s.start(end)), params) else { return Ok(None) };
    if v.fract() != 0.0 || v < 1.0 {
        return Err(format!("e の番号は 1, 2, 3, … です（{v} になりました）"));
    }
    if v > MAX_DIMS as f64 {
        return Err(format!("e の番号は {MAX_DIMS} までです（次元の上限）"));
    }
    settled(&format!("{}e_{v} {}", s.until(k), s.chars(s.end(end), s.len())), params)
}

/// 番号で並べた集合 `⦃±e_(i)∣1<=i<=4⦄` の要素の文。番号の付いた e が無ければ None
fn enumerated(s: &Scan, open: usize, close: usize, params: &Params) -> Result<Option<Vec<String>>, String> {
    let level = s.around(open).len() + 1;
    let Some(bar) = (open + 1..close).find(|&k| s.tok(k) == Some(&Tok::Sym('∣')) && s.around(k).len() == level) else { return Ok(None) };
    let head = s.chars(s.end(open), s.start(bar));
    let cond = s.chars(s.end(bar), s.start(close));
    let mut names: Vec<String> = Vec::new();
    for k in open + 1..bar {
        if !lettered(s, k) {
            continue;
        }
        let Some(end) = s.close(k + 2) else { return Ok(None) };
        for j in k + 3..end {
            let n = match s.tok(j) {
                Some(Tok::Var(v)) if !params.contains_key(v) => v.clone(),
                Some(Tok::Const(_)) if s.chars(s.start(j), s.end(j)).trim() == "i" => "i".into(),
                _ => continue,
            };
            if !names.contains(&n) {
                names.push(n);
            }
        }
    }
    if names.is_empty() || names.len() > 3 {
        return Ok(None);
    }
    let cond = if let [name] = names.as_slice() { spelled(&cond, name) } else { cond };
    // 番号は 1 から次元の上限まで。上限の次でも成り立つなら、範囲を書いていない
    let mut out = Vec::new();
    let top = MAX_DIMS + 1;
    for at in 0..top.pow(names.len() as u32) {
        let pick: Vec<usize> = (0..names.len()).map(|k| at / top.pow(k as u32) % top + 1).collect();
        let fill = |t: &str| names.iter().zip(&pick).try_fold(t.to_string(), |t, (n, v)| put(&t, n, *v));
        let Some(ok) = fill(&cond).and_then(|c| holds(&c, params)) else { return Ok(None) };
        if !ok {
            continue;
        }
        if let Some(k) = pick.iter().position(|v| *v == top) {
            return Err(format!("e の番号 {0} の範囲を、1 ≤ {0} ≤ 4 のように {MAX_DIMS} までで書いてください", names[k]));
        }
        let Some(item) = fill(&head) else { return Ok(None) };
        let Some(item) = settled(&item, params)? else { return Ok(None) };
        out.push(item);
    }
    Ok(Some(out))
}

/// ± を開いた要素の文
fn signed(items: Vec<String>) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let Some(s) = Scan::new(&item) else { return Ok(vec![item]) };
        let at: Vec<(usize, bool)> = (0..s.len_tokens())
            .filter_map(|k| match s.tok(k) {
                Some(Tok::PlusMinus) => Some((k, true)),
                Some(Tok::MinusPlus) => Some((k, false)),
                _ => None,
            })
            .collect();
        let together = at.iter().any(|a| !a.1);
        let free = if together { 1 } else { at.len() };
        if out.len() as f64 + 2f64.powi(free as i32) > MAX_POINTS as f64 {
            return Err(too_many(2f64.powi(free as i32)));
        }
        for choice in 0..if at.is_empty() { 1usize } else { 1 << free } {
            let (mut text, mut from) = (String::new(), 0);
            for (n, (k, plus)) in at.iter().enumerate() {
                text.push_str(&s.chars(from, s.start(*k)));
                let positive = (choice >> if together { 0 } else { n } & 1 == 0) == *plus;
                let first = *k == 0 || matches!(s.tok(k - 1), Some(Tok::LParen | Tok::Comma | Tok::Semi | Tok::LMat | Tok::Rel(_)));
                text.push_str(if !positive { "-" } else if first { "" } else { "+" });
                from = s.end(*k);
            }
            text.push_str(&s.chars(from, s.len()));
            if !out.contains(&text) {
                out.push(text);
            }
        }
    }
    Ok(out)
}

/// 有限個の Σ_i の中の `e_(i)` を、項を並べた和に
fn summed(text: &str, params: &Params) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(text) else { return Ok(None) };
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "sum") || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        let [v, a, b] = s.arguments(k + 1, end).try_into().unwrap_or_default();
        let (Some(a), Some(b)) = (value(&a, params), value(&b, params)) else { continue };
        let level = s.around(k).len();
        let stop = (end + 2..s.len_tokens()).find(|&j| s.around(j).len() <= level && crate::numbered::cuts(s.tok(j))).unwrap_or(s.len_tokens());
        if !(end + 1..stop).any(|j| lettered(&s, j)) || a.fract() != 0.0 || b.fract() != 0.0 || !(b - a <= MAX_DIMS as f64) || b < a {
            continue;
        }
        let body = s.chars(s.start(end + 1), s.end(stop - 1));
        let mut terms = Vec::new();
        for j in a as i64..=b as i64 {
            let Some(t) = usize::try_from(j).ok().and_then(|j| put(&body, &v, j)) else { return Ok(None) };
            let Some(t) = settled(&t, params)? else { return Ok(None) };
            terms.push(t);
        }
        let tail = if stop < s.len_tokens() { s.from(stop) } else { String::new() };
        let out = format!("{}({}){tail}", s.until(k), terms.join("+"));
        return Ok(Some(summed(&out, params)?.unwrap_or(out)));
    }
    Ok(None)
}

/// 集合の波括弧の中の、番号で並べた e と ± を開いた文。替える所が無ければ None
fn listed(text: &str, params: &Params, units: bool) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(text) else { return Ok(None) };
    for open in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sym('⦃'))) {
        let Some(close) = s.close(open) else { continue };
        let inside = |f: &dyn Fn(&Tok) -> bool| (open + 1..close).any(|k| s.tok(k).is_some_and(f));
        let bar = inside(&|t| *t == Tok::Sym('∣'));
        // 番号の範囲 k∈⦃1,2,4⦄ のほかは、集合の集合
        if !bar && inside(&|t| *t == Tok::Sym('⦃')) {
            continue;
        }
        let sign = inside(&|t| matches!(t, Tok::PlusMinus | Tok::MinusPlus));
        let items = if bar {
            if !units {
                continue;
            }
            match enumerated(&s, open, close, params)? {
                Some(v) => v,
                None => continue,
            }
        } else if sign && !inside(&|t| matches!(t, Tok::Rel(_) | Tok::Ellipsis)) {
            s.arguments(open, close)
        } else {
            continue;
        };
        let items = signed(items)?;
        let set = if items.is_empty() { "∅".to_string() } else { format!("⦃{}⦄", items.join(",")) };
        // {±1}^4 は直積（{-1,1}^4 は、画面がもう直積にして送る）
        let power = if s.tok(close + 1) == Some(&Tok::Caret) && s.tok(close + 2) == Some(&Tok::LParen) { s.close(close + 2) } else { None };
        let times = power.and_then(|e| s.chars(s.end(close + 2), s.start(e)).trim().parse::<usize>().ok()).filter(|n| (2..=MAX_DIMS).contains(n));
        let (set, close) = match (times, power) {
            (Some(n), Some(e)) => (vec![set; n].join("×"), e),
            _ => (set, close),
        };
        let out = format!("{}{set}{}", s.until(open), s.chars(s.end(close), s.len()));
        return Ok(Some(listed(&out, params, units)?.unwrap_or(out)));
    }
    Ok(None)
}

/// 点の成分の文: スライダーを使わない有理の値は数に、ほかは式のまま
fn part(e: &crate::parser::Expr, params: &Params) -> Option<String> {
    let text = crate::views::measure::engine_text(e)?;
    let fixed = !Scan::new(&text)?.names().iter().any(|n| params.contains_key(n));
    Some(match value(&text, params).filter(|v| fixed && v.fract() == 0.0 && v.abs() < 1e9) {
        Some(v) => format!("{}", v + 0.0),
        None => text,
    })
}

/// 成分が 4 つ以上の点の並びの要素 `(1,0,0,0)-(0,1,0,0)` を、値の組に。数にできない要素があれば、そのまま
fn points(text: &str, params: &Params) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let Some((open, close)) = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sym('⦃'))).find_map(|k| s.close(k).map(|c| (k, c))) else { return text.into() };
    let items = s.arguments(open, close);
    let plain = |t: &str| Scan::new(t).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1));
    let rest = s.chars(s.end(close), s.len());
    let rest = points(&rest, params);
    let head = s.chars(0, s.end(open));
    let same = || format!("{}{rest}", s.chars(0, s.end(close)));
    if items.iter().all(|i| plain(i)) || items.iter().any(|i| i.contains('∣')) {
        return same();
    }
    // 成分ごとの式のまま並べる（スライダーと √ を数にしない）
    let parts = |i: &String| -> Option<Vec<String>> {
        let e = crate::parser::parse_with(i, &[]).ok()?;
        match crate::expand::expand(&e, params).ok()? {
            crate::parser::Expr::Tuple(v) => v.iter().map(|c| part(c, params)).collect(),
            _ => None,
        }
    };
    // 角度の入った回転 R_{xw}(20°)e_i など、式の文に戻せない成分は、スライダーが無ければ値で
    let numbers = |i: &String| -> Option<Vec<String>> {
        let fixed = !Scan::new(i)?.names().iter().any(|n| params.contains_key(n));
        let v = crate::equation::eval_point_with(i, params).ok().filter(|_| fixed)?.0;
        Some(v.iter().map(|c| format!("{}", c + 0.0)).collect())
    };
    let Some(values) = items.iter().map(|i| parts(i).or_else(|| numbers(i))).collect::<Option<Vec<_>>>().filter(|v| v.iter().all(|p| p.len() >= 4)) else { return same() };
    let mut out: Vec<String> = Vec::new();
    for p in values {
        let t = format!("({})", p.join(","));
        if !out.contains(&t) {
            out.push(t);
        }
    }
    format!("{head}{}⦄{rest}", out.join(","))
}

/// 行の文の回転・単位ベクトルを、大きさ n の行列・組に
fn written(text: &str, n: usize, turns: bool, units: bool) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let part = match s.tok(k) {
            Some(Tok::Var(v)) if units && unit(v).is_some_and(|j| (1..=n).contains(&j)) => Some((tuple(unit(v).unwrap_or(1), n), k)),
            Some(Tok::Var(_)) if turns => turn(&s, k).filter(|t| t.0 != t.1).map(|(i, j, angle, end)| (matrix(i, j, &written(&angle, n, turns, units), n), end)),
            _ => None,
        };
        if let Some((t, end)) = part {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&t);
            from = s.end(end);
            k = end;
        }
        k += 1;
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 行に出るいちばん大きい座標の番号（1 から。回転・単位ベクトル）。どちらも無ければ None
fn reach(text: &str, turns: bool, units: bool) -> Option<usize> {
    let s = Scan::new(text)?;
    (0..s.len_tokens())
        .filter_map(|k| match s.tok(k) {
            Some(Tok::Var(v)) if units && unit(v).is_some_and(|j| j >= 1) => unit(v),
            Some(Tok::Var(_)) if turns => turn(&s, k).map(|t| t.0.max(t.1) + 1),
            _ => None,
        })
        .max()
}

/// 行の一覧 `src` と、これから読む行 `rows` の回転・単位ベクトル・頂点の集合を書き直す。戻り値は書き直した一覧と、読む行に付ける注。
///
/// ほかの機能の書き直しをはさんで 2 回呼ぶ:
/// - 先（`after` が偽）: 回転 $R_{xw}(\theta)$ と、今までの道では読めない集合（番号 `e_(i)`・…・± のある `⦃…⦄`）
/// - 後（`after` が真）: 残りの単位ベクトル。$e_1\wedge e_2$ などは、外積・群などの機能が先に自分の元として読む
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params, after: bool) -> Result<Option<(String, Vec<String>)>, String> {
    BY_LETTER.with(|b| b.set(None));
    let unit_set = |l: &str| l.contains('⦃') && (l.contains("e_(") || l.contains("e}_(") || l.contains('…') && (l.contains("e_") || l.contains("e}_")) || l.contains(['±', '∓']) && (l.contains("e_") || l.contains("e}_")));
    let vertices = |l: &str| unit_set(l) || l.contains('⦃') && l.contains(['±', '∓']);
    let quick = |l: &str| !l.contains("@exterior") && if after { l.contains("e_") || l.contains("e}_") } else { l.contains("R_") || vertices(l) };
    let given: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).map(str::to_string).collect();
    if !given.iter().any(|l| quick(l)) {
        return Ok(None);
    }
    let listed_lines = given.len() - rows.len();
    let refs: Vec<&str> = given.iter().map(|l| l.trim()).collect();
    let turns = !after && !taken("R", &refs, params);
    let own_units = standard(&refs, params);
    let is_row = |k: usize| k >= listed_lines || rows.iter().any(|r| r.trim() == given[k].trim());
    // 行ごとに、単位ベクトルを入れるか
    let units: Vec<bool> = given.iter().map(|l| own_units && quick(l) && (after || unit_set(l))).collect();
    // 1. 番号で並べた集合・和・±
    let mut new = given.clone();
    for (k, l) in given.iter().enumerate() {
        if !units[k] && (after || !vertices(l)) {
            continue;
        }
        let step = || -> Result<String, String> {
            if !units[k] {
                return Ok(listed(l, params, false)?.unwrap_or_else(|| l.clone()));
            }
            let same = uniform(l);
            let sum = summed(&same, params)?.unwrap_or(same);
            let full = crate::numbered::filled(&sum, &["e"]).unwrap_or(sum);
            let full = if after { full } else { listed(&full, params, true)?.unwrap_or(full) };
            // 番号の残った e_(i) しか無ければ、書いたまま
            Ok(if reach(&full, false, true).is_some() || !full.contains("{vec_e}") { full } else { l.clone() })
        };
        match step() {
            Ok(t) => new[k] = t,
            Err(e) if is_row(k) => return Err(e),
            Err(_) => {}
        }
    }
    // 2. 大きさを決めて、行列・組に
    let own: Vec<usize> = new.iter().zip(&units).map(|(l, u)| reach(l, turns, *u).unwrap_or(0)).collect();
    let texts: Vec<&str> = new.iter().map(|l| l.trim()).collect();
    // 番号だけの向き R_{12}(θ) の大きさは、今までどおり番号から
    let letter = params.get("n").filter(|c| after && c.im == 0.0 && c.re.fract() == 0.0 && (2.0..=MAX_DIMS as f64).contains(&c.re)).map(|c| c.re as usize);
    let n = sizes(&texts, &own, letter);
    if n.iter().any(|x| x.1) {
        BY_LETTER.with(|b| b.set(letter));
    }
    let n: Vec<usize> = n.into_iter().map(|x| x.0).collect();
    let mut notes = Vec::new();
    let mut out = new.clone();
    for k in 0..new.len() {
        if own[k] > 0 {
            out[k] = written(&new[k], n[k], turns, units[k]);
        }
        if out[k] != given[k] && out[k].contains('⦃') {
            out[k] = points(&out[k], params);
        }
        if k < listed_lines || own[k] == 0 {
            continue;
        }
        if let Some((i, j, ..)) = Scan::new(&new[k]).filter(|_| turns).and_then(|s| (0..s.len_tokens()).find_map(|q| turn(&s, q))) {
            if i == j {
                return Err(format!("{0}{0} は平面になりません（回す 2 つの座標は、違うものを書いてください）", crate::numbered::shown(i)));
            }
            let (a, b) = (crate::numbered::shown(i), crate::numbered::shown(j));
            notes.push(format!("R_{a}{b}(θ) は {0}×{0} の回転行列: {a}′ = {a} cos θ − {b} sin θ, {b}′ = {a} sin θ + {b} cos θ", n[k]));
        } else if units[k] {
            notes.push(format!("e₁, e₂, … は {} 成分の標準の単位ベクトル", n[k]));
        }
    }
    if out == given {
        return Ok(None);
    }
    for (r, t) in rows.iter_mut().zip(&out[listed_lines..]) {
        r.clone_from(t);
    }
    Ok(Some((out[..listed_lines].join("\n"), notes)))
}
