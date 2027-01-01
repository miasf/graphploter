//! 名前を並べたブロック行列の行 `M=⟦A,O;O,I_2⟧` の、全体の大きさ（番号 $M_{33}$ の範囲。字面の 2×2 ではない）。

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::split;

/// 升 1 つ
enum Cell {
    Size(usize, usize),
    /// 大きさを書かない I・O、まだ決まっていない名前、名前の入った式
    Open,
}

/// 単位行列・零行列の名前の大きさ（I2 なら 2。大きさが無ければ 0）
fn unit(name: &str) -> Option<usize> {
    let rest = name.strip_prefix(['I', 'E', 'O'])?;
    if rest.is_empty() { Some(0) } else { rest.parse().ok().filter(|n| (1..=9).contains(n)) }
}

/// 名前 1 つと、その数の倍 `-I_2`・`3A` だけか
fn scaled(cell: &str) -> bool {
    let Some(s) = Scan::new(cell) else { return false };
    let names = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(_)))).count();
    names == 1 && (0..s.len_tokens()).all(|k| matches!(s.tok(k), Some(Tok::Var(_) | Tok::Num(_) | Tok::Minus | Tok::Plus | Tok::Star)))
}

/// ブロック行列を決めた名前ごとの、全体の行と列の数（決まらなければ None）。数だけを並べた行列は入れない
pub(super) fn sizes(scans: &[Scan], params: &Params) -> BTreeMap<String, Option<(usize, usize)>> {
    let mut rows: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    for s in scans {
        let (Some(Tok::Var(name)), Some(Tok::Rel(Rel::Eq)), Some(Tok::LMat)) = (s.tok(0), s.tok(1), s.tok(2)) else { continue };
        let Some(end) = s.close(2).filter(|e| Some(*e) == s.len_tokens().checked_sub(1)) else { continue };
        let inner = s.chars(s.end(2), s.start(end));
        let cells: Vec<Vec<String>> = split(&inner, |c| c == ';').iter().map(|r| split(r, |c| c == ',').iter().map(|c| c.trim().to_string()).collect()).collect();
        if !rows.iter().any(|r| r.0 == *name) && cells.iter().all(|r| r.len() == cells[0].len()) {
            rows.push((name.clone(), cells));
        }
    }
    let matrices: Vec<String> = rows.iter().map(|r| r.0.clone()).collect();
    let own = |n: &str| matrices.iter().any(|m| m == n) || params.contains_key(n);
    // 升の中の行列の名前
    let names = |c: &str| -> Vec<String> { Scan::new(c).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| matrices.contains(n) || !own(n) && unit(n).is_some()).collect() };
    let block = |cells: &[Vec<String>]| cells.len() * cells[0].len() > 1 && cells.iter().flatten().any(|c| !names(c).is_empty());
    let mut known: BTreeMap<String, (usize, usize)> = rows.iter().filter(|r| !block(&r.1)).map(|(n, c)| (n.clone(), (c.len(), c[0].len()))).collect_tree();
    loop {
        let before = known.len();
        for (name, cells) in rows.iter().filter(|r| block(&r.1)) {
            if known.contains_key(name) {
                continue;
            }
            let size = |c: &String| match names(c).as_slice() {
                [] => Cell::Size(1, 1),
                [n] if scaled(c) => match (known.get(n), unit(n).filter(|k| *k > 0 && !own(n))) {
                    (Some((r, c)), _) => Cell::Size(*r, *c),
                    (None, Some(k)) => Cell::Size(k, k),
                    _ => Cell::Open,
                },
                _ => Cell::Open,
            };
            let made: Vec<Vec<Cell>> = cells.iter().map(|r| r.iter().map(size).collect()).collect();
            // 数だけの升は、0 なら周りに合わせて広がるので、大きさを決めない
            let sure = |i: usize, j: usize| !names(&cells[i][j]).is_empty() || cells[i][j] != "0";
            let high = (0..made.len()).map(|i| (0..made[i].len()).find_map(|j| if let Cell::Size(r, _) = made[i][j] { Some(r).filter(|_| sure(i, j)) } else { None })).sum::<Option<usize>>();
            let wide = (0..made[0].len()).map(|j| (0..made.len()).find_map(|i| if let Cell::Size(_, c) = made[i][j] { Some(c).filter(|_| sure(i, j)) } else { None })).sum::<Option<usize>>();
            if let Some(whole) = high.zip(wide) {
                known.insert(name.clone(), whole);
            }
        }
        if known.len() == before {
            break;
        }
    }
    rows.iter().filter(|r| block(&r.1)).map(|(n, _)| (n.clone(), known.get(n).copied())).collect_tree()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_count_their_rows() {
        let scans: Vec<Scan> = ["A=⟦1,2;3,4⟧", "b=⟦1;2⟧", "M=⟦A,O;O,I_3⟧", "N=⟦M,O;O,1⟧", "K=⟦A,b;0,1⟧", "L=⟦A,O;O,I⟧", "J=⟦O,I_2;-I_2,O⟧", "P=⟦a,b_1;c,d⟧"].iter().map(|l| Scan::new(l).unwrap()).collect();
        let got = sizes(&scans, &Params::new());
        assert_eq!(got.get("M"), Some(&Some((5, 5))));
        assert_eq!(got.get("N"), Some(&Some((6, 6))));
        assert_eq!(got.get("K"), Some(&Some((3, 3))));
        assert_eq!(got.get("L"), Some(&None));
        assert_eq!(got.get("J"), Some(&Some((4, 4))));
        assert_eq!((got.get("A"), got.get("P")), (None, None));
    }
}
