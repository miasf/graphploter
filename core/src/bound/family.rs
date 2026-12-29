//! 式の族（文書 26 の SN10・D3）: 区切りの左が方程式・不等式の集合 {φ ∣ ψ} は、ψ が宣言した文字 a の全部の値についての図形の和。
//! 読んですぐに {(x, y) ∣ ∃a (φ ∧ ψ)} に直すので、描き方・所属は ∃ の道（SN7）のまま。
//!
//! - 座標は、表示が 2D なら (x, y)、3D か φ・ψ に z があれば (x, y, z)。`点 ∈ {φ ∣ ψ}` の族は、点の成分の数に合わせる
//! - 族の文字は 2.1 の決まり 1（条件が宣言した名前）だけ。同じ名前のスライダーがあっても族の文字。条件だけに出るスライダーはスライダーのまま
//! - a ∈ S は ∃ の範囲にする（`@exists(a∈S)` と書いた行と同じ式になる）

use super::{declared, declared_elements, ranged};
use crate::equation::coord_index;
use crate::eval::Params;
use crate::parser::{Constant, Expr, Formula, SetE};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! {
    /// 読んでいる行のスライダーの名前（[`sliders`]）
    static SLIDERS: RefCell<Rc<Vec<String>>> = RefCell::default();
    /// ∈ の左の点の成分の数（[`beside`]）
    static POINT: Cell<Option<usize>> = const { Cell::new(None) };
    /// 読んだ族: 条件の字句の位置 [from, to) と文字
    static READ: RefCell<Vec<(usize, usize, Vec<String>)>> = const { RefCell::new(Vec::new()) };
    /// 直前に読んだ式の中の族の説明（[`finish`] が作り、[`take_texts`] が取り出す）
    static TEXTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 捨てると、前の値に戻す
pub(crate) struct Restore<F: FnMut()>(F);

impl<F: FnMut()> Drop for Restore<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}

/// 戻り値を捨てるまでに読む行の、スライダーの名前
pub(crate) fn sliders(params: &Params) -> Restore<impl FnMut()> {
    let mut prev = SLIDERS.replace(Rc::new(params.keys().cloned().collect()));
    Restore(move || {
        SLIDERS.replace(std::mem::take(&mut prev));
    })
}

/// 戻り値を捨てるまでに読む族は、点 `p` の所属の右（組と点の名前なら、座標の数を合わせる）
pub(crate) fn beside(p: &Expr) -> Restore<impl FnMut()> {
    let size = |e: &Expr| if let Expr::Tuple(v) = e { Some(v.len()) } else { None };
    let n = match p {
        Expr::Var(n) => crate::expand::defined_point(n).as_ref().and_then(size),
        e => size(e),
    };
    let prev = POINT.replace(n);
    Restore(move || POINT.set(prev))
}

fn vars_of(f: &Formula) -> Vec<String> {
    let mut v = Vec::new();
    f.collect_vars(&mut v);
    v
}

/// 図形の座標（x, y, z）。ほかの座標の名前 w, … は、条件が宣言すれば族の文字
fn canvas(n: &str) -> bool {
    coord_index(n).is_some_and(|k| k < 3)
}

/// 条件 `cond` が宣言した族の文字（`shape` に出る順、条件だけの名前は後ろ）
fn letters(shape: &Formula, cond: &Formula) -> Vec<String> {
    let sliders = SLIDERS.with(|s| s.borrow().clone());
    let slider = |n: &str| sliders.iter().any(|s| s == n);
    let mut elements = vars_of(shape);
    elements.retain(|n| !canvas(n));
    let own = |n: &str| elements.iter().any(|e| e == n);
    // 図形に出ない名前（外の ⋃ の番号など）は、範囲の端として知っている名前
    let mut found = declared_elements(&elements, cond, &slider, &|n| !own(n) && !canvas(n));
    let mut also = Vec::new();
    // 端が座標の範囲 x ≤ a ≤ x + 1
    ranged(cond, &|e| !uses(e, &own), &mut also);
    also.retain(|n| own(n));
    declared(cond, &|e| !uses(e, &|v| !slider(v)), &mut also);
    for n in also {
        if !canvas(&n) && !found.contains(&n) && (own(&n) || !slider(&n)) {
            found.push(n);
        }
    }
    found.sort_by_key(|n| elements.iter().position(|e| e == n).unwrap_or(usize::MAX));
    found
}

fn uses(e: &Expr, name: &dyn Fn(&str) -> bool) -> bool {
    super::vars_of(e).iter().any(|v| name(v))
}

