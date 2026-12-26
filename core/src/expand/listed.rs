//! 点の並びの項から作った式の形（数・縦のベクトル・横のベクトル・行列）を、展開せずに式の形だけで決める。
//!
//! 点の並び `P = [(0,0),(1,1)]` の行があるとき、平均 $m=\frac1n\sum_jP_j$ や $C=\frac1n\sum_j(P_j-m)(P_j-m)^\top$ の右辺には組も行列の括弧も
//! 無いので、`has_vector_or_matrix` では数（スライダー）の行と見分けられない。[`Shapes::made`] が真の行を、ベクトル・行列の定義にする。
//! 分からない形は数とみなす（今までの読み方のまま）。番号つきの点の行 `x_1 = (0,0)`・`x_2 = (1,1)` と、値が点の数列 `x_(j) = (j, j^2)` の項も同じ。

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::{sequence_row, split_subscript};
use crate::eval::Params;
use crate::parser::{parse_system_with, BinOp, Expr};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Number,
    Column,
    Row,
    Table,
    /// 点の並び（項が点）
    Points,
}

/// 決めてある名前の式から、形を決める表
pub(super) struct Shapes<'a> {
    /// 引数の無い定義の右辺
    bodies: &'a [(String, Expr)],
    /// 数列の規則の右辺
    terms: &'a [(String, Expr)],
    params: &'a Params,
    /// 決まった名前（決めている途中の名前は、数としておく）
    seen: RefCell<BTreeMap<String, Shape>>,
}

/// 数列の規則の行の名前と右辺
pub(super) fn terms(lines: &[&str], names: &[String]) -> Vec<(String, Expr)> {
    lines.iter().filter(|l| l.contains("_(")).filter_map(|l| sequence_row(&parse_system_with(l, names).ok()?)).map(|r| (r.name, r.rhs)).collect()
}

impl<'a> Shapes<'a> {
    pub(super) fn new(bodies: &'a [(String, Expr)], terms: &'a [(String, Expr)], params: &'a Params) -> Shapes<'a> {
        Shapes { bodies, terms, params, seen: RefCell::default() }
    }

    /// 値がベクトルか行列と、形だけで分かる式か
    pub(super) fn made(&self, e: &Expr) -> bool {
        matches!(self.of(e), Shape::Column | Shape::Row | Shape::Table)
    }

    fn body(&self, name: &str) -> Option<&'a Expr> {
        (!self.params.contains_key(name)).then(|| self.bodies.iter().find(|b| b.0 == name).map(|b| &b.1)).flatten()
    }

    fn named(&self, key: String, e: &Expr) -> Shape {
        if let Some(s) = self.seen.borrow().get(&key) {
            return *s;
        }
        self.seen.borrow_mut().insert(key.clone(), Shape::Number);
        let s = self.of(e);
        self.seen.borrow_mut().insert(key, s);
        s
    }

    /// 番号の付いた項 `name_(k)` の形
    fn term(&self, name: &str) -> Shape {
        if let Some(b) = self.body(name) {
            return if self.named(name.into(), b) == Shape::Points { Shape::Column } else { Shape::Number };
        }
        if let Some((_, rhs)) = self.terms.iter().find(|t| t.0 == name) {
            return self.named(format!("{name}_("), rhs);
        }
        // x_1 = (0,0)・x_2 = (1,1) の行（どれも同じ形のときだけ）
        let mut shapes = self.bodies.iter().filter(|(n, _)| split_subscript(n).is_some_and(|(h, _)| h == name)).filter_map(|(n, _)| Some(self.named(n.clone(), self.body(n)?)));
        let Some(first) = shapes.next() else { return Shape::Number };
        if first != Shape::Points && shapes.all(|s| s == first) { first } else { Shape::Number }
    }

    fn of(&self, e: &Expr) -> Shape {
        use Shape::*;
        let point = |e: &Expr| self.of(e) == Column;
        match e {
            Expr::Var(n) => match self.body(n) {
                Some(b) => self.named(n.clone(), b),
                None if self.params.contains_key(n) => Number,
                None => split_subscript(n).map_or(Number, |(h, _)| self.term(h)),
            },
            Expr::Index { name, index } if !matches!(**index, Expr::Tuple(_)) => self.term(name),
            Expr::Tuple(items) | Expr::List(items, ..) if !items.is_empty() && items.iter().all(point) => Points,
            Expr::Tuple(_) => Column,
            Expr::Matrix { rows: 1, cols: 1, .. } => Number,
            Expr::Matrix { cols: 1, .. } => Column,
            Expr::Matrix { rows: 1, .. } => Row,
            Expr::Matrix { .. } => Table,
            Expr::Neg(a) => self.single(a),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => match (self.single(a), self.single(b)) {
                (a, b) if a == b => a,
                _ => Number,
            },
            Expr::Bin(BinOp::Div, a, b) if self.of(b) == Number => self.single(a),
            Expr::Bin(BinOp::Mul, a, b) => match (self.of(a), self.of(b)) {
                (Number, s) | (s, Number) if s != Points => s,
                (Column, Row) | (Table, Table) => Table,
                (Table, Column) => Column,
                (Row, Table) => Row,
                _ => Number,
            },
            Expr::Bin(BinOp::Pow, a, t) => match (self.of(a), &**t) {
                (Column, Expr::Var(t)) if t == "T" => Row,
                (Row, Expr::Var(t)) if t == "T" => Column,
                (Table, _) => Table,
                _ => Number,
            },
            Expr::Binder { op, body, .. } if op == "sum" => self.single(body),
            Expr::Op { op, args } if matches!(op.as_str(), "cov" | "Cov") && args.len() == 1 => Table,
            _ => Number,
        }
    }

    /// 点の並びそのものは、足し引きなどの相手にしない
    fn single(&self, e: &Expr) -> Shape {
        Some(self.of(e)).filter(|s| *s != Shape::Points).unwrap_or(Shape::Number)
    }
}
