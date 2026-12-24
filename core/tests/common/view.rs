//! 分野ごとの見方の機能（文書 25）のテストの道具。`#[path = "common/view.rs"] mod view;` で読む。
//!
//! ```ignore
//! let s = Sheet::new(&["c(u,v)=mod(u v,7)", "{table}(c,12,12)"]);   // 計算エンジンの文（latexToText の出力）
//! let scene = s.scene(1);                                            // 1 行目（0 から）の絵。絵でなければ、理由を書いて落ちる
//! assert!(s.kind(1).contains("12 × 12"));
//! ```
#![allow(dead_code)]

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Layer, Scene, P3};
use graph_core::views::{look, Look};
use graph_core::MeshResult;

/// 図 1 枚: 行の並び・スライダー・⚙ の値・表示範囲
#[derive(Clone)]
pub struct Sheet {
    rows: Vec<String>,
    params: Vec<(String, f64)>,
    settings: Vec<String>,
    /// 2D 表示か（既定は真）
    pub flat: bool,
    /// 表示範囲（横・縦・奥の下端・上端）
    pub view: [f64; 6],
}

impl Sheet {
    pub fn new(rows: &[&str]) -> Sheet {
        Sheet { rows: rows.iter().map(|r| r.to_string()).collect(), params: Vec::new(), settings: Vec::new(), flat: true, view: [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0] }
    }

    /// スライダーを足す（同じ名前なら値を変える）
    pub fn param(mut self, name: &str, value: f64) -> Sheet {
        self.params.retain(|p| p.0 != name);
        self.params.push((name.into(), value));
        self
    }

    /// 読む行の ⚙ の値。ほかの定義の行の値は `set("@X seed", 7)`
    pub fn set(mut self, key: &str, value: impl ToString) -> Sheet {
        self.settings.push(format!("{key}={}", value.to_string()));
        self
    }

    /// 3D 表示にする
    pub fn solid(mut self) -> Sheet {
        self.flat = false;
        self
    }

    fn values(&self) -> Params {
        self.params.iter().map(|(n, v)| (n.clone(), num_complex::Complex64::new(*v, 0.0))).collect()
    }

    /// k 行目を読む（画面と同じく、定義には全部の行を渡す）
    pub fn read(&self, k: usize) -> Result<Look, String> {
        let params = self.values();
        let mut own = [self.rows[k].clone()];
        let _defs = graph_core::generic::install(&self.rows.join("\n"), &mut own, &params)?;
        look(&own[0], &params, &Space::standard(), self.view, self.flat, &self.settings.join("\n"))
    }

    fn ok(&self, k: usize) -> Look {
        self.read(k).unwrap_or_else(|e| panic!("{} が誤り: {e}", self.rows[k]))
    }

    /// k 行目を機能が描いた絵
    pub fn scene(&self, k: usize) -> Scene {
        match self.ok(k).plot {
            Plot::Scene(s) => *s,
            p => panic!("{} は機能の絵でない: {}", self.rows[k], p.kind_label()),
        }
    }

    /// k 行目の絵に、機能が重ねた絵
    pub fn over(&self, k: usize) -> Scene {
        self.ok(k).over.unwrap_or_else(|| panic!("{} に重ねた絵が無い", self.rows[k]))
    }

    /// k 行目の種類の文（注記つき）
    pub fn kind(&self, k: usize) -> String {
        self.ok(k).kind
    }

    /// k 行目の誤りの文
    pub fn error(&self, k: usize) -> String {
        match self.read(k) {
            Ok(l) => panic!("{} は誤りになるはず: {}", self.rows[k], l.kind),
            Err(e) => e,
        }
    }

    /// k 行目が `y = f(x)` の形で描かれるときの、横の座標ごとの値
    pub fn graph(&self, k: usize, xs: &[f64]) -> Vec<f64> {
        match self.ok(k).plot {
            Plot::Explicit { axis: 1, prog, .. } => {
                let mut out = vec![0.0; xs.len()];
                prog.eval_batch_real(&[xs, &vec![0.0; xs.len()]], &mut out);
                out
            }
            p => panic!("{} は y = f(x) の形でない: {}", self.rows[k], p.kind_label()),
        }
    }

    /// k 行目を、画面と同じ入口（`plot`）で描いた結果
    pub fn mesh(&self, k: usize) -> MeshResult {
        self.ok(k);
        graph_core::definitions(&self.rows.join("\n"));
        graph_core::view_settings(&self.settings.join("\n"));
        let names: Vec<&str> = self.params.iter().map(|p| p.0.as_str()).collect();
        let values: Vec<f64> = self.params.iter().flat_map(|p| [p.1, 0.0]).collect();
        graph_core::plot(
            &self.rows[k], &self.view, 60, 40, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, self.flat, 1, self.flat, 0,
        )
        .unwrap_or_else(|_| panic!("{} が描けない", self.rows[k]))
    }
}

/// 層の点
pub fn points(layer: &Layer) -> Vec<P3> {
    layer.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect()
}
