//! 列の正規直交する行列の全体（シュティーフェル多様体）: $U\in\mathbb R^{4\times2},\ U^\top U=I$。
//!
//! - 大きさは、行の中の $U\in\mathbb R^{n\times k}$ か、別の行の宣言から。U の値が決まっていれば、ここでは読まない（今までの道が確かめる）
//! - 次元は、成分の数から独立な等式の数を引く: 実数 $nk-\frac{k(k+1)}2$、複素数 $2nk-k^2$（実の次元）。$k>n$ なら 1 つも無い
//! - 命令にしない行 $\dim\{U\in\mathbb R^{4\times2}\mid U^\top U=I\}=5$・$\dim O(3)=3$ も、同じ式で答える
//! - $UU^\top=I$ は、行の方が正規直交（$n$ と $k$ を入れ替えたもの）

use crate::eval::Params;

/// 大きさと、成分が複素数か
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    rows: usize,
    cols: usize,
    complex: bool,
}

/// 正規直交な列の全体
#[derive(Debug, Clone, PartialEq)]
struct Frames {
    /// 空間 $\mathbb R^n$ の n と、列の数 k
    n: usize,
    k: usize,
    complex: bool,
    /// 行の方が正規直交（$UU^\top=I$）
    turned: bool,
    /// 行列式が 1 のものだけ（正方）
    special: bool,
}

impl Frames {
    fn empty(&self) -> bool {
        self.k > self.n
    }

    /// 実の次元（1 つも無ければ None）
    fn dimension(&self) -> Option<usize> {
        let (n, k) = (self.n, self.k);
        // 実の直交行列の行列式は ±1 なので、1 のものだけにしても次元は同じ。複素数では、偏角の 1 つ分が減る
        (!self.empty()).then(|| if self.complex { 2 * n * k - k * k - usize::from(self.special) } else { n * k - k * (k + 1) / 2 })
    }

    fn sum(&self) -> String {
        let (n, k) = (self.n, self.k);
        if self.complex {
            format!("実の成分 2·{n}·{k} = {} 個から、独立な等式 {k}² = {} 本{}を引く", 2 * n * k, k * k, if self.special { "と、行列式の偏角の 1 本" } else { "" })
        } else {
            format!("成分 {n}·{k} = {} 個から、独立な等式 {k}·{}/2 = {} 本を引く", n * k, k + 1, k * (k + 1) / 2)
        }
    }

    fn name(&self) -> String {
        let field = if self.complex { "ℂ" } else { "ℝ" };
        let up = crate::rings::ring::raised(self.n);
        let special = if self.special { ("特殊", "S") } else { ("", "") };
        match (self.complex, self.n == self.k) {
            (false, true) => format!("{}直交群 {}O({})", special.0, special.1, self.n),
            (true, true) => format!("{}ユニタリ群 {}U({})", special.0, special.1, self.n),
            _ => format!("シュティーフェル多様体 V{}({field}{up})", crate::numbered::subscript(self.k)),
        }
    }

    fn told(&self, letter: &str) -> String {
        let what = if self.turned { "行" } else { "列" };
        let face = crate::expand::screen_name(letter);
        match self.dimension() {
            None => format!("空集合（{} 次元の中に、互いに直交する長さ 1 のベクトルを {} 本は取れないので、こうなる {face} は 1 つもありません）", self.n, self.k),
            Some(d) => format!("{face} は、{what}が正規直交な行列の全体を動きます（{}）。次元 {d}（{}）", self.name(), self.sum()),
        }
    }
}

fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `U∈ℝ^(4×2)` の文字と大きさ
fn declared(text: &str) -> Option<(String, Shape)> {
    let t = squeezed(text);
    let (name, set) = t.split_once('∈')?;
    let (complex, size) = match set.strip_prefix('ℝ') {
        Some(s) => (false, s),
        None => (true, set.strip_prefix('ℂ')?),
    };
    let (rows, cols) = size.strip_prefix("^(")?.strip_suffix(')')?.split_once('×')?;
    let letter = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '{' | '}' | '_')) && !name.starts_with(|c: char| c.is_ascii_digit());
    Some((name.to_string(), Shape { rows: rows.parse().ok().filter(|n| *n > 0)?, cols: cols.parse().ok().filter(|n| *n > 0)?, complex })).filter(|_| letter)
}

