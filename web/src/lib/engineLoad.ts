// 計算エンジン（WASM）の読み込みを、画面のスレッドで 1 回だけする。
//
// 描く計算担当（最大 4 つ）・厳密値・値・画面のスレッドは、同じ計算エンジンを使う。前は、それぞれが .wasm を取りに行って翻訳していた。
// 今は、画面が流しながら 1 回だけ翻訳し（compileStreaming）、できたもの（WebAssembly.Module）を配る。配っても機械語は写さない。
// 計算担当の側は engineInWorker.ts。画面に出す進み具合は engineProgress（行の説明「計算エンジンを読み込み中 40%」）

import type { EngineGift } from './engineInWorker'
import { wasmSource } from './wasmLoad'

/** 取り直すまでの待ち（ms）。回線が途中で切れたときのため */
const RETRY = [1000, 3000]

/** 届いた割合（0〜1）。終わったら 1、始まる前・大きさが分からないときは null */
let portion: number | null = null
let settled = false
let asked: Promise<WebAssembly.Module> | null = null

/** 読み込み中なら、行の説明に出す文。終わっていれば null */
export function engineProgress(): string | null {
  if (settled) return null
  return portion === null ? '計算エンジンを読み込み中' : `計算エンジンを読み込み中 ${Math.floor(portion * 100)}%`
}

/** 組み立てのときに書き込む、.wasm の大きさ（バイト。vite.config.ts）。圧縮して届くので、Content-Length とは比べられない */
declare const __ENGINE_BYTES__: number

/** 届いた量を数える。返事の写しを読み捨てるだけで、翻訳の側の流れには触らない（触ると、ブラウザが翻訳の結果を覚えなくなる） */
async function watch(copy: Response) {
  const total = typeof __ENGINE_BYTES__ === 'number' ? __ENGINE_BYTES__ : 0
  const reader = copy.body?.getReader()
  if (!reader || total <= 0) return
  let got = 0
  for (;;) {
    const { done, value } = await reader.read()
    if (done) return
    got += value.length
    portion = Math.min(1, got / total)
  }
}

async function load(): Promise<WebAssembly.Module> {
  const res = await wasmSource()
  if (!res.ok) throw new Error(`計算エンジンのファイルを読み込めません（${res.status}）`)
  // 種類（MIME）が違う配信では、流しながらの翻訳が使えない
  if (!(res.headers.get('content-type') ?? '').startsWith('application/wasm')) return WebAssembly.compile(await res.arrayBuffer())
  watch(res.clone()).catch(() => {})
  return WebAssembly.compileStreaming(res)
}

/** 翻訳した計算エンジン。初めて呼んだときに読み込みを始める。回線の誤りは 2 回まで取り直す */
export function engineModule(): Promise<WebAssembly.Module> {
  asked ??= (async () => {
    for (let k = 0; ; k++) {
      try {
        const module = await load()
        settled = true
        return module
      } catch (e) {
        portion = null
        if (k >= RETRY.length) {
          settled = true
          throw e
        }
        await new Promise((r) => setTimeout(r, RETRY[k]))
      }
    }
  })()
  return asked
}

/** 作った計算担当に、計算エンジンを渡す */
export function giveEngine(w: Worker) {
  engineModule().then(
    (module) => {
      try {
        w.postMessage({ engine: module } satisfies EngineGift)
      } catch {
        // 翻訳したものを渡せないブラウザでは、計算担当が自分で読み込む
        w.postMessage({ engine: 'self' } satisfies EngineGift)
      }
    },
    (e: unknown) => w.postMessage({ engine: 'failed', why: e instanceof Error ? e.message : String(e) } satisfies EngineGift),
  )
}
