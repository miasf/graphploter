// 計算エンジンの WASM を選んで読み込む（docs/plan-performance.md の Q6）。
// SIMD 版（標準）と SIMD 無し版（SIMD の無いブラウザ・比べる用の ?simd=0）の 2 つがあり、接着コード（graph_core.js）は同じなので、
// 読み込む .wasm の URL だけを選ぶ。2 つは計算の順序が同じで、結果はビットまで同じ（tools/wasm-bench の指紋で確かめた）。
// 使い方: init({ module_or_path: wasmSource() })

/** SIMD の命令を 1 つ含む最小のモジュール（`(func (result v128) v128.const i64x2 0 0)`）。SIMD の無いブラウザでは validate が偽 */
const SIMD_PROBE = new Uint8Array([
  0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 22, 1, 20, 0, 253, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11,
])

/** Worker の名前に付ける印（Worker の中の location は Worker のスクリプトの URL なので、画面の ?simd=0・?proxy=0 は名前で渡す） */
const NOSIMD_MARK = 'simd=0'
const NOPROXY_MARK = 'proxy=0'

/** URL の引数 `key=0` が付いているか。画面では URL、Worker の中では窓口が名前に付けた印 */
function flagOff(key: 'simd' | 'proxy'): boolean {
  if (typeof document !== 'undefined') return new URLSearchParams(location.search).get(key) === '0'
  return self.name.split(' ').includes(key === 'simd' ? NOSIMD_MARK : NOPROXY_MARK)
}

/** SIMD 無し版を強制するか（?simd=0） */
function simdOff(): boolean {
  return flagOff('simd')
}

/**
 * 特殊関数の代理（docs/plan-performance.md の Q1。区間ごとのチェビシェフ補間で、形を作る点の計算を速くする）を切るか（?proxy=0）。
 * 代理あり・なしの形を比べる用。Worker の中で perf_options に渡す
 */
export function proxyOff(): boolean {
  return flagOff('proxy')
}

/**
 * 確かめる用（文書 3 の K0）: 頂点を送る基準点を、表示範囲によらずこの点にする（`?k0origin=100,-200,300`）。
 * ずらさないときと同じ絵になれば、画面の側で基準点を足し忘れた所が無い（GPU の描き方は切らない）。無ければ null
 */
export function forcedOrigin(): [number, number, number] | null {
  const text =
    typeof document !== 'undefined'
      ? new URLSearchParams(location.search).get('k0origin')
      : (self.name.split(' ').find((m) => m.startsWith('k0origin='))?.slice('k0origin='.length) ?? null)
  const v = text?.split(',').map(Number)
  return v && v.length === 3 && v.every((x) => Number.isFinite(x)) ? [v[0], v[1], v[2]] : null
}

/** Worker を作るときの名前（画面が ?simd=0・?proxy=0・?k0origin= なら印を付ける） */
export function workerName(base: string): string {
  const o = forcedOrigin()
  return [base, ...(simdOff() ? [NOSIMD_MARK] : []), ...(proxyOff() ? [NOPROXY_MARK] : []), ...(o ? [`k0origin=${o.join(',')}`] : [])].join(' ')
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