/// `U^(T)U=I`・`UU^(T)=I`・`U^(∗)U=I_2`・`I=U^(T)U` の文字と、行の方か・共役も取るか・書いてある次数
fn orthonormal(text: &str) -> Option<(String, bool, bool, Option<usize>)> {
    let t = squeezed(text);
    let (a, b) = t.split_once('=')?;
    let unit = |s: &str| -> Option<Option<usize>> {
        let s = s.replace(['{', '}'], "");
        if matches!(s.as_str(), "I" | "E") {
            return Some(None);
        }
        s.strip_prefix("I_").or_else(|| s.strip_prefix("E_")).and_then(|d| d.trim_matches(['(', ')']).parse().ok()).map(Some)
    };
    let (left, size) = match (unit(b), unit(a)) {
        (Some(n), _) => (a, n),
        (None, Some(n)) => (b, n),
        _ => return None,
    };
    for (mark, conjugate) in [("^(T)", false), ("^(∗)", true), ("^(†)", true)] {
        if let Some((x, y)) = left.split_once(mark) {
            let y = y.trim_start_matches('*');
            if y.is_empty() {
                // UUᵀ
                let half = x.replace('*', "");
                let n = half.chars().count();
                let (p, q): (String, String) = (half.chars().take(n / 2).collect(), half.chars().skip(n / 2).collect());
                return (n > 0 && p == q).then_some((p, true, conjugate, size));
            }
            return (x == y && !x.is_empty()).then(|| (x.to_string(), false, conjugate, size));
        }
    }
    None
}

/// 大きさと等式から、全体を決める。実数でない行列の $U^\top U=I$ は、正規直交でないので読まない
fn frames(shape: &Shape, turned: bool, conjugate: bool, size: Option<usize>) -> Option<Frames> {
    let (n, k) = if turned { (shape.cols, shape.rows) } else { (shape.rows, shape.cols) };
    if shape.complex && !conjugate || size.is_some_and(|s| s != k) {
        return None;
    }
    Some(Frames { n, k, complex: shape.complex, turned, special: false })
}

/// `宣言, 等式` か、集合 `⦃U∣(U∈…)∧(U^(T)U=I)⦄` の中身
fn pair(first: &str, second: &str) -> Option<(String, Frames)> {
    let (name, shape) = declared(first)?;
    let (u, turned, conjugate, size) = orthonormal(second)?;
    (u == name).then(|| frames(&shape, turned, conjugate, size).map(|f| (name, f)))?
}

/// 集合の文
fn set(text: &str) -> Option<(String, Frames)> {
    let t = squeezed(text);
    if let Some(inner) = t.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')) {
        let (name, cond) = inner.split_once('∣')?;
        let parts = crate::views::split_outside(cond, '∧')?;
        let bare = |p: &str| p.strip_prefix('(').and_then(|p| p.strip_suffix(')')).unwrap_or(p).to_string();
        let [a, b] = parts.as_slice() else { return None };
        return pair(&bare(&a.text), &bare(&b.text)).filter(|(n, _)| n == name);
    }
    let plain = t.replace(['{', '}'], "");
    let group = |head: &str| plain.strip_prefix(head)?.strip_prefix('(')?.strip_suffix(')')?.parse::<usize>().ok().filter(|n| *n > 0);
    for (head, complex, special) in [("SO", false, true), ("SU", true, true), ("O", false, false), ("U", true, false)] {
        if let Some(n) = group(head) {
            return Some((head.into(), Frames { n, k: n, complex, turned: false, special }));
        }
    }
    // V_2(ℝ^(4))
    let (k, space) = plain.strip_prefix("V_")?.split_once('(')?;
    let k: usize = k.parse().ok().filter(|k| *k > 0)?;
    let space = space.strip_suffix(')')?;
    let (complex, n) = match space.strip_prefix("ℝ^") {
        Some(n) => (false, n),
        None => (true, space.strip_prefix("ℂ^")?),
    };
    let n: usize = n.trim_matches(['(', ')']).parse().ok()?;
    Some(("V".into(), Frames { n, k, complex, turned: false, special: false }))
}

