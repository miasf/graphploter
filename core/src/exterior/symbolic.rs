//! 成分に決めていない文字のある行列の、逆行列と固有値（文書 40 の EX7）。
//!
//! - 逆行列は $\operatorname{adj}M/\det M$。割る式は「掛けて 1 になる文字」（[`Letter::Inverse`]）に置き、0 になる場合を条件として書く。
//!   $\Lambda^kA$ では $\det\Lambda^kA=(\det A)^{\binom{n-1}{k-1}}$ なので、割るのは $\det A$ だけで済む（この等式は、計算して確かめてから使う）。
//!   できた行列は、もとの行列に掛けて単位行列になることを確かめる
//! - 固有値は、固有多項式（係数は主小行列式の和）から、対角の成分の中の根を割り出し、残りが 2 次なら根の公式。3 次のまま残れば、方程式だけを答える
//! - スライダーだけの行列は、今までの行列の道が答える

use fieldnum::trees::CollectTree as _;
use fieldnum::canonical::Ring;
use fieldnum::exterior::letters::Mono;
use fieldnum::exterior::{self as core, Matrix};

use super::read::{Env, Reader};
use super::say::{raised, Style};
use super::scalar::{Letter, Scalars, C};
use super::value::{product, say, Got, Grade, Halt, How, Map, Value, MANY};
use super::Shown;
use crate::exact::num::{self, Int, Rat};
use crate::generic::Scan;
use crate::parser::Tok;

/// 扱う行列の大きさ
const SIZE: usize = 4;

/// 字の並びだけの見分け
pub(super) fn hint(line: &str) -> bool {
    line.contains("@eig") || line.contains("@inv") || line.replace(' ', "").contains("^(-1)")
}

// ---- 多項式 ----

/// 辞書式の順（番号の小さい文字の次数の高いほうが前）
fn order(a: &Mono, b: &Mono) -> std::cmp::Ordering {
    let mut vars: Vec<u32> = a.iter().chain(b).map(|x| x.0).collect();
    vars.sort_unstable();
    vars.dedup();
    let at = |m: &Mono, v: u32| m.iter().find(|x| x.0 == v).map_or(0, |x| x.1);
    vars.into_iter().map(|v| at(a, v).cmp(&at(b, v))).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
}

fn lead(c: &C) -> Option<(&Mono, &Rat)> {
    c.terms.iter().max_by(|x, y| order(x.0, y.0))
}

fn term(m: Mono, q: Rat) -> C {
    C { terms: std::iter::once((m, q)).collect_tree() }
}

/// 割り切れるときの商
pub(super) fn divided(s: &Scalars, a: &C, by: &C) -> Option<C> {
    let (m, q) = lead(by).map(|(m, q)| (m.clone(), q.clone()))?;
    let (mut left, mut out) = (a.clone(), C::default());
    for _ in 0..2000 {
        let Some((n, p)) = lead(&left).map(|(m, q)| (m.clone(), q.clone())) else { return Some(out) };
        let own: Option<Mono> = {
            let mut own: Mono = Vec::new();
            let fits = m.iter().all(|(v, k)| n.iter().any(|(w, j)| w == v && j >= k));
            for (v, k) in &n {
                let k = k - m.iter().find(|x| x.0 == *v).map_or(0, |x| x.1.min(*k));
                if k > 0 {
                    own.push((*v, k));
                }
            }
            fits.then_some(own)
        };
        let t = term(own?, p / &q);
        left = s.ring.sub(&left, &s.ring.mul(&t, by));
        out = s.ring.add(&out, &t);
    }
    None
}

/// 2 乗になっている多項式の平方根
fn root(s: &Scalars, c: &C) -> Option<C> {
    let Some((m, q)) = lead(c) else { return Some(C::default()) };
    if m.iter().any(|x| x.1 % 2 == 1) {
        return None;
    }
    let first = term(m.iter().map(|x| (x.0, x.1 / 2)).collect(), square_root(q)?);
    let twice = s.ring.add(&first, &first);
    let mut out = first;
    for _ in 0..64 {
        let left = s.ring.sub(c, &s.ring.mul(&out, &out));
        let Some((m, q)) = lead(&left) else { return Some(out) };
        out = s.ring.add(&out, &divided(s, &term(m.clone(), q.clone()), &twice)?);
    }
    None
}

