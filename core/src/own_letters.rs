//! 組み込みの記号と同じ字の、自分の関数 $\pi(x,y)=x$・$\Gamma(t)=(\cos t,\sin t)$・$\zeta(x)=x+1$・$e(t)=\dots$・$\delta(x,y)=\dots$。
//!
//! 定義の行があれば、その字の呼び出しを、ふつうの関数の名前（`{pi}`・`{Gamma}`・…）に書き直す。この後の道（像・所属・厳密値）は、
//! 自分で付けた名前の関数として読むので、ここだけが字の読み分けを知っている。入口は [`crate::generic::install`]。
//!
//! - **組み込みの関数**（Γ・ζ・δ）は、もともと括弧の前にしか書かないので、定義の行があればどれも自分の関数
//! - **定数**（π・e・i）は、括弧の中が次のどれかのときだけ自分の関数。ほかは今までどおり定数（$2\pi$・$\sin\pi$・$\pi(r+1)$）
//!   - 引数の数が合う $\pi(1,2)$
//!   - 集合か点が 1 つ $\pi(A)$・$\pi(A\setminus B)$・$\pi(P)$・$\pi^{-1}(\{3\})$・$\pi[A]$
//!   - 微分 $\pi'(t)$・合成 $\pi\circ f$
//! - 右辺が引数を使わない $\pi(x)=3$・$\Gamma(x)=6$ は、定義でなく、今までどおり方程式。自分自身を使う $\Gamma(x)=x\Gamma(x-1)$ も
//! - どちらに読んだかは、行の説明に書く（[`Opened::notes`]）
//!
//! i を番号に使う行（$\sum_{i=1}^n$・$\{(i,0)\mid i\in\dots\}$・$c(i,j)=\dots$）の i は、どちらでもない。
//! 引数が 2 つの $e(p,q)=\dots$ の書き直しは、前からある `generic/edges.rs`。ψ は解析器（`parser.rs` の `PSI`）。

use std::collections::BTreeSet;

use crate::eval::Params;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};

mod permuted;

/// 読み分ける字
struct Letter {
    tok: Tok,
    /// 書き直した名前（計算エンジンの名前。文には `{…}` で書く）
    name: &'static str,
    /// 画面に出す字
    face: &'static str,
    /// 組み込みの意味
    what: &'static str,
}

const LETTERS: [Letter; 6] = [
    Letter { tok: Tok::Const(Constant::Pi), name: "pi", face: "π", what: "円周率" },
    Letter { tok: Tok::Const(Constant::E), name: "eǀ", face: "e", what: "自然対数の底" },
    Letter { tok: Tok::Const(Constant::I), name: "iǀ", face: "i", what: "虚数単位" },
    Letter { tok: Tok::Func(Func::Gamma), name: "Gamma", face: "Γ", what: "ガンマ関数" },
    Letter { tok: Tok::Func(Func::Zeta), name: "zeta", face: "ζ", what: "ゼータ関数" },
    Letter { tok: Tok::Func(Func::Dirac), name: "delta", face: "δ", what: "ディラックのデルタ関数" },
];

/// 書き直した名前の、画面に出す字。番号の付いた射影 π₁ も
pub(crate) fn face(name: &str) -> Option<String> {
    let numbered = name.strip_prefix("pi").filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    numbered.map(|d| format!("π_{d}")).or_else(|| LETTERS.iter().find(|l| l.name == name).map(|l| l.face.to_string()))
}

/// 説明の文の中の `{pi}`・`{pi}_1`・`{Gamma}` を、画面に出す字に
pub(crate) fn plain(text: &str) -> String {
    let mut out = text.to_string();
    for l in &LETTERS {
        let name = format!("{{{}}}", l.name);
        if out.contains(&name) {
            out = out.replace(&format!("{name} "), l.face).replace(&name, l.face);
        }
    }
    out
}

impl Letter {
    fn constant(&self) -> bool {
        matches!(self.tok, Tok::Const(_))
    }
}

/// 定義の行で決めた字と、引数の数
struct Own {
    letter: &'static Letter,
    arity: usize,
    /// 引数の文「x, y」
    args: String,
}

/// 書き直した一覧と、これから読む行に付ける説明
pub(crate) struct Opened {
    pub src: String,
    pub notes: Vec<String>,
}

