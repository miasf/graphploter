# I3: 3D のフラクタルを距離の見積もりの光線で描く材質の検査（文書 3）

`check.mjs` は、画面の材質の芯（`web/src/lib/deGlsl.ts` の `DE_GLSL`。メンガーのスポンジ・マンデルバルブの距離の見積もりと球の追跡）を
ブラウザの WebGL2 で画素ごとに飛ばし、基準の実装（`core/src/fractal3d.rs` の `march`。`cargo run --profile fasttest --example i3_fixture`）
の光線と比べる。ブラウザの選び方は G3 と同じ `tools/gpu-g3/browser.cjs`。

- 当たり・外れが同じ画素の割合が 99 % 以上、両方とも当たった画素で当たった距離の差が 1 画素の大きさ（その距離での）以内の割合が 99 % 以上で合格。
  歩数の差の中央も出す
- 1 コマの時間: $1920 \times 1080$ のメンガーのスポンジ（$n = 5$）・マンデルバルブ（$p = 8$・$N = 10$）を、法線と歩数の暗さまで描く時間。
  30 ms 以内（timer query があればその値）

```text
cd web && npm run test:gpu      （ほかの検査の後に回る）
```