/// 有理数の平方根（有理数のとき）
pub(super) fn square_root(q: &Rat) -> Option<Rat> {
    if num::sign(q) < 0 {
        return None;
    }
    let whole = |n: &Int| -> Option<Int> {
        // ニュートン法の、整数の平方根
        let two = Int::from(2);
        let mut x: Int = n.clone() + Int::ONE;
        loop {
            let next = (&x + n / &x) / &two;
            if next >= x {
                break;
            }
            x = next;
        }
        (&x * &x == *n).then_some(x)
    };
    Some(Rat::from(whole(q.numerator())?) / Rat::from(whole(&q.denominator().clone().into())?))
}

impl Scalars {
    /// 割るのに使った式 x（$1/x$ の文字の全部）
    pub fn divisors(&self) -> Vec<C> {
        self.all().into_iter().filter_map(|l| if let Letter::Inverse(x) = l { Some(*x) } else { None }).collect()
    }

    /// 0 でないと分かっている式 `known` の因子を、割れるだけ割った式（0 かどうかは変わらない）
    pub fn stripped(&self, c: &C, known: &[C]) -> C {
        let mut out = c.clone();
        for x in known.iter().filter(|x| self.rational(x).is_none()) {
            while let Some(q) = divided(self, &out, x).filter(|q| !self.ring.is_zero(q)) {
                out = q;
            }
        }
        out
    }
}

/// 割る式が 0 でない条件の文（割っていなければ None）
pub(super) fn needed(r: &Reader) -> Option<String> {
    let mut all: Vec<String> = r.s.divisors().iter().map(|x| format!("{} ≠ 0", Style::Plain.coef(&r.s, x))).collect();
    all.dedup();
    (r.cliff.is_none() && !all.is_empty()).then(|| format!("割る式が 0 でないとき（{}）の答え", all.join(", ")))
}

/// 行列が 1 つの $1/x^m$ でくくれるなら、x・m と、くくった残り
pub(super) fn common(s: &Scalars, m: &Matrix<C>) -> Option<(C, u32, Matrix<C>)> {
    let ids: std::collections::BTreeSet<u32> = m.rows.iter().flatten().flat_map(|c| c.letters()).filter(|v| matches!(s.name(*v), Letter::Inverse(_))).collect();
    let [v] = ids.into_iter().collect::<Vec<_>>()[..] else { return None };
    let Letter::Inverse(x) = s.name(v) else { return None };
    let power = |m: &Mono| m.first().map_or(0, |y| y.1);
    let split: Vec<Vec<_>> = m.rows.iter().map(|r| r.iter().map(|c| c.split(|w| w == v)).collect()).collect();
    let top = split.iter().flatten().flat_map(|p| p.keys()).map(power).max()?;
    let rows = split.iter().map(|r| r.iter().map(|p| p.iter().fold(C::default(), |sum, (m, c)| s.ring.add(&sum, &(power(m)..top).fold(c.clone(), |c, _| s.ring.mul(&c, &x))))).collect()).collect();
    Some((*x, top, Matrix::new(rows, m.cols)))
}