/// 式の一覧 `src` と、これから読む行 `rows` を書き直す（読み分ける字の定義の行が無ければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<Opened> {
    // 置換の名前の π は、関数の π(x)=… より先に
    if let Some(mut o) = permuted::open(src, rows) {
        if let Some(more) = functions(&o.src, rows, params) {
            o.src = more.src;
            o.notes.extend(more.notes);
        }
        return Some(o);
    }
    functions(src, rows, params)
}

/// [`open`] の、自分の関数
fn functions(src: &str, rows: &mut [String], params: &Params) -> Option<Opened> {
    // 全部の行で呼ばれるので、字の並びだけで早く返す
    let candidate = |l: &str| {
        let l = l.trim_start();
        ["pi", "π", "e(", "e (", "i(", "i (", "gamma", "Γ", "zeta", "ζ", "dirac"].iter().any(|h| l.starts_with(h)) && l.contains('(') && l.contains('=')
    };
    if !src.lines().chain(rows.iter().map(String::as_str)).any(candidate) {
        return None;
    }
    let lines: Vec<&str> = src.lines().chain(rows.iter().map(String::as_str)).collect();
    let shaped = Shaped::read(&lines);
    let mut own: Vec<Own> = Vec::new();
    for l in lines.iter().filter(|l| candidate(l)) {
        if let Some(o) = Scan::new(l).and_then(|s| head(&s, &shaped, params)) {
            if !own.iter().any(|w| w.letter.name == o.letter.name) && !standard(l, &o, params) {
                own.push(o);
            }
        }
    }
    if own.is_empty() {
        return None;
    }
    let src = src.lines().map(|l| rewritten(l, &own, &shaped).map_or(l.to_string(), |r| r.0)).collect::<Vec<_>>().join("\n");
    let mut notes = Vec::new();
    for r in rows.iter_mut() {
        let defines = Scan::new(r).and_then(|s| head(&s, &shaped, params)).map(|o| o.letter.name);
        let Some((text, seen)) = rewritten(r, &own, &shaped) else { continue };
        *r = text;
        for (o, seen) in own.iter().zip(seen) {
            notes.extend(note(o, seen, defines == Some(o.letter.name)));
        }
    }
    Some(Opened { src, notes })
}

/// 組み込みの関数の定義の式そのもの $\Gamma(s)=\int_0^\infty t^{s-1}e^{-t}dt$・$\zeta(s)=\sum n^{-s}$ か（右辺が組み込みの関数と同じ値）。
/// 同じなら自分の関数でなく、組み込みの関数についての等式として読む
fn standard(row: &str, o: &Own, params: &Params) -> bool {
    let func = match o.letter.tok {
        Tok::Func(f @ (Func::Gamma | Func::Zeta)) if o.arity == 1 => f,
        _ => return false,
    };
    let Some((_, right)) = row.split_once('=') else { return false };
    // 計算の要る式だけ（ζ(x)=x+1 の型の定義は、値を見ずに自分の関数）
    if !["@int(", "@sum(", "@prod(", "@lim(", "@sumset(", "@prodset(", "!"].iter().any(|w| right.contains(w)) {
        return false;
    }
    let Ok(right) = crate::parser::parse(right) else { return false };
    let arg = o.args.trim().to_string();
    [2.5, 4.0].iter().all(|v| {
        let mut at = params.clone();
        at.insert(arg.clone(), num_complex::Complex64::new(*v, 0.0));
        let own = crate::parser::Expr::Call(func, vec![crate::parser::Expr::Num(*v)]);
        let of = |e: &crate::parser::Expr| crate::discrete::letters::number(e, &at).map(|n| n.0);
        of(&right).zip(of(&own)).is_some_and(|(a, b)| (a - b).abs() < 1e-5 * b.abs())
    })
}

/// 行の中で、自分の関数と読んだか・定数と読んだか
#[derive(Clone, Copy, Default)]
struct Seen {
    call: bool,
    constant: bool,
}

/// 行の説明
fn note(o: &Own, seen: Seen, defines: bool) -> Option<String> {
    let (c, what) = (o.letter.face, o.letter.what);
    let kind = if o.arity > 1 { "写像" } else { "関数" };
    if defines {
        return Some(if o.letter.constant() {
            format!("{what}の {c} と同じ字です。{c}(…) は、中が引数 {} 個か、集合・点のときにこの{kind}、ほかの {c} は{what}と読みます", o.arity)
        } else {
            format!("組み込みの{what} {c} と同じ字です。ここで決めた {c} を使います")
        });
    }
    let call = format!("{c} は、自分で決めた{kind} {c}({}) です", o.args);
    match (seen.call, seen.constant) {
        (true, true) => Some(format!("{call}。括弧の付かない {c} は{what}です")),
        (true, false) => Some(format!("{call}（{what}ではありません）")),
        // i を使う行は多い（1+2i）。写像と読んだ行だけに言う
        (false, true) if c == "i" => None,
        (false, true) => Some(format!("{c} は{what}と読みました（自分で決めた{kind} {c}({}) ではありません）", o.args)),
        (false, false) => None,
    }
}

