//! ∀ の文の中で、引数を省いて書いた微分 $\forall x,y,z\ \nabla\cdot E=0$・$\forall x\ f''+f=0$ に、引数を補う。
//!
//! 補うのは、関数の行 $E(x,y,z)=\dots$・$f(x)=\dots$ の引数と同じ名前の文字が、どれも ∀ で動いているときだけ。
//! 引数の無い微分（$\nabla\cdot E$・$\nabla\times E$・$\nabla f$・$\Delta f$・$f'$）のある文で、同じ関数の裸の名前 $f$ も $f(x)$ と読む

use crate::expand::Def;
use crate::generic::Scan;
use crate::parser::Tok;

/// 微分の記号（字句）
const MARKS: [&str; 5] = ["lap", "div", "rot", "curl", "grad"];

/// 引数を補った文。補う所が無ければ None
pub(super) fn filled(source: &str) -> Option<String> {
    if !source.starts_with("@forall(") || !(source.contains(['ʹ', '\'', '_']) || MARKS.iter().any(|m| source.contains(m))) {
        return None;
    }
    // u_{tt} のある文は、引数を補うまで読めないので、∀ の並びだけを読む
    let (end, _) = super::implied::prefix(source)?;
    let formula = crate::parser::parse_formula(&format!("{} 0=0", &source[..end]), &crate::expand::names()).ok()?;
    let mut bound = Vec::new();
    let mut f = &formula;
    while let crate::parser::Formula::Quant { exists: false, var, body, .. } = f {
        bound.push(var.clone());
        f = body;
    }
    let defs = crate::expand::current_defs();
    let mut out = source.to_string();
    for name in crate::expand::names() {
        let Some(Def::Function { args, .. }) = defs.get(&name) else { continue };
        if !args.is_empty() && args.iter().all(|a| bound.contains(a)) && !bound.contains(&name) {
            out = with(&out, &name, &format!("({})", args.join(","))).unwrap_or(out);
        }
    }
    (out != source).then_some(out)
}

/// 関数 `name` の裸の所に、引数 `at` を付けた文。引数の無い微分が無ければ None
fn with(source: &str, name: &str, at: &str) -> Option<String> {
    let s = Scan::new(source)?;
    let letters: Vec<&str> = at[1..at.len() - 1].split(',').collect();
    let shown = crate::generic::body::written(name);
    let (mut out, mut last, mut hit) = (String::new(), 0, false);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        // {fʹ}・{fʹʹ} は、導関数の名前
        let Some(own) = v.strip_prefix(name).filter(|r| r.chars().all(|c| c == 'ʹ')).map(|r| r.chars().count()) else { continue };
        let mut j = k + 1;
        while s.tok(j) == Some(&Tok::Prime) {
            j += 1;
        }
        let primes = own + (j - k - 1);
        let before = k.checked_sub(1).and_then(|p| s.tok(p));
        let marked = matches!(before, Some(Tok::Op(o)) if MARKS.contains(&o.as_str()));
        let (text, end) = match s.tok(j) {
            Some(Tok::LParen) => continue,
            // u_{tt} は ∂/∂t ∂/∂t u(t,x)（添字の微分は、行を読む前の段で開くので、ここでは微分の形に）
            Some(Tok::Sub) if primes == 0 => {
                let Some(close) = s.close(j + 1) else { continue };
                let sub = s.chars(s.end(j + 1), s.start(close)).replace(' ', "");
                if sub.is_empty() || s.tok(close + 1) == Some(&Tok::LParen) || !sub.chars().all(|c| letters.iter().any(|l| l.chars().eq([c]))) {
                    continue;
                }
                hit = true;
                (sub.chars().fold(format!("{shown}{at}"), |e, x| format!("(@diff({x}) {e})")), s.end(close))
            }
            after => {
                // ほかの命令の相手・引数として渡した所は、関数そのもの
                let handed = |t: Option<&Tok>| matches!(t, Some(Tok::Comma | Tok::Semi));
                if matches!(before, Some(Tok::Op(_))) && !marked || handed(before) || handed(after) || before == Some(&Tok::LParen) && after == Some(&Tok::RParen) {
                    continue;
                }
                hit |= primes > 0 || marked;
                (format!("{shown}{}{at}", "'".repeat(primes)), s.end(j - 1))
            }
        };
        out.push_str(&s.chars(last, s.start(k)));
        out.push_str(&text);
        last = end;
    }
    out.push_str(&s.chars(last, s.len()));
    hit.then_some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn bare_functions_get_their_arguments() {
        let with = super::with;
        assert_eq!(with("@forall(x) @lap f=4", "f", "(x,y)").as_deref(), Some("@forall(x) @lap f(x,y)=4"));
        assert_eq!(with("@forall(x) {fʹʹ}=2", "f", "(x)").as_deref(), Some("@forall(x) f''(x)=2"));
        assert_eq!(with("@forall(x) f''+f=0", "f", "(x)").as_deref(), Some("@forall(x) f''(x)+f(x)=0"));
        assert_eq!(with("@forall(t) u_(tt)=4u_(xx)", "u", "(t,x)").as_deref(), Some("@forall(t) (@diff(t) (@diff(t) u(t,x)))=4(@diff(x) (@diff(x) u(t,x)))"));
        assert_eq!(with("@forall(x) 2f+f'=0", "f", "(x)").as_deref(), Some("@forall(x) 2f(x)+f'(x)=0"));
        assert_eq!(with("@forall(t) u_(tt)(t,x)=1", "u", "(t,x)"), None);
        assert_eq!(with("@forall(x) f'(x)=2x", "f", "(x)"), None);
        assert_eq!(with("@forall(x) @diff(x) f(x)=2x", "f", "(x)"), None);
        assert_eq!(with("@forall(x) f'=-xf", "f", "(x)").as_deref(), Some("@forall(x) f'(x)=-xf(x)"));
        assert_eq!(with("@forall(x) @grad phi=(y,x)", "phi", "(x,y)").as_deref(), Some("@forall(x) @grad {phi}(x,y)=(y,x)"));
        assert_eq!(with("@forall(x) @norm(f)=2", "f", "(x)"), None);
    }
}