/// 族 {`shape` ∣ `cond`} の点の集合。`at` は条件の字句の位置。条件が宣言した文字が無ければ None
pub(crate) fn set_of(mut shape: Formula, mut cond: Formula, at: (usize, usize)) -> Option<SetE> {
    // 文字 i（{y = i x ∣ i ∈ {1, 2}}）は、条件が宣言していれば虚数単位ではない
    let letter = |e: &Expr| matches!(e, Expr::Const(Constant::I)).then(|| Expr::Var("i".into()));
    let (s, c) = (shape.rewrite_exprs(&letter), cond.rewrite_exprs(&letter));
    if c != cond && letters(&s, &c).iter().any(|n| n == "i") {
        (shape, cond) = (s, c);
    }
    let names = letters(&shape, &cond);
    if names.is_empty() {
        return None;
    }
    let mut used = vars_of(&shape);
    used.extend(vars_of(&cond));
    let highest = used.iter().filter(|n| !names.contains(n)).filter_map(|n| coord_index(n)).max().map_or(0, |k| k + 1);
    let shown = POINT.get().unwrap_or(if crate::equation::flat_view() { 2 } else { 3 });
    let dims = highest.max(shown).max(2);
    let point = Expr::Tuple((0..dims).map(|k| Expr::Var(crate::equation::coord_name(k))).collect());
    READ.with_borrow_mut(|r| r.push((at.0, at.1, names.clone())));
    Some(SetE::Builder { point, cond: Box::new(quantify(names, shape, cond)) })
}

/// ∃names (shape ∧ cond)。a ∈ S は ∃ の範囲にし、S がほかの文字を使えば、その文字の ∃ を外に置く
fn quantify(names: Vec<String>, shape: Formula, cond: Formula) -> Formula {
    let mut parts = Vec::new();
    conjuncts(cond, &mut parts);
    let mut ranges: Vec<(String, Option<SetE>)> = names.into_iter().map(|n| (n, None)).collect();
    parts.retain(|part| match part {
        Formula::In(Expr::Var(v), set) => match ranges.iter_mut().find(|(n, r)| n == v && r.is_none()) {
            Some((_, r)) => {
                *r = Some(set.clone());
                false
            }
            None => true,
        },
        // 組 (a, b) ∈ A × B は、文字ごとの範囲
        Formula::In(Expr::Tuple(items), SetE::Product(sets)) if items.len() == sets.len() => {
            let at: Vec<usize> = items.iter().filter_map(|e| ranges.iter().position(|(n, r)| r.is_none() && matches!(e, Expr::Var(v) if v == n))).collect();
            let split = at.len() == items.len() && (0..at.len()).all(|k| !at[..k].contains(&at[k]));
            if split {
                at.iter().zip(sets).for_each(|(&k, s)| ranges[k].1 = Some(s.clone()));
            }
            !split
        }
        _ => true,
    });
    // 外から内の順
    let mut order: Vec<(String, Option<SetE>)> = Vec::new();
    while !ranges.is_empty() {
        let free = |k: usize| {
            let Some(set) = &ranges[k].1 else { return true };
            let used = vars_of(&Formula::Set(set.clone()));
            !ranges.iter().any(|(n, _)| used.contains(n))
        };
        let k = (0..ranges.len()).find(|&k| free(k)).unwrap_or(0);
        let (n, set) = if free(k) {
            ranges.remove(k)
        } else {
            // 互いの範囲を使い合う（a ∈ [0, b], b ∈ [0, a]）なら、条件のまま
            let (n, set) = ranges.remove(k);
            parts.extend(set.map(|s| Formula::In(Expr::Var(n.clone()), s)));
            (n, None)
        };
        order.push((n, set));
    }
    let body = if parts.is_empty() {
        shape
    } else {
        parts.insert(0, shape);
        Formula::And(parts)
    };
    order.into_iter().rev().fold(body, |body, (var, range)| Formula::Quant { exists: true, var, range: range.map(Box::new), body: Box::new(body) })
}

fn conjuncts(f: Formula, out: &mut Vec<Formula>) {
    match f {
        Formula::And(v) => v.into_iter().for_each(|g| conjuncts(g, out)),
        Formula::True => {}
        f => out.push(f),
    }
}

/// 論理式・集合を 1 つ読む前に呼ぶ
pub(crate) fn begin() {
    READ.take();
    TEXTS.take();
}

/// 読み終わったら呼ぶ: 読んだ族の説明「a ∈ [1, 2] のすべての和」を作る。`src` は読んだ文
pub(crate) fn finish(src: &str) {
    let chars: Vec<char> = src.chars().collect();
    for (from, to, names) in READ.take() {
        let cond = chars.get(from..to).map(|c| written(&c.iter().collect::<String>())).unwrap_or_default();
        // 長い並び {0, 1, …, 200} は、文字の名前だけ
        let what = if cond.is_empty() || cond.chars().count() > 60 { names.join(", ") } else { cond };
        let text = format!("{what} のすべての和");
        TEXTS.with_borrow_mut(|t| {
            if !t.contains(&text) {
                t.push(text);
            }
        });
    }
}