/// 定義の行 `字(文字, …)=右辺` なら、その字と引数。右辺が引数を使わない・自分自身を使う行は、定義ではない
fn head(s: &Scan, shaped: &Shaped, params: &Params) -> Option<Own> {
    let letter = LETTERS.iter().find(|l| Some(&l.tok) == s.tok(0))?;
    if s.tok(1) != Some(&Tok::LParen) || params.contains_key(letter.name) {
        return None;
    }
    let close = s.close(1)?;
    let mut args: Vec<String> = Vec::new();
    for k in 2..close {
        match (k % 2, s.tok(k)?) {
            (0, Tok::Var(v)) if !args.contains(v) => args.push(v.clone()),
            (1, Tok::Comma) => {}
            _ => return None,
        }
    }
    // コンマで終わる・空の括弧
    if args.is_empty() || close != 2 * args.len() + 1 || s.tok(close + 1) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    // 2 つの点の間の値 e(p,q)=…（generic/edges.rs）
    if letter.name == "eǀ" && args.len() == 2 {
        return None;
    }
    let from = close + 2;
    let end = s.len_tokens();
    let uses = args.iter().any(|a| s.uses(a).any(|k| k >= from));
    let outside_relation = (from..end).any(|k| matches!(s.tok(k), Some(Tok::Rel(Rel::Eq))) && s.around(k).is_empty());
    let itself = (from..end).any(|k| s.tok(k) == Some(&letter.tok) && (!letter.constant() || called(s, k, args.len(), shaped, &BTreeSet::new())));
    // 定義の式のままの $\Gamma(s)=\int_0^\infty t^{s-1}e^{-t}dt$・$\zeta(s)=\sum_{n=1}^\infty n^{-s}$ は、組み込みの関数についての等式
    let standard = matches!(letter.name, "Gamma" | "zeta") && args.len() == 1 && ["@int(", "@sum(", "@prod("].iter().any(|w| s.from(from).contains(w)) && s.from(from).contains('∞');
    if !uses || itself || outside_relation || standard {
        return None;
    }
    let faces = args.iter().map(|a| crate::expand::screen_name(a)).collect::<Vec<_>>().join(", ");
    Some(Own { letter, arity: args.len(), args: faces })
}

/// 行の中の字を書き直した文と、字ごとの読み。どの字も無ければ None
fn rewritten(line: &str, own: &[Own], shaped: &Shaped) -> Option<(String, Vec<Seen>)> {
    let s = Scan::new(line)?;
    let mut seen = vec![Seen::default(); own.len()];
    let mut out = String::new();
    let mut from = 0;
    let mut found = false;
    let local = shaped.bound_points(&s);
    let index = counts_with_i(&s);
    for k in 0..s.len_tokens() {
        let Some(j) = own.iter().position(|o| Some(&o.letter.tok) == s.tok(k)) else { continue };
        if index && own[j].letter.face == "i" {
            continue;
        }
        found = true;
        if own[j].letter.constant() && !called(&s, k, own[j].arity, shaped, &local) {
            seen[j].constant = true;
            continue;
        }
        seen[j].call = true;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{{{}}}", own[j].letter.name));
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    found.then_some((out, seen))
}

/// 行が i を番号（束縛の文字・定義の仮引数）に使うか
fn counts_with_i(s: &Scan) -> bool {
    let i = Tok::Const(Constant::I);
    let head = if matches!(s.tok(0), Some(Tok::Var(_))) && s.tok(1) == Some(&Tok::LParen) { s.close(1).filter(|c| s.tok(c + 1) == Some(&Tok::Rel(Rel::Eq))) } else { None };
    (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&i)).any(|k| {
        let binder = k > 1 && s.tok(k - 1) == Some(&Tok::LParen) && matches!(s.tok(k - 2), Some(Tok::Op(_))) && matches!(s.tok(k + 1), Some(Tok::Comma | Tok::Semi));
        binder || s.tok(k + 1) == Some(&Tok::Sym('∈')) || head.is_some_and(|c| k < c)
    })
}

