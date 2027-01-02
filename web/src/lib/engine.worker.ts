// 計算エンジン（WASM）を 1 回だけ取りに行って翻訳し、頼まれた所へ配る小さな Worker（頼む側は engineLoad.ts、受け取る側は engineInWorker.ts）。
//
// 画面のスレッドで読み込むと、開いた直後の画面の準備が終わるまで、翻訳したものを計算担当に渡せない（CPU の遅い端末で効く）。
// ここから計算担当へは、画面のスレッドを通さずに口（MessagePort）で直接渡す。機械語は写さずに共有される

import type { EngineGift } from './engineInWorker'
import { wasmSource } from './wasmLoad'

/** 画面から届く物: 計算エンジンを渡す先の口と、.wasm の大きさ（何 % の分母。分からなければ 0） */
export type EngineAsk = { to: MessagePort; bytes: number }
/** 画面へ知らせる物: 届いた割合（0〜1） */
export type EngineNews = { portion: number }

/** 取り直すまでの待ち（ms）。回線が途中で切れたときのため */
const RETRY = [1000, 3000]

/** 届いた量を数える。返事の写しを読み捨てるだけで、翻訳の側の流れには触らない（触ると、ブラウザが翻訳の結果を覚えなくなる） */
async function watch(copy: Response, total: number) {
  const reader = copy.body?.getReader()
  if (!reader || total <= 0) return
  let got = 0
  let told = 0
  for (;;) {
    const { done, value } = await reader.read()
    if (done) return
    got += value.length
    const portion = Math.min(1, got / total)
    if (portion - told < 0.01) continue
    told = portion
    ;(self as unknown as Worker).postMessage({ portion } satisfies EngineNews)
  }
}

async function load(bytes: number): Promise<WebAssembly.Module> {
  const res = await wasmSource()
  if (!res.ok) throw new Error(`計算エンジンのファイルを読み込めません（${res.status}）`)
  // 種類（MIME）が違う配信では、流しながらの翻訳が使えない
  if (!(res.headers.get('content-type') ?? '').startsWith('application/wasm')) return WebAssembly.compile(await res.arrayBuffer())
  watch(res.clone(), bytes).catch(() => {})
  return WebAssembly.compileStreaming(res)
}

async function loadAgain(bytes: number): Promise<WebAssembly.Module> {
  for (let k = 0; ; k++) {
    try {
      return await load(bytes)
    } catch (e) {
      if (k >= RETRY.length) throw e
      await new Promise((r) => setTimeout(r, RETRY[k]))
    }
  }
}

let asked: Promise<WebAssembly.Module> | null = null

self.onmessage = async (ev: MessageEvent<EngineAsk>) => {
  const { to, bytes } = ev.data
  let gift: EngineGift
  try {
    gift = { engine: await (asked ??= loadAgain(bytes)) }
  } catch (e) {
    gift = { failed: e instanceof Error ? e.message : String(e) }
  }
  try {
    to.postMessage(gift)
  } catch {
    // 翻訳したものを渡せないブラウザでは、受け取る側が自分で読み込む
    to.postMessage({ self: true } satisfies EngineGift)
  }
}
