// 計算エンジン（core/）を WASM にビルドする（docs/plan-performance.md の Q6）。
//
//   node scripts/wasm.mjs            SIMD 版（-C target-feature=+simd128）を src/wasm-core/ に作る（npm run wasm。dev はこれだけ）
//   node scripts/wasm.mjs --nosimd   SIMD 無し版を src/wasm-core-nosimd/ に作る（npm run wasm:nosimd）
//   node scripts/wasm.mjs --both     2 つを同時に組み立てる（npm run build・CI）。cargo の組み立てを 2 つ並べ、
//                                    wasm-pack（wasm-bindgen を初回に落としてくる）はその後に 1 つずつ（同じ置き場への同時の落としを避ける）。
//                                    後の wasm-pack の cargo は 0.09 秒で何もしない。lib.rs を触った後の 2 つ: 順に 898 秒 → --both 470 秒（2026-12-16）
//   node scripts/wasm.mjs --nosimd --alone  SIMD 無し版だけを作り、SIMD 版との見比べをしない（公開。2 つを別の機械で組み立てる）
//   node scripts/wasm.mjs --compare  組み立てずに、できている 2 つの接着コードが同じかだけを見る（公開。2 つを集めた後）
//   node scripts/wasm.mjs --fast     手元の確かめ用（npm run wasm -- --fast）。core/Cargo.toml の [profile.wasm-fast]
//                                    （release から LTO を切り、codegen-units = 16）で組み立てる。--nosimd・--both とも組み合わせられる
//
// --fast の組み立ては速いが、WASM は大きく、少し遅い（下の数）。公開（npm run build）と CI は --fast を使わない。
// 画面の速さ・WASM の大きさを測るとき（計画の予算・区切りの一巡の時間を記録に残すとき）は、--fast を付けずに作り直す。
//   2026-12-16（8 スレッドの Windows 機。lib.rs を触った後の組み立て。ほかの作業者の組み立てと同時なので揺れが大きい）:
//   組み立て: release 331〜544 秒（4 回）→ --fast 155・172 秒（初回は依存も作って 150 秒）。.wasm は 13.1 → 16.1 MB（+22 %）。
//   接着コード（graph_core.js）と型（graph_core.d.ts）は同じ（npm run check は --fast の WASM でもよい）。
//   全部のサンプルの一巡（&motion=0）: release 12.8・14.7 分、--fast 15.1 分。計算担当の total の合計は 136 → 189 秒
//   （サンプルごとの比の中央値 1.02・75 % 点 2.05。同じ release を 2 回流した差が 70 → 136 秒あり、揺れの方が大きい）
//
// どちらを読み込むかは、画面側の src/lib/wasmLoad.ts がブラウザで決める（SIMD が使えない・?simd=0 なら SIMD 無し版）。
// 接着コード（graph_core.js）は SIMD 版のものだけを使うので、SIMD 無し版を作ったら、2 つの graph_core.js が同じかを確かめる。
// RUSTFLAGS は npm のスクリプトから渡す（.cargo/config.toml にすると、ネイティブのテストまで変わるので作らない）。
import { execSync, spawn } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { foldWasm } from './wasmFold.mjs'
import { withoutNames } from './wasmNames.mjs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const web = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const core = path.resolve(web, '../core')
const both = process.argv.includes('--both')
const fast = process.argv.includes('--fast')
// 公開の版は関数の名前の表を外す（--names で残す。Chrome の Performance で関数の名前を見るとき）。--fast は残す
const names = fast || process.argv.includes('--names')
// 2 つを別の機械で組み立てて、後で集めるとき（.github/workflows/deploy.yml）
const alone = process.argv.includes('--alone')
const compareOnly = process.argv.includes('--compare')
const kinds = compareOnly ? [] : both ? [false, true] : [process.argv.includes('--nosimd')]

// 公開の版は、関数を呼ぶ側へ埋め込む大きさの上限を下げる（LLVM の既定は opt-level = 3 で 275。めったに通らない所は既定と同じ 45 のまま）。
// 2026-12-28: 55.9 → 50.8 MB・gzip 20.8 → 19.2 MB。計算の時間の差は測りの揺れの中で、結果はビットまで同じ（docs/perf/wasm-size.md）。
// 上限が低くても埋め込みたい、何万回も呼ばれる小さな関数には、core の側で #[inline] を付ける（付けたものは 325 まで埋め込まれる）。
// -Cllvm-args は LLVM の内側の名前なので、rustc を上げて「Unknown command line argument」と出たら、ここを空にすれば今までどおり組み立つ
const SMALLER = fast ? '' : '-C llvm-args=-inline-threshold=100 -C llvm-args=-inlinecold-threshold=45'