/// 直前に読んだ式の中の、族の説明
pub(crate) fn take_texts() -> Vec<String> {
    TEXTS.take()
}

/// 伸ばした数の集合を条件で書き直した文 `⦃k∣(((k-(1))/(2))∈ℤ)⦄`（`views/numbers/scaled.rs`）を、書いた形 2ℤ + 1 に
fn unstretched(src: &str) -> String {
    const HEAD: &str = "⦃k∣(((k-(";
    let read = |rest: &str| -> Option<(String, usize)> {
        let chars: Vec<char> = rest.chars().collect();
        // `(b))/(a))∈ℤ)⦄`: 開き括弧から
        let open = HEAD.chars().count() - 1;
        let b = crate::views::matching(&chars, open)?;
        if chars.get(b + 1..b + 4)? != [')', '/', '('] {
            return None;
        }
        let a = crate::views::matching(&chars, b + 3)?;
        let [')', '∈', set @ ('ℤ' | 'ℕ'), ')', '⦄'] = chars.get(a + 1..a + 6)? else { return None };
        let text = |from: usize, to: usize| chars[from..to].iter().collect::<String>();
        let shift = text(open + 1, b);
        let tail = if shift == "0" { String::new() } else { format!("+{shift}") };
        Some((format!("{}{set}{tail}", text(b + 4, a)), a + 6))
    };
    let mut out = String::new();
    let mut rest = src;
    while let Some(at) = rest.find(HEAD) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let (text, used) = read(rest).unwrap_or((HEAD.into(), HEAD.chars().count()));
        out.push_str(&text);
        rest = rest.char_indices().nth(used).map_or("", |(k, _)| &rest[k..]);
    }
    out + rest
}

