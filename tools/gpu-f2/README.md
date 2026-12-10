# F2: 2D の脱出時間の図を画素ごとに描く材質の検査（文書 3）

`check.mjs` は、計算エンジンが作った脱出時間の GLSL（`core/src/fractal.rs` の `escape_gpu`。`fStart`・`fStep`。
`cargo run --profile fasttest --example escape_fixture`）と、画面の材質の芯（`web/src/lib/fractalMaterial.ts` の `FRACTAL_ESCAPE`）を、
ブラウザの WebGL2 で描き、基準の実装（`escape_raster`）と画素ごとに比べる。ブラウザの選び方は G3 と同じ `tools/gpu-g3/browser.cjs`
（`playwright-core` しか無ければ手元の Chrome を画面ありで開く。`CHROME_CHANNEL`・`GPU_ANGLE=swiftshader`）。

- 回数の突き合わせ: 式ごとに、GPU の整数の回数 $n$（脱出しない画素は $-1$）が基準の実装と同じ画素の割合。99 % 以上で合格
  （「参考」の式は数を出すだけ）。基準の実装のスライダーの値は、GPU と同じく f32 に丸める
- スライダーは uniform: スライダーの値だけ違う図（ジュリア集合の $c$）は、組み立てたシェーダーを使い回して uniform だけを変える。
  組み立ての回数が GLSL の種類の数と同じこと
- 1 コマの時間: $1920 \times 1080$・$N = 1000$ のマンデルブロ集合を、画面の材質（色を付ける所まで）で描く時間。
  画素の中の点 1 つ（動いている間）で 30 ms 以内。4 つ（止まっているとき）も出す

```text
cd web && npm run test:gpu      （G3・F1・G4・G5・SL4 の検査の後に回る）
```
