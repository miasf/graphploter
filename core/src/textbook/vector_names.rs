//! ベクトル場の積分 $\iint_S\mathbf F\cdot d\mathbf S$ の太字の名前 $\mathbf F$ が、別の行で太字にせず $F(x,y,z)=\dots$ と決めた名前のとき、
//! その名前に直す（太字の行があれば、そのまま）。

use super::{Read, Sheet};

/// 太字・矢印の名前の頭
const HEAD: &str = "{vec_";

/// 行 `line` が、名前 `name` を決める行か（`F(…)=…`・`F=…`）
fn defines(line: &str, name: &str) -> bool {
    let Some(rest) = line.trim_start().strip_prefix(name) else { return false };
    let rest = rest.trim_start();
    rest.starts_with('=') || rest.starts_with('(') && crate::views::set_of_sets::matching(rest).is_some_and(|k| rest[k + 1..].trim_start().starts_with('='))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains(HEAD) || !line.contains("{vec}") {
        return Ok(None);
    }
    let mut out = line.to_string();
    for (at, _) in line.match_indices(HEAD) {
        let Some(name) = line[at + HEAD.len()..].split('}').next().filter(|n| n.chars().count() == 1) else { continue };
        let bold = format!("{HEAD}{name}}}");
        let has = |n: &str| sheet.lines.iter().any(|l| defines(l, n));
        if !has(&bold) && has(name) {
            out = out.replace(&bold, name);
        }
    }
    Ok((out != line).then_some(out))
}