// WASM の中のスタックを 1 MB（既定）から 4 MB に広げる。長い和（1+1+… を 120 個）や深い括弧の木をたどると、1 MB ではあふれて計算が止まる
const STACK = '-C link-arg=-zstack-size=4194304'

/** SIMD 版・SIMD 無し版の環境（RUSTFLAGS と置き場） */
function envFor(nosimd) {
  const env = { ...process.env }
  if (nosimd) {
    env.RUSTFLAGS = `${STACK} ${SMALLER}`.trim()
    // ビルドの置き場を分ける（RUSTFLAGS が違うビルドを同じ置き場で交互に作ると、毎回全部作り直しになる）
    env.CARGO_TARGET_DIR = path.join(core, 'target', 'nosimd')
  } else {
    env.RUSTFLAGS = `-C target-feature=+simd128 ${STACK} ${SMALLER}`.trim()
  }
  return env
}

/** 同じ関数をまとめて詰め直す（wasmFold.mjs。動きは同じ）。できなければ、知らせて元のまま使う（公開は止めない） */
function packed(bytes) {
  try {
    const t0 = Date.now()
    const got = foldWasm(bytes)
    if (!WebAssembly.validate(got.bytes)) throw new Error('詰め直した WASM が正しくない')
    console.log(`同じ関数をまとめた: ${got.funcs} 個のうち ${got.folded} 個・${bytes.length} → ${got.bytes.length} バイト（${((Date.now() - t0) / 1e3).toFixed(1)} 秒）`)
    return got.bytes
  } catch (e) {
    console.log(`::warning title=WASM を詰め直せない::${e instanceof Error ? e.message : e}。元のまま使う（web/scripts/wasmFold.mjs を直す）`)
    return bytes
  }
}

// --fast は wasm-pack の --profile で組み立てる（置き場は target/wasm32-unknown-unknown/wasm-fast/ で、release の結果を消さない）。
// wasm-opt は release でも切っている（Cargo.toml）ので、ここでも --no-opt で切る
const cargoProfile = fast ? '--profile wasm-fast' : '--release'

if (both) {
  // 置き場を先に作る。cargo は、無い置き場を「一時の名前で作って付け替える」ので、target/ が無い所で 2 つを同時に始めると、
  // 片方の付け替えがもう片方の target/nosimd… を消して「No such file or directory」で落ちることがある（2026-12-25 の公開）
  mkdirSync(path.join(core, 'target', 'nosimd'), { recursive: true })
  // wasm-pack が中で流すのと同じ cargo build を先に 2 つ並べて流す（同じ引数・環境なので、後の wasm-pack の cargo は何もしない）
  const builds = kinds.map(
    (nosimd) =>
      new Promise((resolve, reject) => {
        const child = spawn(`cargo build --lib ${cargoProfile} --target wasm32-unknown-unknown`, {
          cwd: core,
          env: envFor(nosimd),
          stdio: 'inherit',
          shell: true,
        })
        child.on('error', reject)
        child.on('close', (code) => (code === 0 ? resolve() : reject(new Error(`${nosimd ? 'SIMD 無し版' : 'SIMD 版'}の cargo build が落ちた（終了コード ${code}）`))))
      }),
  )
  await Promise.all(builds)
}

for (const nosimd of kinds) {
  const outDir = path.join(web, 'src', nosimd ? 'wasm-core-nosimd' : 'wasm-core')
  const profile = fast ? '--profile wasm-fast --no-opt' : ''
  // シェル経由で呼ぶ（Windows で wasm-pack が .cmd のときも動くように）。パスは引用符で囲む
  execSync(`wasm-pack build "${core}" --target web --out-dir "${outDir}" --no-pack ${profile}`, { env: envFor(nosimd), stdio: 'inherit' })
  if (!fast) {
    const file = path.join(outDir, 'graph_core_bg.wasm')
    const before = readFileSync(file)
    const plain = names ? before : withoutNames(before)
    if (!names) console.log(`関数の名前の表を外した: ${before.length} → ${plain.length} バイト`)
    writeFileSync(file, packed(plain))
  }
}

if (compareOnly || (kinds.includes(true) && !alone)) {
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