impl Reader<'_> {
    /// 文字のある行列の逆行列
    pub(super) fn letters_inverse(&self, m: &Map) -> Got<Map> {
        let s = &self.s;
        let ring = &s.ring;
        self.sure.set(true);
        let Some(x) = m.table(s)?.filter(|x| x.cols == x.rows.len()) else { return Err(Halt::Not) };
        let n = x.cols;
        if self.field.p().is_some() {
            return say("𝔽_p の上では、文字の入った行列の逆行列はまだ使えません");
        }
        if n > SIZE {
            return say(format!("文字の入った行列の逆行列は、{SIZE}×{SIZE} までです（{n}×{n} の行列です）"));
        }
        if x.rows.iter().flatten().any(|c| s.opaque(c)) {
            return say("cos や √ の入った行列の逆行列は、ここではまだ使えません");
        }
        let det = |m: &Matrix<C>| core::determinant(ring, m).map_err(Halt::Say)?.ok_or(Halt::Big);
        let whole = det(&x)?;
        if ring.is_zero(&whole) {
            return say("行列式がいつも 0 なので、逆行列はありません");
        }
        if s.at_sliders(&whole, self.sheet.params).is_some_and(|c| ring.is_zero(&c)) {
            return say("スライダーの今の値では行列式が 0 なので、逆行列はありません");
        }
        // Λ^kA なら、割るのは det A の何乗か
        let (by, times) = match (&m.how, m.grade) {
            (How::Induced(a), Grade::K(k)) if k > 1 && a.cols == a.rows.len() => {
                let own = det(a)?;
                let e = core::binomial(a.cols - 1, k - 1).and_then(|e| u32::try_from(e).ok()).ok_or(Halt::Big)?;
                let power = (0..e).fold(ring.one(), |p, _| ring.mul(&p, &own));
                if power == whole { (own, e) } else { (whole.clone(), 1) }
            }
            _ => (whole.clone(), 1),
        };
        let inverse = match s.rational(&by) {
            Some(q) => s.number(&(Rat::ONE / q)).ok_or(Halt::Big)?,
            None => s.letter(Letter::Inverse(Box::new(by.clone()))),
        };
        let known = s.rational(&by).is_some();
        let mut rows = vec![vec![C::default(); n]; n];
        for (i, row) in rows.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                // 余因子 (−1)^{i+j} det（j 行 i 列を除いた行列）
                let rest: Vec<Vec<C>> = (0..n).filter(|a| *a != j).map(|a| (0..n).filter(|b| *b != i).map(|b| x.rows[a][b].clone()).collect()).collect();
                let mut c = det(&Matrix::new(rest, n - 1))?;
                if (i + j) % 2 == 1 {
                    c = ring.neg(&c);
                }
                let mut left = times;
                while left > 0 && !known {
                    let Some(q) = divided(s, &c, &by).filter(|_| !ring.is_zero(&c)) else { break };
                    c = q;
                    left -= 1;
                }
                *cell = (0..left).fold(c, |c, _| ring.mul(&c, &inverse));
            }
        }
        let out = Matrix::new(rows, n);
        // 掛けて単位行列に戻るか
        let one = product(s, &x, &out)?;
        let fine = one.rows.iter().enumerate().all(|(i, r)| r.iter().enumerate().all(|(j, c)| ring.is_zero(&s.cleared(&ring.sub(c, &if i == j { ring.one() } else { ring.zero() })))));
        if !fine || s.stopped() {
            return Err(Halt::Big);
        }
        Ok(Map { grade: m.grade, how: if m.grade == Grade::K(1) { How::Induced(out) } else { How::Table(out) } })
    }

    /// 決めていない名前（座標の x, y, z があれば、図の行なので None）
    fn letters_in(&self, m: &Matrix<C>) -> Option<Vec<String>> {
        let names: Vec<String> = self.s.named(&m.rows.iter().flatten().collect::<Vec<_>>()).into_iter().filter(|n| !self.sheet.params.contains_key(n)).collect();
        (!names.is_empty() && !names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z"))).then_some(names)
    }
}

/// 逆行列・固有値だけの行（`A^(-1)`・`({Lambda}^(2)A)^(-1)`・`@inv A`・`@eig(A)`）の、文字のままの答え
pub(super) fn row(r: &Reader, t: &Scan) -> Got<Option<Shown>> {
    let n = t.len_tokens();
    let op = match t.tok(0) {
        Some(Tok::Op(o)) if o == "eig" || o == "inv" => Some((o.clone(), 1, n)),
        _ => {
            // 全体が X^(−1)
            let c = (1..n).rev().find(|k| t.tok(*k) == Some(&Tok::Caret) && t.close(k + 1) == Some(n - 1));
            c.filter(|c| c + 5 == n && t.tok(c + 2) == Some(&Tok::Minus) && t.tok(c + 3) == Some(&Tok::Num(1.0))).filter(|c| *c == 1 || t.close(0) == Some(c - 1)).map(|c| ("inv".to_string(), 0, c))
        }
    };
    let Some((op, a, b)) = op else { return Ok(None) };
    let Ok(Value::Map(m)) = r.range(t, a, b, &Env::new()) else { return Ok(None) };
    let Some(x) = m.table(&r.s)?.filter(|x| !x.rows.is_empty() && x.cols > 0) else { return Ok(None) };
    let Some(names) = r.letters_in(&x) else { return Ok(None) };
    let word = if op == "eig" { "固有値" } else { "逆行列" };
    if x.cols != x.rows.len() {
        return say(format!("{word}は正方行列で使えます（{}×{} の行列です）", x.rows.len(), x.cols));
    }
    r.sure.set(true);
    let mut out = if op == "eig" { eigenvalues(r, &x)? } else { inverted(r, &m)? };
    out.uses = r.s.named(&x.rows.iter().flatten().collect::<Vec<_>>());
    out.add = names;
    Ok(Some(out))
}