/// 答えの印の行。値の決まった名前の行・読む形でない行なら None
fn answered(row: &str, lines: &[&str], params: &Params) -> Option<String> {
    let undecided = |n: &str| {
        let n = crate::views::unwritten(n);
        !params.contains_key(&n) && !lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(n.as_str()))
    };
    let said = |kind: String| crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() });
    // dim {…}・dim {…} = 5
    if let Some(rest) = row.strip_prefix("@dim") {
        // 自分で決めた O(3)・V は、その名前
        let own = |head: char| !undecided(&head.to_string());
        let (body, claim) = match rest.rsplit_once('=').filter(|(_, r)| !r.contains(['⦄', ')'])) {
            Some((b, c)) => (b, Some(c.trim().parse::<usize>().ok()?)),
            None => (rest, None),
        };
        let (_, f) = set(body)?;
        let head = squeezed(body).chars().find(|c| c.is_alphabetic());
        if !squeezed(body).starts_with('⦃') && head.is_some_and(own) {
            return None;
        }
        let real = if f.complex { "（実の次元）" } else { "" };
        let Some(d) = f.dimension() else { return Some(said(f.told("U"))) };
        return Some(said(match claim {
            None => format!("値 {d}（{} の次元{real}: {}）", f.name(), f.sum()),
            Some(c) if c == d => format!("成り立つ（真）（{} の次元{real}: {}）", f.name(), f.sum()),
            Some(_) => format!("成り立たない（偽）（{} の次元{real}は {d}: {}）", f.name(), f.sum()),
        }));
    }
    if row.contains('⦃') {
        let (n, f) = set(row)?;
        return Some(said(format!("行列の集合: {}", f.told(&n))));
    }
    let parts = crate::views::split_args(row)?;
    if let [a, b] = parts.as_slice() {
        if let (Some((n, s)), Some((u, turned, _, Some(size)))) = (declared(&a.text), orthonormal(&b.text)) {
            let own = if turned { s.rows } else { s.cols };
            if n == u && size != own && undecided(&n) {
                let face = crate::expand::screen_name(&n);
                return Some(said(format!("空集合（{face} の大きさから、左辺は {own} 次の行列なので、{size} 次の単位行列とは等しくなりません）")));
            }
        }
    }
    let (name, f) = match parts.as_slice() {
        [a, b] => pair(&a.text, &b.text).or_else(|| pair(&b.text, &a.text))?,
        [one] => {
            let near = |f: &dyn Fn(&str) -> Option<(String, Frames)>| lines.iter().find_map(|l| f(l));
            match declared(&one.text) {
                Some(_) => near(&|l| pair(&one.text, l))?,
                None => near(&|l| pair(l, &one.text))?,
            }
        }
        _ => return None,
    };
    undecided(&name).then(|| said(f.told(&name)))
}

/// 大きさだけの行 $U\in\mathbb R^{4\times2}$（値の決まっていない U）を、ほかの行を読む一覧から外す（集合の名前と読まれて、誤りになる）。
/// 実数の行列の宣言は、$U^\top U=I$ だけから出る形の行のほかでは残す（どの行列でもの文にする。`matrix_letters.rs`。$U^\top U=I$ の行は、その仮定）。
/// 複素数の正方でない行列は、$U^\top$・$\det U$ を使う行では $U^\top U=I$ の行も外す（正方の直交行列と読むと、$UU^\top x=x$ まで真になる）
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if !src.contains(['×', '∈']) && !rows.iter().any(|r| r.contains(['×', '@'])) {
        return None;
    }
    let row = rows.first()?.trim().to_string();
    let lines: Vec<&str> = src.lines().map(str::trim).filter(|l| *l != row).collect();
    if let Some(mark) = answered(&row, &lines, params) {
        let out = src.lines().map(|l| if l.trim() == row { mark.as_str() } else { l }).filter(|l| declared(l).is_none()).collect::<Vec<_>>().join("\n");
        rows[0] = mark;
        return Some(out);
    }
    let fixed = |n: &str| {
        let n = crate::views::unwritten(n);
        params.contains_key(&n) || lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(n.as_str()))
    };
    let sizes: Vec<(String, Shape)> = lines.iter().filter_map(|l| declared(l)).filter(|(n, _)| !fixed(n)).collect();
    if sizes.is_empty() {
        return None;
    }
    // ‖Ux‖ = ‖x‖ のように、UᵀU = I だけから出る形の行には残す
    let isometric = |n: &str| {
        let t = squeezed(&row).replace(&format!("{n}^(T){n}"), "");
        !t.contains(&format!("{n}^")) && !t.contains(&format!("{n}{n}")) && !["@det", "@tr", "@rank", "@inv"].iter().any(|w| t.contains(w))
    };
    // 正規直交を仮定した文字
    let assumed = |n: &str| lines.iter().any(|l| orthonormal(l).is_some_and(|o| o.0 == n));
    // 「どの行列でも」の文にする宣言
    let general = |n: &str, s: &Shape| !s.complex && (!assumed(n) || s.rows != s.cols && !isometric(n));
    let uneven = |l: &str| orthonormal(l).is_some_and(|o| sizes.iter().any(|(n, s)| *n == o.0 && s.rows != s.cols && !general(n, s)) && !isometric(&o.0));
    let kept: Vec<&str> = src.lines().filter(|l| l.trim() == row || !(declared(l).is_some_and(|d| !fixed(&d.0) && !general(&d.0, &d.1)) || uneven(l))).collect();
    Some(kept.join("\n"))
}
