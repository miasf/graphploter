// 計算エンジン（WASM）の読み込みの窓口（画面のスレッド）。
//
// 描く計算担当（最大 4 つ）・厳密値・値・画面のスレッドは、同じ計算エンジンを使う。前は、それぞれが .wasm を取りに行って翻訳していた。
// 今は、engine.worker.ts が 1 回だけ取りに行って翻訳し、全部に配る。ここは口をつなぐだけで、翻訳したものは画面のスレッドを通らない

import EngineWorker from './engine.worker.ts?worker'
import type { EngineAsk, EngineNews } from './engine.worker'
import { engineFrom } from './engineInWorker'
import { workerName } from './wasmLoad'

/** 組み立てのときに書き込む、.wasm の大きさ（バイト。vite.config.ts）。圧縮して届くので、Content-Length とは比べられない */
declare const __ENGINE_BYTES__: number

/** 届いた割合（0〜1）。まだ何も届かない・大きさが分からないときは null */
let portion: number | null = null
let settled = false

/** 読み込み中なら、行の説明に出す文。終わっていれば null */
export function engineProgress(): string | null {
  if (settled) return null
  return portion === null ? '計算エンジンを読み込み中' : `計算エンジンを読み込み中 ${Math.floor(portion * 100)}%`
}

const loader = new EngineWorker({ name: workerName('engine') })
loader.onmessage = (ev: MessageEvent<EngineNews>) => (portion = ev.data.portion)
/** 読み込みの担当そのものが動かない（新しい版が公開された後の古いページで、ファイルが無いなど） */
const broken = new Promise<never>((_, reject) => {
  loader.onerror = (e) => reject(new Error(e instanceof ErrorEvent && e.message ? e.message : '計算エンジンを読み込む担当のファイルを読み込めません'))
})

/** 計算エンジンが届く口 */
function enginePort(): MessagePort {
  const { port1, port2 } = new MessageChannel()
  loader.postMessage({ to: port1, bytes: typeof __ENGINE_BYTES__ === 'number' ? __ENGINE_BYTES__ : 0 } satisfies EngineAsk, [port1])
  return port2
}

let mine: Promise<WebAssembly.Module | Response> | null = null

/** 画面のスレッドで使う計算エンジン。読み込みが終わった・失敗したことも、これで知る（失敗なら plotClient.ts が全部の担当を止めて理由を出す） */
export function engineModule(): Promise<WebAssembly.Module | Response> {
  mine ??= Promise.race([engineFrom(enginePort()), broken]).finally(() => (settled = true))
  return mine
}

/** 作った計算担当に、計算エンジンの届く口を渡す */
export function giveEngine(w: Worker) {
  const port = enginePort()
  w.postMessage({ enginePort: port }, [port])
}
