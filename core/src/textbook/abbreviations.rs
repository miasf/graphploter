//! 教科書で引数や定義を略した書き方を、略さない文にする。略した名前を自分で決めてある一覧では、読み替えない。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\int_0^1f\,dx$・$\iint_Df\,dA$・$\int_0^1fg\,dx$（$f$・$g$ は関数の行） | $\int_0^1f(x)\,dx$・$\iint_Df(x,y)\,dA$ |
//! | $D_xf(x)$・$D_x^2f(x)$・$D^2f(x)$（$f$ は 1 変数） | $\frac d{dx}f(x)$・$\frac{d^2}{dx^2}f(x)$ |
//! | $A^t$・$A^H$（$A$ は行列の行） | 転置 $A^\top$・随伴 $A^\dagger$ |
//! | $\mathfrak R(z)$・$\mathfrak I(z)$・$\operatorname{Ln}z$ | $\operatorname{Re}z$・$\operatorname{Im}z$・主値 $\operatorname{Log}z$ |
//! | $\operatorname{frac}(x)$・$\operatorname{Vol}(\{\dots\})$ | $x-\lfloor x\rfloor$・$\lvert\{\dots\}\rvert$ |
//! | $E[X]$（$X\sim\dots$ の行がある） | 期待値 $\mathbb E[X]$ |
//! | $X\sim B(10,0.3)$（1 つ目が自然数、2 つ目が 1 以下） | 二項分布 |

use super::known_names::given;
use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::Tok;

fn say(notes: &mut Vec<String>, text: String) {
    if !notes.contains(&text) {
        notes.push(text);
    }
}

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

/// 積分の頭 `(x,0,1)`・`((x,y),(x,y)∈D)` の、動く文字
fn moving(head: &str) -> Option<Vec<String>> {
    let first = head.trim();
    let inner = first.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(first);
    let v: Vec<String> = inner.split(',').map(|t| t.trim().to_string()).collect();
    v.iter().all(|t| !t.is_empty() && t.chars().all(char::is_alphabetic) && t.chars().count() == 1).then_some(v)
}