/// 字句 `k` の定数の字が、引数 `arity` 個の自分の関数の呼び出しか。`local` は、この行が束縛する点の文字
fn called(s: &Scan, k: usize, arity: usize, shaped: &Shaped, local: &BTreeSet<String>) -> bool {
    // 合成 π∘f・g∘π
    if s.tok(k + 1) == Some(&Tok::Compose) || k > 0 && s.tok(k - 1) == Some(&Tok::Compose) {
        return true;
    }
    // 微分 π'(t)
    let open = s.after_primes(k);
    if open > k + 1 {
        return s.tok(open) == Some(&Tok::LParen);
    }
    // 逆像 π^(-1)(B)
    let inverse = [Tok::Caret, Tok::LParen, Tok::Minus, Tok::Num(1.0), Tok::RParen].iter().enumerate().all(|(j, t)| s.tok(k + 1 + j) == Some(t));
    let open = if inverse { k + 6 } else { k + 1 };
    if !matches!(s.tok(open), Some(Tok::LParen | Tok::LBracket)) {
        return false;
    }
    let Some(close) = s.close(open) else { return false };
    let args = s.arguments(open, close).len();
    let formed = args == 1 && shaped.at(s, open + 1, close, local);
    if inverse {
        return formed || s.tok(open) == Some(&Tok::LBracket) && args == 2;
    }
    match s.tok(open) {
        Some(Tok::LParen) => args == arity || formed,
        // 角括弧の像 π[A]。π[0,1] は、引数 1 つの関数なら区間の像
        _ => formed || arity == 1 && args == 2,
    }
}

/// 一覧の中の、集合か点の名前（値が点の関数も）と、そのうち平面・空間の点の集合の名前
#[derive(Default)]
struct Shaped {
    names: BTreeSet<String>,
    planar: BTreeSet<String>,
}