fn inverted(r: &Reader, m: &Map) -> Got<Shown> {
    let x = r.letters_inverse(m)?;
    let t = x.table(&r.s)?.ok_or(Halt::Not)?;
    let condition: Vec<String> = r.s.divisors().iter().map(|x| Style::Plain.coef(&r.s, x)).collect();
    let when = condition.first().map_or(String::new(), |c| format!("（{c} ≠ 0 のとき）"));
    let notes = condition.first().map(|c| format!("{c} = 0 のときは、逆行列がありません")).into_iter().collect();
    Ok(Shown { kind: format!("逆行列{when}"), latex: Some(latex(&r.s, &t)), notes, ..Shown::default() })
}

/// 行列の LaTeX。分母がそろえば、前にくくる
pub(super) fn latex(s: &Scalars, m: &Matrix<C>) -> String {
    match common(s, m) {
        Some((x, k, rest)) => {
            let below = Style::Latex.coef(s, &x);
            let below = if k == 1 { below } else if x.terms.len() > 1 { format!("\\left({below}\\right)^{{{k}}}") } else { (0..k).map(|_| below.clone()).collect::<Vec<_>>().join(" ") };
            format!("\\frac{{1}}{{{below}}}{}", Style::Latex.matrix(s, &rest))
        }
        None => Style::Latex.matrix(s, m),
    }
}

/// 固有値
fn eigenvalues(r: &Reader, x: &Matrix<C>) -> Got<Shown> {
    let s = &r.s;
    let ring = &s.ring;
    let n = x.cols;
    if n > SIZE {
        return say(format!("文字の入った行列の固有値は、{SIZE}×{SIZE} までです（{n}×{n} の行列です）。文字の値を決めれば計算できます"));
    }
    if x.rows.iter().flatten().any(|c| s.opaque(c)) {
        return say("cos や √ の入った行列の固有値は、文字のままでは求められません。文字の値を決めてください");
    }
    // λⁿ − e₁λⁿ⁻¹ + e₂λⁿ⁻² − …（高い次数から）
    let mut p = vec![ring.one()];
    for k in 1..=n {
        let c = core::compound(ring, x, k, MANY).ok_or(Halt::Big)?;
        let e = (0..c.cols).fold(ring.zero(), |s, i| ring.add(&s, &c.rows[i][i]));
        p.push(if k % 2 == 1 { ring.neg(&e) } else { e });
    }
    let written = polynomial(s, &p, Style::Plain);
    let mut roots: Vec<(C, usize)> = Vec::new();
    // 対角の成分の中の根で割る
    let mut tries: Vec<C> = Vec::new();
    for c in (0..n).map(|i| x.rows[i][i].clone()).chain([ring.zero()]) {
        if !tries.contains(&c) {
            tries.push(c);
        }
    }
    for c in tries {
        while p.len() > 1 {
            // 組み立て除法。余りが 0 なら根
            let mut q: Vec<C> = Vec::new();
            for a in &p {
                let next = q.last().map_or(a.clone(), |b: &C| ring.add(a, &ring.mul(b, &c)));
                q.push(next);
            }
            if !q.pop().is_some_and(|rest| ring.is_zero(&rest)) {
                break;
            }
            p = q;
            match roots.iter_mut().find(|x| x.0 == c) {
                Some(x) => x.1 += 1,
                None => roots.push((c.clone(), 1)),
            }
        }
    }
    let mut out = Shown::default();
    let (mut plain, mut tex): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let push = |roots: &[(C, usize)], plain: &mut Vec<String>, tex: &mut Vec<String>| {
        for (c, k) in roots {
            plain.push(format!("{}{}", Style::Plain.coef(s, c), if *k > 1 { format!("（{k} 重）") } else { String::new() }));
            tex.push(Style::Latex.coef(s, c));
        }
    };
    if let [_, b, c] = p.as_slice() {
        // λ² + bλ + c: 判別式が 2 乗なら、2 つの式に分かれる
        let gap = ring.sub(&ring.mul(b, b), &ring.mul(&s.int(4), c));
        let half = s.number(&(Rat::ONE / Rat::from(Int::from(2)))).ok_or(Halt::Big)?;
        if let Some(d) = root(s, &gap) {
            for d in [d.clone(), ring.neg(&d)] {
                let c = ring.mul(&half, &ring.sub(&d, b));
                match roots.iter_mut().find(|x| x.0 == c) {
                    Some(x) => x.1 += 1,
                    None => roots.push((c, 1)),
                }
            }
            push(&roots, &mut plain, &mut tex);
        } else {
            push(&roots, &mut plain, &mut tex);
            let t = ring.neg(b);
            let zero = ring.is_zero(&t);
            let (plain_gap, tex_gap) = (squares_first(s, &gap, Style::Plain), squares_first(s, &gap, Style::Latex));
            plain.push(format!("({}± √({}))/2", if zero { String::new() } else { format!("{} ", Style::Plain.coef(s, &t)) }, plain_gap));
            tex.push(format!("\\frac{{{}\\pm\\sqrt{{{}}}}}{{2}}", if zero { String::new() } else { Style::Latex.coef(s, &t) }, tex_gap));
            out.notes.push(format!("平方根の中 {plain_gap} が負になる文字の値では、この 2 つは実数でなく複素数。0 になるときは重なる"));
        }
        out.kind = format!("固有値 {}", plain.join(", "));
        out.latex = Some(format!("\\lambda={}", tex.join(",\\ ")));
    } else if p.len() <= 1 {
        push(&roots, &mut plain, &mut tex);
        out.kind = format!("固有値 {}", plain.join(", "));
        out.latex = Some(format!("\\lambda={}", tex.join(",\\ ")));
    } else {
        push(&roots, &mut plain, &mut tex);
        let first = if plain.is_empty() { String::new() } else { format!("{} と、", plain.join(", ")) };
        out.kind = format!("固有値は、{first}{} = 0 の {} つの根（文字のままでは、簡単な式になりません）", polynomial(s, &p, Style::Plain), p.len() - 1);
        out.latex = Some(format!("{}=0", polynomial(s, &p, Style::Latex)));
        out.notes.push("文字の値を決めると、固有値の値が出ます".into());
    }
    out.notes.push(format!("固有多項式 {written}"));
    Ok(out)
}

