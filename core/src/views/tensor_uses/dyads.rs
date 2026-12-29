//! ベクトルどうしのテンソル積 $u\otimes v$ を、行列として使う行
//!
//! 値としての $u\otimes v$ は成分を並べたベクトル（クロネッカー積）だが、$(u\otimes v)w=u(v\cdot w)$・$\operatorname{tr}(u\otimes v)=u\cdot v$・
//! $I-2n\otimes n$・$(u\otimes v)^{\mathsf T}=v\otimes u$ では行列 $uv^{\mathsf T}$ を表す。使い方から行列と決まる行だけ `(u (v)^(T))` に直す。
//! $A=u\otimes v$ と決めた名前も、行列として使う行（$\operatorname{tr}A$・$Aw$）があれば行列にする。
//! 因子が 3 つ以上の積・行列どうしの積・状態 $\psi\otimes\phi$（行列としての使い方が無い行）はそのまま

use super::strain::letter;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 名前の種類: ベクトル・行列（一覧の宣言と定義から）
pub(super) struct Names {
    pub vectors: Vec<String>,
    pub matrices: Vec<String>,
}

/// 行列にだけ使う演算（この字句の右が行列）
const HEADS: [&str; 4] = ["tr", "det", "rank", "ker"];

/// 積 1 つ: 始まりの字句・終わりの次・行列に直した文
struct Dyad {
    from: usize,
    to: usize,
    text: String,
}

impl Names {
    /// 字句 `k` から始まるベクトル（名前か、数の組）の、終わりの次
    fn vector(&self, s: &Scan, k: usize) -> Option<usize> {
        if letter(s.tok(k)).is_some_and(|n| self.vectors.contains(&n)) {
            return (!matches!(s.tok(k + 1), Some(Tok::Sub | Tok::LParen))).then_some(k + 1);
        }
        let close = (s.tok(k) == Some(&Tok::LParen)).then(|| s.close(k)).flatten()?;
        (s.arguments(k, close).len() > 1).then_some(close + 1)
    }

    /// ベクトル 2 つだけの積 `u⊗v` の全部。ほかの形の ⊗ があれば None
    fn dyads(&self, s: &Scan) -> Option<Vec<Dyad>> {
        let mut out: Vec<Dyad> = Vec::new();
        let mut k = 0;
        while k < s.len_tokens() {
            let Some(mid) = self.vector(s, k).filter(|m| s.tok(*m) == Some(&Tok::Sym('⊗'))) else {
                if s.tok(k) == Some(&Tok::Sym('⊗')) {
                    return None;
                }
                k += 1;
                continue;
            };
            let to = self.vector(s, mid + 1)?;
            // 3 つ以上の積・累乗の付いた因子は、行列ではない
            if matches!(s.tok(to), Some(Tok::Sym('⊗') | Tok::Caret)) || k > 0 && s.tok(k - 1) == Some(&Tok::Sym('⊗')) {
                return None;
            }
            let part = |a: usize, b: usize| s.chars(s.start(a), if b < s.len_tokens() { s.start(b) } else { s.len() }).trim().to_string();
            out.push(Dyad { from: k, to, text: format!("({} ({})^(T))", part(k, mid), part(mid + 1, to)) });
            k = to;
        }
        (!out.is_empty()).then_some(out)
    }

    fn matrix(&self, s: &Scan, k: usize) -> bool {
        matches!(s.tok(k), Some(Tok::LMat)) || letter(s.tok(k)).is_some_and(|n| n == "I" || self.matrices.contains(&n))
    }

    /// 字句 `[a,b)` の値（括弧でくくった式か、名前 1 つ）を、行列として使っているか。
    ///
    /// 成分を並べたベクトルとしても意味のある形は数えない: 左からの行列の積 $H(\psi\otimes\phi)$・内積 $(a\otimes b)^{\mathsf T}(c\otimes d)$
    fn used(&self, s: &Scan, a: usize, b: usize) -> bool {
        let before = a.checked_sub(1).and_then(|k| s.tok(k));
        // tr・det・rank の中身
        if before.is_some_and(|t| matches!(t, Tok::Op(o) if HEADS.contains(&o.as_str()))) || letter(before).is_some_and(|n| HEADS.contains(&n.as_str())) {
            return true;
        }
        if s.tok(b) == Some(&Tok::Caret) {
            // 転置は、片側の全体のとき（(u⊗v)^T = v⊗u）。数の累乗は、いつも行列
            if s.tok(b + 1) != Some(&Tok::LParen) {
                return matches!(s.tok(b + 1), Some(Tok::Num(_)));
            }
            let Some(close) = s.close(b + 1) else { return false };
            let inside = s.tok(b + 2);
            let turned = close == b + 3 && (letter(inside).is_some_and(|n| n == "T") || matches!(inside, Some(Tok::Sym('⊤' | '∗' | '†'))));
            return if turned { matches!(before, None | Some(Tok::Rel(_))) && matches!(s.tok(close + 1), None | Some(Tok::Rel(_))) } else { close == b + 3 && matches!(inside, Some(Tok::Num(_))) };
        }
        // 右からベクトル・行列・ベクトルの積を掛ける（· は内積にも使うので数えない）
        self.vector(s, b).is_some() || self.matrix(s, b) || s.tok(b) == Some(&Tok::LParen) && s.close(b).is_some_and(|c| (b..c).any(|k| s.tok(k) == Some(&Tok::Sym('⊗'))))
    }

