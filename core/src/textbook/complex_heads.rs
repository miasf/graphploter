//! 実部と虚部で決めた複素関数 $f(x+iy)=x^2-y^2+2ixy$・$f(x+iy)=u(x,y)+iv(x,y)$ と、極形式の $f(re^{i\theta})=\sqrt r\,e^{i\theta/2}$ を、
//! $f(z)=\dots$（$x=\operatorname{Re}z$・$y=\operatorname{Im}z$、$r=|z|$・$\theta=\operatorname{Arg}z$）の定義に直す。
//!
//! 同じ名前の定義がもう上にあれば、直さない（その行は、2 つの式が等しいかの文）。右辺に $x$・$y$ が無い $f(x+iy)=0$ は、解の図のまま

use super::{Read, Sheet};
use crate::parser::{tokenize, Tok};
use crate::views::set_of_sets::name_of;

/// 引数の 2 つの文字と、z での書き方
type Letters = [(&'static str, &'static str); 2];

const PLANE: Letters = [("x", "(Re(z))"), ("y", "(Im(z))")];
const POLAR: Letters = [("r", "(abs(z))"), ("theta", "(arg(z))")];

/// 行の (関数の名前, 引数の文字, 右辺)
fn head(line: &str) -> Option<(String, Letters, &str)> {
    let (left, right) = line.split_once('=')?;
    let (name, inside) = left.trim().strip_suffix(')')?.split_once('(')?;
    let letters = match inside.split_whitespace().collect::<String>().as_str() {
        "x+iy" | "x+yi" => PLANE,
        "re^(itheta)" => POLAR,
        _ => return None,
    };
    // 1 文字の名前（番号つきも）か、波括弧の名前だけ（|re^{iθ}| の abs のような関数は、名前にしない）
    let text = name.trim();
    if !text.starts_with('{') && !(text.starts_with(|c: char| c.is_alphabetic()) && text.chars().skip(1).all(|c| c.is_ascii_digit() || c == '_')) {
        return None;
    }
    let name = name_of(text)?;
    (!matches!(name.as_str(), "x" | "y" | "z" | "t" | "e" | "i" | "d")).then_some((name, letters, right))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some((name, letters, right)) = head(line) else { return Ok(None) };
    if right.contains(['=', '@', '⇔', '<', '>', '≠']) || sheet.params.contains_key(&name) || letters.iter().any(|l| sheet.params.contains_key(l.0)) {
        return Ok(None);
    }
    let taken = |l: &String| crate::parser::definition_head(l).map(|h| h.0).or_else(|| head(l).map(|h| h.0)).as_deref() == Some(&name);
    if sheet.lines.iter().take_while(|l| l.as_str() != line).any(taken) {
        return Ok(None);
    }
    let Ok(tokens) = tokenize(right) else { return Ok(None) };
    let vars: Vec<(usize, &str)> = tokens.iter().filter_map(|t| if let Tok::Var(v) = &t.tok { Some((t.pos, v.as_str())) } else { None }).collect();
    if vars.iter().any(|v| v.1 == "z" || v.1 == name) || !vars.iter().any(|v| letters.iter().any(|l| l.0 == v.1)) {
        return Ok(None);
    }
    let chars: Vec<char> = right.chars().collect();
    let mut body = String::new();
    let mut at = 0;
    for (pos, v) in vars {
        let Some((_, new)) = letters.iter().find(|l| l.0 == v) else { continue };
        let size = v.chars().count();
        if chars.get(pos..pos + size).map(|c| c.iter().collect::<String>()).as_deref() != Some(v) {
            return Ok(None);
        }
        body.extend(&chars[at..pos]);
        body.push_str(new);
        at = pos + size;
    }
    body.extend(&chars[at..]);
    notes.push(if letters == PLANE { "x = Re z, y = Im z として、複素数の関数 f(z) の定義と読みました" } else { "r = |z|, θ = Arg z（−π < θ ≤ π）として、複素数の関数 f(z) の定義と読みました" }.replace("f(z)", &format!("{name}(z)")));
    let own = line.split_once('(').map_or("", |h| h.0);
    Ok(Some(format!("{own}(z)={body}")))
}
