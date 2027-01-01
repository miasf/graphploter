//! 成分が形式の行列: 接続 $A$ と曲率 $F=dA+A\wedge A$ の $dF+A\wedge F-F\wedge A=0$・$d\operatorname{tr}(F\wedge F)=0$。
//!
//! 行列の名前 $A$ を、決めていない形式 4 つの $2\times2$ の行列 $(A_{ij})$ に替え、$\wedge$ を行列の積にして、成分ごとの等式に開く。
//! 掛ける順の入れ替えは成り立たなくなるので、数の形式でだけ成り立つ式を「真」と言わない

use super::read::{Link, Node, Op};
use super::{field_letter, scalar_letter, visit};

/// 開いた式: 数の形式か、2×2 の行列
enum Wide {
    One(Node),
    Four([Node; 4]),
}

fn zero() -> Node {
    Node::Num(0, 1)
}

fn plus(a: Node, b: Node) -> Node {
    match (&a, &b) {
        (Node::Num(0, _), _) => b,
        (_, Node::Num(0, _)) => a,
        _ => Node::Add(vec![(false, a), (false, b)]),
    }
}

fn times(link: Link, a: &Node, b: &Node) -> Node {
    if matches!(a, Node::Num(0, _)) || matches!(b, Node::Num(0, _)) {
        return zero();
    }
    Node::Term(vec![(Link::Near, a.clone()), (link, b.clone())])
}

/// 行列の名前か
fn block(n: &str) -> bool {
    !field_letter(n) && !scalar_letter(n) && !matches!(n, "R" | "M" | "n" | "p" | "q" | "k" | "pi" | "lambda" | "mu" | "nu")
}

fn open(n: &Node) -> Option<Wide> {
    use Wide::{Four, One};
    Some(match n {
        Node::Sym(name, s) if s.is_empty() && block(name) => Four([11, 12, 21, 22].map(|k| Node::Sym(format!("{name}.{k}"), Vec::new()))),
        Node::Num(..) | Node::Sym(..) | Node::Pow(..) => One(n.clone()),
        Node::Add(v) => {
            let mut out: Option<Wide> = None;
            for (minus, x) in v {
                let sign = |x: Node| if *minus { Node::Add(vec![(true, x)]) } else { x };
                let x = match open(x)? {
                    One(x) => One(sign(x)),
                    Four(x) => Four(x.map(sign)),
                };
                out = Some(match (out, x) {
                    (None, x) => x,
                    (Some(One(a)), One(b)) => One(plus(a, b)),
                    (Some(Four(a)), Four(b)) => {
                        let mut b = b.into_iter();
                        Four(a.map(|a| plus(a, b.next().unwrap_or_else(zero))))
                    }
                    _ => return None,
                });
            }
            out?
        }
        Node::Term(v) => {
            let mut out = open(&v[0].1)?;
            for (link, x) in &v[1..] {
                matches!(link, Link::Wedge | Link::Near | Link::Dot | Link::Over).then_some(())?;
                out = match (out, open(x)?) {
                    (One(a), One(b)) => One(times(*link, &a, &b)),
                    (One(a), Four(b)) => Four(b.map(|b| times(*link, &a, &b))),
                    (Four(a), One(b)) => Four(a.map(|a| times(*link, &a, &b))),
                    (Four(a), Four(b)) => {
                        let cell = |i: usize, j: usize| plus(times(*link, &a[2 * i], &b[j]), times(*link, &a[2 * i + 1], &b[2 + j]));
                        Four([cell(0, 0), cell(0, 1), cell(1, 0), cell(1, 1)])
                    }
                };
            }
            out
        }
        Node::Pre(Op::Tr, x) => match open(x)? {
            Four([a, _, _, d]) => One(plus(a, d)),
            One(_) => return None,
        },
        Node::Pre(op @ (Op::D | Op::Lie(_) | Op::Inside(_) | Op::Pull(_)), x) => {
            let put = |x: Node| if matches!(x, Node::Num(0, _)) { x } else { Node::Pre(op.clone(), Box::new(x)) };
            match open(x)? {
                One(x) => One(put(x)),
                Four(x) => Four(x.map(put)),
            }
        }
        _ => return None,
    })
}

/// 行列の形式の一覧か: $dA+A\wedge A$ の形があるか、外積の跡がある
pub(super) fn wanted<'a>(rows: impl Iterator<Item = &'a Node>) -> bool {
    let mut hit = false;
    for n in rows {
        visit(n, &mut |x| {
            let square = |x: &Node| matches!(x, Node::Term(v) if v.len() == 2 && v[1].0 == Link::Wedge && v[0].1 == v[1].1 && matches!(&v[0].1, Node::Sym(n, s) if s.is_empty() && block(n)));
            hit |= match x {
                Node::Add(v) => v.iter().any(|x| square(&x.1)) && v.iter().any(|x| matches!(&x.1, Node::Pre(Op::D, _))),
                Node::Pre(Op::Tr, x) => matches!(&**x, Node::Term(v) if v.iter().skip(1).any(|x| x.0 == Link::Wedge)) || matches!(&**x, Node::Add(v) if v.iter().any(|x| matches!(&x.1, Node::Term(v) if v.iter().skip(1).any(|x| x.0 == Link::Wedge)))),
                _ => false,
            };
        });
    }
    hit
}

/// 式を成分ごとに（数の形式の式なら 1 つ）
pub(super) fn cells(n: &Node) -> Option<Vec<Node>> {
    Some(match open(n)? {
        Wide::One(x) => vec![x],
        Wide::Four(x) => x.to_vec(),
    })
}
