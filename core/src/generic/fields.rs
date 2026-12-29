//! 座標の式に付けた名前 $f=x^2+y^2$・$u=x^3-3xy^2$・$g=z^2\bar z$ の行を、関数の定義 `f(x,y)=x^2+y^2` に。
//!
//! 教科書は引数を書かずに名前を付け、$\Delta f=4$・$u_x=v_y$・$\partial\bar\partial g$ と使う。前は $f$ が決まっていないと読み、図の行は誤り、
//! 使う行は「どの $f$ でも」の文になって、$\Delta f=4$ を偽と答えていた。
//!
//! - 引数は、右辺に出てくる座標（`x`・`y`・`z`・`w` の順）。ほかの行の $f$ は、演算子・添字・プライムの相手なら関数の名前のまま、
//!   ほかの所（$f=1$・$u^2+v^2$）には右辺の式を入れる
//! - 同じ名前のスライダー（$c=4$ の行）があれば、今までどおり方程式 $c=x^2+y^2$
//! - 宣言した座標の間の等式（$(z,u)\in\mathbb C\times\mathbb R$ の下の $u=\lvert z\rvert^2$）は、名前の定義でなく方程式
//! - 右辺が組・行列・集合（$V=\operatorname{span}\{1,x,x^2\}$ も）・微分形式の行は、今までの読みのまま

use std::collections::BTreeSet;

use super::body::Scan;
use crate::eval::Params;
use crate::parser::{Rel, Tok};

const COORDINATES: [&str; 4] = ["x", "y", "z", "w"];

/// 名前の付いた座標の式
struct Field {
    name: String,
    args: Vec<&'static str>,
    text: String,
}

/// 名前にできるか。u・v は、座標の式を付けたときだけ名前（ほかの所では媒介変数）。r は極座標、d は微分の d
fn nameable(name: &str, params: &Params) -> bool {
    (crate::expand::definable(name) || matches!(name, "u" | "v")) && !matches!(name, "r" | "d") && !params.contains_key(name)
}

/// 行が `名前 = 右辺` なら、名前と右辺の文
fn sides(line: &str) -> Option<(String, String)> {
    let scan = Scan::new(line.trim())?;
    let (Tok::Var(name), Some(Tok::Rel(Rel::Eq))) = (scan.tok(0)?, scan.tok(1)) else { return None };
    (2..scan.len_tokens()).all(|k| !matches!(scan.tok(k), Some(Tok::Rel(_)))).then(|| (name.clone(), scan.from(2)))
}

/// 右辺が、座標を使う数の式なら、使う座標
fn coordinates(right: &str, functions: &BTreeSet<String>) -> Option<Vec<&'static str>> {
    let scan = Scan::new(right)?;
    for k in 0..scan.len_tokens() {
        let plain = match scan.tok(k)? {
            // 決めた関数でない言葉の呼び出し {free}(x) は、別の機能の書き方
            Tok::Var(v) if v.len() > 1 && scan.tok(k + 1) == Some(&Tok::LParen) && !functions.contains(v) && !crate::parser::is_greek_letter(v) => false,
            // 組の括弧の中のコンマ
            Tok::Comma => scan.around(k).last().is_some_and(|&o| scan.tok(o) == Some(&Tok::LParen) && o > 0 && matches!(scan.tok(o - 1), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Prime))),
            Tok::LMat | Tok::LBracket | Tok::Semi | Tok::Cross | Tok::Compose | Tok::PlusMinus | Tok::MinusPlus | Tok::Ellipsis | Tok::Sym(_) | Tok::Sub => false,
            Tok::Op(op) => !matches!(op.as_str(), "diff" | "grad" | "lap" | "div" | "rot" | "curl" | "intset" | "span"),
            // dx・{d_z}・{bar_z}′、y′
            Tok::Var(v) => !(v.len() == 2 && v.starts_with('d') || v.starts_with("d_") || v.starts_with("vec_") || v == "d") && !(COORDINATES.contains(&v.as_str()) && scan.tok(k + 1) == Some(&Tok::Prime)),
            _ => true,
        };
        if !plain {
            return None;
        }
    }
    let bound = scan.bound(&|_| false);
    let names = scan.names();
    let used: Vec<&str> = COORDINATES.into_iter().filter(|c| names.iter().any(|n| n == c) && !bound.contains(*c)).collect();
    (!used.is_empty() && !scan.uncalled(functions)).then_some(used)
}

