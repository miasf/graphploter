// 計算担当（Worker）の側で、1 回だけ翻訳した計算エンジンを受け取る（渡すのは engine.worker.ts、口をつなぐのは engineLoad.ts）

import { wasmSource } from './wasmLoad'

/** 受け取る物: 翻訳したもの・渡せないので自分で読む・読み込めなかった理由 */
export type EngineGift = { engine: WebAssembly.Module } | { self: true } | { failed: string }

/** 口に届く計算エンジンを待つ */
export function engineFrom(port: MessagePort): Promise<WebAssembly.Module | Response> {
  return new Promise((resolve, reject) => {
    port.onmessage = (ev: MessageEvent<EngineGift>) => {
      port.close()
      if ('engine' in ev.data) resolve(ev.data.engine)
      else if ('failed' in ev.data) reject(new Error(ev.data.failed))
      else resolve(wasmSource())
    }
  })
}

/**
 * 計算エンジン（接着コードの init に渡す物）。画面から口（enginePort）が届くのを待って、そこから受け取る。
 * 頼みを受け取る onmessage を付けるより前に呼ぶ（先に付けた方が先に呼ばれるので、口の知らせを頼みと取り違えない）
 */
export function engineFromPage(): Promise<WebAssembly.Module | Response> {
  return new Promise((resolve) => {
    const take = (ev: MessageEvent<{ enginePort?: MessagePort }>) => {
      const port = ev.data?.enginePort
      if (!port) return
      ev.stopImmediatePropagation()
      self.removeEventListener('message', take)
      resolve(engineFrom(port))
    }
    self.addEventListener('message', take)
  })
}