/// 積分の中の、引数の無い関数の名前に、積分の文字を渡す（`vars` は外側の積分の文字も）
fn integrands(text: &str, vars: &[String], sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let composed = s.find_outside(|t| *t == Tok::Sym('∘')).is_some();
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Op(op)) if matches!(op.as_str(), "int" | "intset") && s.tok(k + 1) == Some(&Tok::LParen) => {
                let end = s.close(k + 1)?;
                let head = s.arguments(k + 1, end);
                let more = head.first().and_then(|h| moving(h));
                if let (Some(more), Some(Tok::LParen)) = (more, s.tok(end + 1)) {
                    let close = s.close(end + 1)?;
                    let all: Vec<String> = vars.iter().cloned().chain(more).collect();
                    if let Some(body) = integrands(&s.chars(s.end(end + 1), s.start(close)), &all, sheet, notes) {
                        out += &s.chars(from, s.end(end + 1));
                        out += &body;
                        from = s.start(close);
                    }
                    k = close + 1;
                    continue;
                }
                k = end + 1;
            }
            // 中で別の文字を束縛する命令・微分の命令の中は、そのまま
            Some(Tok::Op(_)) if s.tok(k + 1) == Some(&Tok::LParen) => k = s.close(k + 1)? + 1,
            Some(Tok::Var(n)) if !vars.is_empty() && !composed => {
                let after = s.after_primes(k);
                let args = sheet.functions().get(n.as_str()).filter(|_| !matches!(s.tok(after), Some(Tok::LParen | Tok::Sub))).map(|f| &f.0);
                if let Some(args) = args {
                    let given = if args.iter().all(|a| vars.contains(a)) {
                        args.join(",")
                    } else if args.len() == vars.len() {
                        vars.join(",")
                    } else {
                        return None;
                    };
                    out += &s.chars(from, s.end(after - 1));
                    out += &format!("({given})");
                    from = s.end(after - 1);
                    let shown = crate::expand::screen_name(n);
                    say(notes, format!("積分の中の {shown} は {shown}({})", given.replace(',', ", ")));
                }
                k = after;
            }
            _ => k += 1,
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 字句 `k` からの略した 1 つ（終わりの字句の次と、文と、注）
fn short(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let name = var(s.tok(k))?;
    let called = s.tok(k + 1) == Some(&Tok::LParen);
    // 上付きの 1 字 `^(t)`
    let power = |j: usize| match (s.tok(j), s.tok(j + 1), s.tok(j + 3)) {
        (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::RParen)) => s.tok(j + 2),
        _ => None,
    };
    let function = |j: usize| var(s.tok(j)).and_then(|f| sheet.functions().get(f)).map(|f| f.0.clone());
    let place = |j: usize| s.tok(j + 1) == Some(&Tok::LParen);
    match name {
        "D" if !given(sheet, "D") => {
            // D_x f(x)・D_x^2 f(x)・D^2 f(x)
            let (by, next) = if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.close(k + 2) == Some(k + 4) {
                (Some(var(s.tok(k + 3)).filter(|v| matches!(*v, "x" | "y" | "z" | "t"))?.to_string()), k + 5)
            } else {
                (None, k + 1)
            };
            let order = match power(next) {
                Some(Tok::Num(n)) if *n >= 1.0 && *n <= 20.0 && n.fract() == 0.0 => Some(*n as u32),
                Some(_) => return None,
                None => None,
            };
            let at = if order.is_some() { next + 4 } else { next };
            let args = function(at).filter(|a| a.len() == 1 && place(at))?;
            if by.is_none() && order.is_none() {
                return None;
            }
            let (v, n) = (by.unwrap_or_else(|| args[0].clone()), order.unwrap_or(1));
            let up = |n: u32| if n == 1 { String::new() } else { format!("^{n}") };
            let text = if n == 1 { format!(" @diff({v}) ") } else { format!(" @diff({v},{n}) ") };
            Some((at, text, format!("D は微分: d{0}/d{v}{0}", up(n))))
        }
        "frak_R" | "frak_I" if called && !given(sheet, name) => {
            let (text, letter) = if name == "frak_R" { ("Re", "実部") } else { ("Im", "虚部") };
            Some((k + 1, format!(" {text} "), format!("{} は{letter}", if name == "frak_R" { "ℜ" } else { "ℑ" })))
        }
        "Ln" if !given(sheet, "Ln") => Some((k + 1, "{Log}".into(), "Ln は、対数の主値 Log".into())),
        "frac" if called && !given(sheet, "frac") => {
            let end = s.close(k + 1)?;
            let inner = s.chars(s.end(k + 1), s.start(end));
            Some((end + 1, format!("(({inner})-floor({inner}))"), "frac(x) は小数部分 x − ⌊x⌋".into()))
        }
        "Vol" if called && s.tok(k + 2) == Some(&Tok::Sym('⦃')) && !given(sheet, "Vol") => {
            let end = s.close(k + 1)?;
            Some((end + 1, format!("abs({})", s.chars(s.end(k + 1), s.start(end))), "Vol(A) は A の体積（平面の集合なら面積）".into()))
        }
        "E" if s.tok(k + 1) == Some(&Tok::LBracket) && !given(sheet, "E") => {
            let end = s.close(k + 1)?;
            let inner = Scan::new(&s.chars(s.end(k + 1), s.start(end)))?;
            let random = |n: &String| sheet.lines.iter().any(|l| l.split_once('∼').is_some_and(|(h, _)| h.split(',').any(|p| crate::views::set_of_sets::name_of(p).as_deref() == Some(n.as_str()))));
            inner.names().iter().any(random).then(|| (end + 1, format!("@mean({})", s.chars(s.end(k + 1), s.start(end))), "E[ ] は期待値".into()))
        }
        "B" if called && k > 0 && s.tok(k - 1) == Some(&Tok::Sym('∼')) && !given(sheet, "B") => {
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            let [n, p] = args.as_slice() else { return None };
            let number = |t: &str| t.parse::<f64>().ok();
            let count = number(n).is_none_or(|v| v >= 1.0 && v.fract() == 0.0);
            let chance = number(p).is_none_or(|v| (0.0..=1.0).contains(&v));
            (count && chance && (number(n).is_some() || number(p).is_some())).then(|| (k + 1, "{Bin}".into(), format!("B({n}, {p}) は二項分布")))
        }
        n => {
            let matrix = sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::set_of_sets::name_of(h).as_deref() == Some(n) && r.trim_start().starts_with('⟦')));
            let (mark, by, what) = match power(k + 1).and_then(|t| var(Some(t)))? {
                "t" => ("T", "t", "転置"),
                "H" => ("†", "H", "随伴（共役転置）"),
                _ => return None,
            };
            let shown = crate::expand::screen_name(n);
            (matrix && !given(sheet, by)).then(|| (k + 5, format!("{}^({mark})", crate::generic::body::written(n)), format!("{shown}^{by} は {shown} の{what}")))
        }
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut text = line.to_string();
    if line.contains("@int") {
        if let Some(new) = integrands(&text, &[], sheet, notes) {
            text = new;
        }
    }
    let marks = ["D_(", "D^(", "{frak_", "{Ln}", "{frac}", "{Vol}", "E[", "^(t)", "^(H)", "∼B("];
    if marks.iter().any(|m| text.contains(m)) {
        if let Some(s) = Scan::new(&text) {
            let (mut out, mut from, mut k) = (String::new(), 0, 0);
            while k < s.len_tokens() {
                let Some((end, new, note)) = short(&s, k, sheet) else {
                    k += 1;
                    continue;
                };
                out += &s.chars(from, s.start(k));
                out += &new;
                from = s.end(end - 1);
                k = end;
                say(notes, note);
            }
            if from > 0 {
                text = out + &s.chars(from, s.len());
            }
        }
    }
    Ok((text != line).then_some(text))
}