/// 計算エンジンの文を、読みやすい記号に（`1<=r<=2pi` → 1 ≤ r ≤ 2π、`a∈⦃0,1⦄` → a ∈ {0, 1}）
fn written(src: &str) -> String {
    let mut s = unstretched(src).replace("<=", "≤").replace(">=", "≥").replace('⦃', "{").replace('⦄', "}");
    // |c|（中に括弧の無いもの）
    let mut from = 0;
    while let Some(at) = s[from..].find("abs(").map(|k| k + from) {
        let inside = at + 4;
        match s[inside..].find(['(', ')']).map(|k| k + inside) {
            Some(end) if s[end..].starts_with(')') => {
                let inner = s[inside..end].trim().to_string();
                s.replace_range(at..=end, &format!("|{inner}|"));
                from = at;
            }
            _ => from = inside,
        }
    }
    // 分数 ((1)/(2)) と指数 b^(2)（中に括弧の無いもの）の括弧
    let plain = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_alphanumeric());
    let mut from = 0;
    while let Some(at) = s[from..].find("((").map(|k| k + from) {
        let parts = s[at + 2..].split_once(")/(").and_then(|(a, r)| r.split_once("))").map(|(b, _)| (a.to_string(), b.to_string())));
        match parts.filter(|(a, b)| plain(a) && plain(b)) {
            Some((a, b)) => s.replace_range(at..at + a.len() + b.len() + 7, &format!("{a}/{b}")),
            None => from = at + 1,
        }
    }
    let mut from = 0;
    while let Some(at) = s[from..].find("^(").map(|k| k + from) {
        match s[at + 2..].split_once(')').map(|(a, _)| a.to_string()).filter(|a| plain(a) && a.chars().count() == 1) {
            Some(a) => s.replace_range(at..at + a.len() + 3, &format!("^{a}")),
            None => from = at + 2,
        }
    }
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        let word = |w: &str| {
            let end = k + w.chars().count();
            let letter = |i: usize| chars.get(i).is_some_and(|c| c.is_ascii_alphabetic());
            chars[k..].iter().take(w.len()).copied().eq(w.chars()) && !letter(end) && (k == 0 || !letter(k - 1))
        };
        if word("pi") || word("theta") {
            let (sign, len) = if c == 'p' { ('π', 2) } else { ('θ', 5) };
            // 2 pi は 2π
            if out.ends_with(' ') && out.trim_end().ends_with(|c: char| c.is_ascii_digit()) {
                out.truncate(out.trim_end().len());
            }
            out.push(sign);
            k += len;
            continue;
        }
        match c {
            '<' | '>' | '≤' | '≥' | '=' | '≠' | '∈' | '∉' | '∧' | '∨' | '∪' | '∩' | '∖' | '×' => out.extend([' ', c, ' ']),
            ',' => out.push_str(", "),
            c => out.push(c),
        }
        k += 1;
    }
    let spaced = out.split_whitespace().collect::<Vec<_>>().join(" ");
    spaced.replace(" ,", ",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_formula;

    #[test]
    fn a_family_is_an_exists() {
        crate::equation::set_flat_view(true);
        for (family, exists) in [
            ("⦃y=a x∣a∈[1,2]⦄", "⦃(x,y)∣@exists(a∈[1,2]) y=a x⦄"),
            ("⦃y=a x∣1<=a<=2⦄", "⦃(x,y)∣@exists(a) (y=a x∧1<=a<=2)⦄"),
            ("⦃y=a x+b∣(a,b)∈[0,1]×ℤ⦄", "⦃(x,y)∣@exists(a∈[0,1]) @exists(b∈ℤ) y=a x+b⦄"),
            // b の範囲が a を使うので、a が外
            ("⦃y=b x+a∣b∈[0,a],a∈[0,1]⦄", "⦃(x,y)∣@exists(a∈[0,1]) @exists(b∈[0,a]) y=b x+a⦄"),
            ("⦃z=c∣c∈⦃1⦄⦄", "⦃(x,y,z)∣@exists(c∈⦃1⦄) z=c⦄"),
        ] {
            let plain = |s: &str| strip(parse_formula(s, &[]).unwrap());
            assert_eq!(plain(family), plain(exists), "{family}");
        }
        crate::equation::set_flat_view(false);
        // 3D 表示では (x, y, z)。点の所属の右は、点の成分の数
        assert_eq!(strip(parse_formula("⦃y=a∣a∈[0,1]⦄", &[]).unwrap()), strip(parse_formula("⦃(x,y,z)∣@exists(a∈[0,1]) y=a⦄", &[]).unwrap()));
        let Formula::In(_, SetE::Builder { point: Expr::Tuple(v), .. }) = parse_formula("(1,2)∈⦃y=a∣a∈[0,1]⦄", &[]).unwrap() else { panic!() };
        assert_eq!(v.len(), 2);
    }

    /// 字句の位置を消す（文の書き方で変わる）
    fn strip(f: Formula) -> Formula {
        move_positions(&f, &|_| 0)
    }

    fn move_positions(f: &Formula, to: &dyn Fn(usize) -> usize) -> Formula {
        match f {
            Formula::Chain(c) => Formula::Chain(crate::parser::Chain { pos: c.pos.iter().map(|&p| to(p)).collect(), ..c.clone() }),
            Formula::And(v) => Formula::And(v.iter().map(|g| move_positions(g, to)).collect()),
            Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(move_positions(body, to)) },
            Formula::Set(SetE::Builder { point, cond }) => Formula::Set(SetE::Builder { point: point.clone(), cond: Box::new(move_positions(cond, to)) }),
            f => f.clone(),
        }
    }

    /// 族の文字と、スライダー・座標
    #[test]
    fn letters_of_a_family() {
        let read = |shape: &str, cond: &str, names: &[&str]| {
            let params: Params = names.iter().map(|n| (n.to_string(), num_complex::Complex64::new(1.0, 0.0))).collect();
            let _s = sliders(&params);
            letters(&parse_formula(shape, &[]).unwrap(), &parse_formula(cond, &[]).unwrap()).join(",")
        };
        assert_eq!(read("y=a x", "0<=a<=b", &["a", "b"]), "a");
        assert_eq!(read("y=a x", "0<=a<=b,b>0", &["b"]), "a");
        assert_eq!(read("y=a x", "a=b^2,b∈[0,1]", &[]), "a,b");
        assert_eq!(read("y=a x+b", "a∈[0,1]", &["b"]), "a");
        assert_eq!(read("y=a x+b", "b>=0,a∈[0,1]", &["b"]), "a,b");
        assert_eq!(read("y=a x", "x>=0", &["a"]), "");
        assert_eq!(read("y=a", "x<=a<=x+1", &[]), "a");
        assert_eq!(read("y=w x", "w∈[0,1]", &[]), "w");
        assert_eq!(read("y=a x", "n<=a<=n+1", &[]), "a");
    }

    #[test]
    fn texts() {
        assert_eq!(written("1<=r<=2pi"), "1 ≤ r ≤ 2π");
        assert_eq!(written("0<=a<2 pi"), "0 ≤ a < 2π");
        assert_eq!(written("a∈[((1)/(2)),b^(2)]"), "a ∈ [1/2, b^2]");
        assert_eq!(written("k∈⦃0,3⦄"), "k ∈ {0, 3}");
        assert_eq!(written("abs(c)<1"), "|c| < 1");
        assert_eq!(written(" a∈[1,2] , b > 0"), "a ∈ [1, 2], b > 0");
    }
}