/// 行の中の名前を、式か関数の名前に。使っていなければ None
fn placed(line: &str, f: &Field) -> Option<String> {
    let scan = Scan::new(line)?;
    let places: Vec<usize> = scan.uses(&f.name).collect();
    // f を束縛する行・仮引数に取る定義 T(f)=…・f を決める行
    let head = matches!(scan.tok(0), Some(Tok::Var(_))) && scan.tok(1) == Some(&Tok::LParen) && scan.close(1).is_some_and(|c| scan.tok(c + 1) == Some(&Tok::Rel(Rel::Eq)) && places.iter().any(|&k| k < c));
    if places.is_empty() || head || scan.bound(&|_| false).contains(&f.name) {
        return None;
    }
    let mut out = String::new();
    let mut from = 0;
    for k in places {
        let called = match scan.tok(k + 1) {
            Some(Tok::Prime | Tok::Sub) => true,
            Some(Tok::LParen) => scan.close(k + 1).is_some_and(|c| scan.arguments(k + 1, c).len() == f.args.len()),
            _ => false,
        };
        // 演算子の相手: ∇f・∂_x f・∂∂̄f・df
        let operand = k > 0
            && match scan.tok(k - 1) {
                Some(Tok::Op(_) | Tok::Sym('∂')) => true,
                Some(Tok::Var(v)) => v == "d",
                Some(Tok::RParen) => (0..k - 1).any(|o| scan.close(o) == Some(k - 1) && o > 0 && matches!(scan.tok(o), Some(Tok::LParen)) && matches!(scan.tok(o - 1), Some(Tok::Op(_)))),
                _ => false,
            };
        if called || operand {
            continue;
        }
        out.push_str(&scan.chars(from, scan.start(k)));
        out.push_str(&format!("({})", f.text));
        from = scan.end(k);
    }
    out.push_str(&scan.chars(from, scan.len()));
    Some(out)
}

/// 書き直した定義の一覧（変わらなければ None）。`rows` はその場で書き直す。行が使った名前も返す
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> (Option<String>, Vec<String>) {
    let mut used = Vec::new();
    let mut lines: Vec<String> = src.lines().map(str::to_string).collect();
    let mut done: BTreeSet<String> = BTreeSet::new();
    let mut changed = false;
    loop {
        let all: Vec<&str> = lines.iter().chain(rows.iter()).map(String::as_str).collect();
        // 名前の後に括弧の無い左辺だけ
        let found: Vec<(String, String)> = all.iter().filter(|l| !l.trim_start().starts_with('@') && !l.contains("@gramfunctions(") && !crate::declare::relation(l)).filter_map(|l| sides(l)).filter(|(n, _)| nameable(n, params) && !done.contains(n)).collect();
        if found.is_empty() {
            break;
        }
        let heads: Vec<String> = all.iter().filter(|l| sides(l).is_none()).filter_map(|l| super::head(&Scan::new(l.strip_prefix("@arrow").unwrap_or(l))?).map(|h| h.0).or_else(|| super::sequence_name(l))).collect();
        let functions: BTreeSet<String> = heads.iter().cloned().collect();
        // 漸化式の初項 z_0=x+iy は、数列の項のまま
        let sequences: Vec<String> = all.iter().filter_map(|l| super::sequence_name(l)).collect();
        let term = |name: &str| sequences.iter().any(|q| name.strip_prefix(q.as_str()).is_some_and(|d| !d.is_empty() && d.trim_start_matches('_').chars().all(|c| c.is_ascii_digit())));
        let field = found.iter().find_map(|(name, right)| {
            let args = coordinates(right, &functions)?;
            // c = 4 の行（スライダー）・c(t)=… の行があれば、名前の意味はそちら。同じ名前の座標の式は、上の行だけが定義
            let other = heads.contains(name) || term(name) || found.iter().any(|(n, r)| n == name && coordinates(r, &functions).is_none());
            (!other && !super::uses(right, name)).then(|| Field { name: name.clone(), args, text: right.trim().to_string() })
        });
        let Some(f) = field else { break };
        done.insert(f.name.clone());
        let mut defined = false;
        let mut put = |line: &mut String, own: bool| {
            if !defined && sides(line).is_some_and(|(n, r)| n == f.name && r.trim() == f.text) || own && sides(line).is_some_and(|(n, r)| n == f.name && r.trim() == f.text) {
                defined = true;
                *line = format!("{}({})={}", super::body::written(&f.name), f.args.join(","), f.text);
                changed = true;
                return;
            }
            if let Some(new) = placed(line, &f) {
                changed |= new != *line;
                *line = new;
                if own {
                    used.push(f.name.clone());
                }
            }
        };
        lines.iter_mut().for_each(|l| put(l, false));
        rows.iter_mut().for_each(|r| put(r, true));
    }
    (changed.then(|| lines.join("\n")), used)
}
