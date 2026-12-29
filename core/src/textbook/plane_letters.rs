//! 動く範囲を書かない集合の $z$・$w$ が、複素数にしか使わない形で使われていれば、$z\in\mathbb C$ を補う。
//!
//! $\{\bar z\mid|z|<2\}$・$\{\operatorname{Arg}z\mid|z|=1\}$・$\{iz\mid|z|=1\}$。同じ行のほかの集合の、同じ文字も同じに読む。
//! 印の無い $\{z\mid|z|<2\}$ は、今までどおり実数の集合。$0\le z\le1$ のように、文字そのものの大小を書いた集合も実数

use super::{Read, Sheet};
use crate::functions::Func;
use crate::parser::{tokenize, Constant, Tok};

const LETTERS: [&str; 3] = ["z", "w", "zeta"];

/// 1 つの集合 `⦃頭∣条件⦄` の、条件の始まりの位置と、中の字句
struct Set {
    cond: usize,
    /// 主値の `{Log}`（字句では ln と同じ）があるか
    log: bool,
    all: Vec<Tok>,
    after: Vec<Tok>,
}

fn sets(chars: &[char]) -> Vec<Set> {
    let mut out = Vec::new();
    for from in (0..chars.len()).filter(|&k| chars[k] == '⦃') {
        let (mut depth, mut bar, mut end) = (0, None, None);
        for (k, c) in chars.iter().enumerate().skip(from) {
            match c {
                '⦃' | '(' | '[' | '{' | '⟦' => depth += 1,
                '⦄' | ')' | ']' | '}' | '⟧' => depth -= 1,
                '∣' if depth == 1 && bar.is_none() => bar = Some(k),
                _ => {}
            }
            if depth == 0 {
                end = Some(k);
                break;
            }
        }
        let (Some(bar), Some(end)) = (bar, end) else { continue };
        let toks = |a: usize, b: usize| tokenize(&chars[a..b].iter().collect::<String>()).map(|t| t.into_iter().map(|t| t.tok).collect::<Vec<Tok>>());
        if let (Ok(head), Ok(after)) = (toks(from + 1, bar), toks(bar + 1, end)) {
            let log = chars[from..end].iter().collect::<String>().contains("{Log}");
            out.push(Set { cond: bar + 1, log, all: head.into_iter().chain(after.iter().cloned()).collect(), after });
        }
    }
    out
}

fn is(t: Option<&Tok>, name: &str) -> bool {
    matches!(t, Some(Tok::Var(v)) if v == name)
}

impl Set {
    /// 動く範囲を書いていない文字か（実数の座標 x・y と並ぶ集合は、空間の点の集合）
    fn open(&self, z: &str) -> bool {
        let edge = |t: Option<&Tok>| matches!(t, None | Some(Tok::Comma | Tok::Sym('∧' | '∨')));
        let ordered = |k: usize| {
            let rel = |t: Option<&Tok>| matches!(t, Some(Tok::Rel(r)) if *r != crate::parser::Rel::Eq);
            let (before, next) = (k.checked_sub(1).and_then(|j| self.after.get(j)), self.after.get(k + 1));
            (rel(before) || edge(before)) && (rel(next) || edge(next)) && (rel(before) || rel(next))
        };
        self.after.iter().any(|t| is(Some(t), z))
            && !self.all.iter().any(|t| matches!(t, Tok::Sym('∈' | '∉')) || is(Some(t), "x") || is(Some(t), "y"))
            && !(0..self.after.len()).any(|k| is(self.after.get(k), z) && ordered(k))
    }

    /// 複素数にしか使わない形で使っているか
    fn complex(&self) -> bool {
        self.log || self.all.iter().any(|t| match t {
            Tok::Const(Constant::I) => true,
            Tok::Func(f) => matches!(f, Func::Conj | Func::Re | Func::Im | Func::Arg),
            _ => false,
        })
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('⦃') {
        return Ok(None);
    }
    let mut chars: Vec<char> = line.chars().collect();
    let sets = sets(&chars);
    let mut places: Vec<(usize, &str)> = Vec::new();
    for z in LETTERS {
        if sheet.params.contains_key(z) || !sets.iter().any(|s| s.open(z) && s.complex()) {
            continue;
        }
        places.extend(sets.iter().filter(|s| s.open(z)).map(|s| (s.cond, z)));
        notes.push(format!("{} は複素数（{} ∈ ℂ）として読みました", crate::expand::screen_name(z), crate::expand::screen_name(z)));
    }
    if places.is_empty() {
        return Ok(None);
    }
    places.sort_by(|a, b| b.0.cmp(&a.0));
    for (at, z) in places {
        let text: Vec<char> = format!("{}∈ℂ, ", crate::views::written(z)).chars().collect();
        chars.splice(at..at, text);
    }
    Ok(Some(chars.into_iter().collect()))
}