/// 2 乗の項を前に書いた式 $a^2+d^2-2ad+4bc$
fn squares_first(s: &Scalars, c: &C, style: Style) -> String {
    let (front, rest): (Vec<_>, Vec<_>) = c.terms.iter().map(|(m, q)| (m.clone(), q.clone())).partition(|(m, q)| matches!(m.as_slice(), [(_, 2)]) && num::sign(q) > 0);
    let text = |v: Vec<(Mono, Rat)>| if v.is_empty() { String::new() } else { style.coef(s, &C { terms: v.into_iter().collect_tree() }) };
    let (a, b) = (text(front), text(rest));
    let (plus, minus) = if style == Style::Latex { ("+", "-") } else { (" + ", " − ") };
    match (a.is_empty(), b.is_empty(), b.strip_prefix(['-', '−'])) {
        (true, ..) => b,
        (_, true, _) => a,
        (_, _, Some(b)) => format!("{a}{minus}{b}"),
        _ => format!("{a}{plus}{b}"),
    }
}

/// λ の多項式の文（高い次数から）
fn polynomial(s: &Scalars, p: &[C], style: Style) -> String {
    let n = p.len() - 1;
    let latex = style == Style::Latex;
    let letter = if latex { "\\lambda" } else { "λ" };
    let (plus, minus) = if latex { ("+", "-") } else { (" + ", " − ") };
    let mut out = String::new();
    for (k, c) in p.iter().enumerate().filter(|(_, c)| !s.ring.is_zero(c)) {
        let power = match n - k {
            0 => String::new(),
            1 => letter.to_string(),
            d if latex => format!("{letter}^{{{d}}}"),
            d => format!("{letter}{}", raised(d)),
        };
        // 1 番目の項が負なら、符号を外へ
        let flip = style.coef(s, c).starts_with(['-', '−']);
        let own = if flip { s.ring.neg(c) } else { c.clone() };
        let text = style.coef(s, &own);
        let text = if power.is_empty() && !flip || own.terms.len() == 1 { text } else { format!("({text})") };
        let text = if text == "1" && !power.is_empty() { String::new() } else { text };
        out.push_str(match (out.is_empty(), flip) {
            (true, true) => minus.trim(),
            (true, false) => "",
            (false, true) => minus,
            (false, false) => plus,
        });
        out.push_str(&text);
        out.push_str(&power);
    }
    out
}

/// 行が使う行列に、決めていない文字があるときだけの、逆行列・固有値の行（外積の印が無い行。ほかの書き方は今までの行列の道）
pub(super) fn alone(r: &Reader, line: &str) -> Option<Shown> {
    let t = Scan::new(line)?;
    row(r, &t).ok().flatten()
}
