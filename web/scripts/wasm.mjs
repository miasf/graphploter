// 計算エンジン（core/）を WASM にビルドする（docs/plan-performance.md の Q6）。
//
//   node scripts/wasm.mjs            SIMD 版（-C target-feature=+simd128）を src/wasm-core/ に作る（npm run wasm。dev はこれだけ）
//   node scripts/wasm.mjs --nosimd   SIMD 無し版を src/wasm-core-nosimd/ に作る（npm run wasm:nosimd。npm run build は両方）
//
// どちらを読み込むかは、画面側の src/lib/wasmLoad.ts がブラウザで決める（SIMD が使えない・?simd=0 なら SIMD 無し版）。
// 接着コード（graph_core.js）は SIMD 版のものだけを使うので、SIMD 無し版を作ったら、2 つの graph_core.js が同じかを確かめる。
// RUSTFLAGS は npm のスクリプトから渡す（.cargo/config.toml にすると、ネイティブのテストまで変わるので作らない）。
import { execSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const web = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const core = path.resolve(web, '../core')
const nosimd = process.argv.includes('--nosimd')
const outDir = path.join(web, 'src', nosimd ? 'wasm-core-nosimd' : 'wasm-core')

const env = { ...process.env }
if (nosimd) {
  delete env.RUSTFLAGS
  // ビルドの置き場を分ける（RUSTFLAGS が違うビルドを同じ置き場で交互に作ると、毎回全部作り直しになる）
  env.CARGO_TARGET_DIR = path.join(core, 'target', 'nosimd')
} else {
  env.RUSTFLAGS = '-C target-feature=+simd128'
}
// シェル経由で呼ぶ（Windows で wasm-pack が .cmd のときも動くように）。パスは引用符で囲む
execSync(`wasm-pack build "${core}" --target web --out-dir "${outDir}" --no-pack`, { env, stdio: 'inherit' })

if (nosimd) {
  // 2 つのビルドの接着コードが違うと、SIMD 無し版の .wasm を SIMD 版の接着コードで読めない（計画の 6 章の 9）
  const glue = (dir) => readFileSync(path.join(web, 'src', dir, 'graph_core.js'), 'utf8')
  let simdGlue
  try {
    simdGlue = glue('wasm-core')
  } catch {
    console.error('SIMD 版（src/wasm-core/）がまだありません。先に npm run wasm を実行してください')
    process.exit(1)
  }
  if (glue('wasm-core-nosimd') !== simdGlue) {
    console.error('SIMD 版と SIMD 無し版で接着コード（graph_core.js）が違います。src/lib/wasmLoad.ts で接着コードごと選ぶ形に直してください')
    process.exit(1)
  }
}
