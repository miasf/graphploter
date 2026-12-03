// 計算エンジンの WASM を選んで読み込む（docs/plan-performance.md の Q6）。
// SIMD 版（標準）と SIMD 無し版（SIMD の無いブラウザ・比べる用の ?simd=0）の 2 つがあり、接着コード（graph_core.js）は同じなので、
// 読み込む .wasm の URL だけを選ぶ。2 つは計算の順序が同じで、結果はビットまで同じ（tools/wasm-bench の指紋で確かめた）。
// 使い方: init({ module_or_path: wasmSource() })

/** SIMD の命令を 1 つ含む最小のモジュール（`(func (result v128) v128.const i64x2 0 0)`）。SIMD の無いブラウザでは validate が偽 */
const SIMD_PROBE = new Uint8Array([
  0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 22, 1, 20, 0, 253, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11,
])

/** Worker の名前に付ける印（Worker の中の location は Worker のスクリプトの URL なので、画面の ?simd=0 は名前で渡す） */
const NOSIMD_MARK = 'simd=0'

/** SIMD 無し版を強制するか。画面では URL の ?simd=0、Worker の中では窓口が名前に付けた印 */
function simdOff(): boolean {
  if (typeof document !== 'undefined') return new URLSearchParams(location.search).get('simd') === '0'
  return self.name.includes(NOSIMD_MARK)
}

/** Worker を作るときの名前（画面が ?simd=0 なら印を付ける） */
export function workerName(base: string): string {
  return simdOff() ? `${base} ${NOSIMD_MARK}` : base
}

/** SIMD 版を読み込むか */
export function useSimd(): boolean {
  return !simdOff() && WebAssembly.validate(SIMD_PROBE)
}

/**
 * 読み込む .wasm（fetch の返事）。SIMD 無し版が無いとき（npm run dev は SIMD 版だけを作る）は、注意を出して SIMD 版にする
 * （SIMD の無いブラウザではそのまま読み込みに失敗する。npm run wasm:nosimd で作れる）
 */
export async function wasmSource(): Promise<Response> {
  const simd = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
  if (useSimd()) return fetch(simd)
  const res = await fetch(new URL('../wasm-core-nosimd/graph_core_bg.wasm', import.meta.url))
  if (res.ok && !(res.headers.get('content-type') ?? '').includes('text/html')) return res
  console.warn('SIMD 無し版の WASM（src/wasm-core-nosimd/）が無いので、SIMD 版を読み込みます（npm run wasm:nosimd で作れます）')
  return fetch(simd)
}