    /// 積 `d` が、行列の和 $I-2n\otimes n$・$A+u\otimes v$ の項か（$Aw+u\otimes v$ の $Aw$ はベクトル）
    fn summand(&self, s: &Scan, d: &Dyad) -> bool {
        let same = s.around(d.from);
        let end = s.len_tokens();
        let level = |j: usize| s.around(j) == same;
        let ends = |j: usize| matches!(s.tok(j), Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Semi | Tok::RParen));
        (0..end).filter(|&k| self.matrix(s, k) && level(k)).any(|k| {
            let (a, b) = if k < d.from { (k, d.from) } else { (d.to, k) };
            let added = (a..b).any(|j| level(j) && matches!(s.tok(j), Some(Tok::Plus | Tok::Minus)));
            let apart = (a..b).any(|j| level(j) && matches!(s.tok(j), Some(Tok::Rel(_) | Tok::Comma | Tok::Semi)));
            let applied = (k + 1..end).take_while(|&j| !ends(j)).any(|j| self.vector(s, j).is_some());
            added && !apart && !applied
        })
    }

    /// 行 1 つを直す。`force` は、行列と決まった名前の定義の行
    fn change(&self, line: &str, force: bool) -> Option<String> {
        if !line.contains('⊗') {
            return None;
        }
        let s = Scan::new(line)?;
        let all = self.dyads(&s)?;
        let wanted = force
            || all.iter().any(|d| {
                self.summand(&s, d)
                    || s.around(d.from).first().is_some_and(|&open| s.tok(open) == Some(&Tok::LParen) && s.close(open).is_some_and(|c| self.used(&s, open, c + 1)))
            });
        if !wanted {
            return None;
        }
        let mut out = String::new();
        let mut at = 0;
        for d in &all {
            out += &s.chars(at, s.start(d.from));
            out += &d.text;
            at = if d.to < s.len_tokens() { s.start(d.to) } else { s.len() };
        }
        Some(out + &s.chars(at, s.len()))
    }
}

/// 行の中で束縛したベクトル `@forall(u∈ℝ^(3))` の名前
pub(super) fn bound(line: &str) -> Vec<String> {
    let Some(s) = Scan::new(line).filter(|_| line.contains("∈ℝ^(")) else { return Vec::new() };
    (1..s.len_tokens())
        .filter(|&k| matches!((s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4), s.tok(k + 5)), (Some(Tok::Sym('∈')), Some(Tok::Sym('ℝ')), Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(_)), Some(Tok::RParen))))
        .filter_map(|k| letter(s.tok(k - 1)))
        .collect()
}

/// 一覧の行と、これから読む行を直す（変わらなければ None）
pub(super) fn open(lines: &[String], own: &[String], names: &Names) -> Option<(Vec<String>, Vec<String>)> {
    let all: Vec<&String> = lines.iter().chain(own).collect();
    if !all.iter().any(|l| l.contains('⊗')) {
        return None;
    }
    // A=u⊗v の A を、行列として使う行があるか
    let as_matrix = |line: &String| -> bool {
        let Some(s) = Scan::new(line) else { return false };
        let Some(name) = letter(s.tok(0)).filter(|_| s.tok(1) == Some(&Tok::Rel(Rel::Eq))) else { return false };
        all.iter().filter(|o| **o != line).any(|o| {
            let Some(t) = Scan::new(o) else { return false };
            !o.contains('⊗') && (0..t.len_tokens()).any(|k| letter(t.tok(k)).as_ref() == Some(&name) && names.used(&t, k, k + 1))
        })
    };
    let mut hit = false;
    let mut each = |rows: &[String]| -> Vec<String> {
        rows.iter()
            .map(|l| match names.change(l, l.contains('⊗') && as_matrix(l)) {
                Some(t) => {
                    hit = true;
                    t
                }
                None => l.clone(),
            })
            .collect()
    };
    let made = (each(lines), each(own));
    hit.then_some(made)
}
