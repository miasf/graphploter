# wasm-bench（計算エンジンの時間を測る）

`docs/plan-performance.md` の O0。同じ式の時間を、ネイティブ・WASM・WASM＋SIMD（`-C target-feature=+simd128`）の 3 通りで測り、表にする。

## 準備（最初の 1 回だけ）

```sh
rustup target add wasm32-wasip1
```

Node.js 22 以上（`node:wasi` を使う）。

## 使い方

```sh
node tools/wasm-bench/run.mjs                  # 3 通りをビルドして全部の式を測る（数分）
node tools/wasm-bench/run.mjs --no-build       # ビルドし直さずに測る
node tools/wasm-bench/run.mjs --only gamma     # 式に「gamma」を含む行だけ
```

ネイティブだけなら `cargo run --release`（このディレクトリで）。

## 出るもの

- **命令列の 1 点の時間**（ns）: `src/main.rs` の `POINT_ROWS` の式を、乱数の点と格子の点（どちらも約 20 万点）で計算する。合計 1 秒になるまで（3〜9 回）回した最小
- **描画全体**（ms）: `POINT_ROWS` の下の `PLOT_ROWS`（`core/tests/bench.rs` の `bench_report` と同じ式）を画面と同じ入口 `plot` で描き、3 回のうち全体が最も短い回の内訳（式の計算・メッシュ・粗い版）と、陰関数の部分ごとの時間（F の計算・接する所の候補探し・セルの頂点・辺の四角形と法線）
- **指紋**: 出力のビットの FNV-1a。速くした前後で、結果が 1 ビットも変わっていないかを見る。ネイティブと違えば「違う」と出る。
  `sin`・`gamma`・ベッセルなどは、ネイティブ（glibc の libm）と WASM（Rust の libm）で最後のビットが違うのが正しい。速くする変更の前後では、同じ列どうしで比べる

表を取る前に全部の式を 1 回ずつ回して温める（V8 は最初の数回を軽い翻訳で動かすので、温めないと順番でぶれる）。