impl Shaped {
    fn read(lines: &[&str]) -> Shaped {
        // 左辺の名前と、右辺の始まりの字句
        let rows: Vec<(String, Scan, usize)> = lines
            .iter()
            .filter_map(|l| {
                let s = Scan::new(l)?;
                let Tok::Var(name) = s.tok(0)?.clone() else { return None };
                let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1)? + 1 } else { 1 };
                (s.tok(end) == Some(&Tok::Rel(Rel::Eq))).then_some((name, s, end + 1))
            })
            .collect();
        let mut out = Shaped::default();
        // ほかの名前で決めた C=A∩B・D=C もあるので、増えなくなるまで
        loop {
            let before = (out.names.len(), out.planar.len());
            for (name, s, from) in &rows {
                if out.at(s, *from, s.len_tokens(), &BTreeSet::new()) {
                    out.names.insert(name.clone());
                }
                if out.plane(s, *from, s.len_tokens()) {
                    out.planar.insert(name.clone());
                }
            }
            if before == (out.names.len(), out.planar.len()) {
                return out;
            }
        }
    }

    /// 字句 `from..to` の式が、集合か点か（数でないか）
    fn at(&self, s: &Scan, from: usize, to: usize, local: &BTreeSet<String>) -> bool {
        let known = |v: &String| self.names.contains(v) || local.contains(v);
        (from..to).any(|k| {
            let around = s.around(k);
            let inside: Vec<usize> = around.into_iter().take_while(|&o| o >= from).collect();
            let hit = match s.tok(k) {
                Some(Tok::Sym(c)) => "⦃∪∩∖△∅ℝℤℕℂℚ".contains(*c),
                Some(Tok::Var(v)) => known(v),
                // 組 (1, 2)・区間 [0, 1]（いちばん外のコンマは、引数・別の式の区切り）
                Some(Tok::Comma) => !inside.is_empty(),
                Some(Tok::Op(op)) => matches!(op.as_str(), "cl" | "interior" | "ext" | "derived" | "bigcup" | "bigcap" | "coprod"),
                _ => false,
            };
            // 大きさ・長さ・内積・成分など、数にする関数の中は数
            let number = |&o: &usize| o > from && matches!(s.tok(o - 1), Some(Tok::Func(_) | Tok::Op(_) | Tok::Var(_) | Tok::Prime | Tok::Sub)) && !matches!(s.tok(o - 1), Some(Tok::Var(v)) if known(v)) && !matches!(s.tok(o - 1), Some(Tok::Op(op)) if matches!(op.as_str(), "cl" | "interior" | "ext" | "derived" | "bigcup" | "bigcap" | "coprod"));
            // P_1・P_(2) は成分
            let component = matches!(s.tok(k), Some(Tok::Var(_))) && s.tok(k + 1) == Some(&Tok::Sub);
            hit && !component && !inside.iter().any(number)
        })
    }

    /// 字句 `from..to` が、平面・空間の点の集合か（数の集合でないか）
    fn plane(&self, s: &Scan, from: usize, to: usize) -> bool {
        (from..to).any(|k| match s.tok(k) {
            Some(Tok::Cross) => true,
            Some(Tok::Var(v)) => self.planar.contains(v),
            // {(1, 2), …}・{(x, y) ∣ …}
            Some(Tok::Sym('⦃')) if s.tok(k + 1) == Some(&Tok::LParen) => s.close(k + 1).is_some_and(|c| s.arguments(k + 1, c).len() > 1),
            // ℝ^(2)
            Some(Tok::Sym('ℝ' | 'ℤ' | 'ℕ' | 'ℚ')) => s.tok(k + 1) == Some(&Tok::Caret),
            _ => false,
        })
    }

    /// 行の中で `p∈A`（A は点の集合）と書いて束縛する文字
    fn bound_points(&self, s: &Scan) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for k in 1..s.len_tokens() {
            let (Some(Tok::Var(p)), Some(Tok::Sym('∈'))) = (s.tok(k - 1), s.tok(k)) else { continue };
            let depth = s.around(k).len();
            let stops = |j: usize| matches!(s.tok(j), Some(Tok::Comma | Tok::Sym('∧' | '∨' | '∣' | '⇒' | '⇔'))) && s.around(j).len() == depth || s.around(j).len() < depth || matches!(s.tok(j), Some(Tok::RParen | Tok::Sym('⦄'))) && s.around(j).len() == depth;
            let end = (k + 1..s.len_tokens()).find(|&j| stops(j)).unwrap_or(s.len_tokens());
            if self.plane(s, k + 1, end) {
                out.insert(p.clone());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(defs: &str, row: &str) -> String {
        let mut rows = [row.to_string()];
        open(defs, &mut rows, &Params::new());
        rows[0].clone()
    }

    #[test]
    fn a_constant_is_a_function_only_in_front_of_matching_arguments() {
        let defs = "pi (x,y)=x\nA=⦃(1,0),(2,0)⦄\nP=(3,4)\nn=3\nC=A∩A\ns(t)=(t,t^(2))";
        for row in ["pi (A)", "pi (1,2)", "pi (A∖⦃(1,0)⦄)", "pi (P)", "pi (2P)", "pi (C)", "pi (s(2))", "pi ((1,2))", "pi ^(-1)(⦃3⦄)", "pi [A]", "y=( pi ∘s)(x)", "⦃ pi (p)∣p∈A⦄"] {
            assert!(read(defs, row).contains("{pi}"), "{row}");
        }
        for row in ["sin pi", "2 pi", " pi (x+1)", " pi (n)", " pi (1,2,3)", " pi ^(2)", " pi abs(P)", " pi (abs(P))", " pi (P_1)", "⦃ pi (p)∣p∈[0,1]⦄", " pi ^(-1)(x+1)", " pi [0,1]"] {
            assert_eq!(read(defs, row), row, "{row}");
        }
    }

    #[test]
    fn an_index_i_is_not_the_function() {
        let defs = "i(x)=x^(2)";
        for row in ["@sum(i,1,3) i(i+1)", "⦃(i,0)∣i∈⦃1,2⦄⦄", "c(i,j)=i(j)", "1+2i", "i^(2)"] {
            assert_eq!(read(defs, row), row, "{row}");
        }
        assert_eq!(read(defs, "i(3)+i"), "{iǀ}(3)+i");
    }

    #[test]
    fn equations_are_not_definitions() {
        for row in ["gamma (x)=6", " pi (x)=3", " gamma (x)=x gamma (x-1)", " pi (x+1)=x", "zeta (s)=0", " pi (x,x)=x", "e(x)=1", " pi (x)= pi "] {
            assert_eq!(read("", row), row, "{row}");
        }
        for (row, new) in [("gamma (t)=t", "{Gamma}(t)=t"), (" pi (r)= pi r^(2)", " {pi}(r)= pi r^(2)"), ("e(t)=e^(t)", "{eǀ}(t)=e^(t)"), ("dirac (a,b)=a-b", "{delta}(a,b)=a-b"), ("i(x)=x^(2)", "{iǀ}(x)=x^(2)")] {
            assert_eq!(read("", row).replace("} (", "}("), new, "{row}");
        }
    }
}
