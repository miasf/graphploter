// 計算担当（Worker）の側で、画面が 1 回だけ翻訳した計算エンジンを受け取る（渡す側は engineLoad.ts）

import { wasmSource } from './wasmLoad'

/** 画面から計算担当へ渡す物: 翻訳したもの・渡せないので自分で読む・読み込めなかった */
export type EngineGift = { engine: WebAssembly.Module } | { engine: 'self' } | { engine: 'failed'; why: string }

/**
 * 計算エンジン（接着コードの init に渡す物）。頼みを受け取る onmessage を付けるより前に呼ぶ
 * （先に付けた方が先に呼ばれるので、計算エンジンの知らせを頼みと取り違えない）
 */
export function engineFromPage(): Promise<WebAssembly.Module | Response> {
  return new Promise((resolve, reject) => {
    const take = (ev: MessageEvent<Partial<EngineGift>>) => {
      const gift = ev.data as EngineGift
      if (typeof gift !== 'object' || gift === null || !('engine' in gift)) return
      ev.stopImmediatePropagation()
      self.removeEventListener('message', take)
      if (gift.engine === 'self') resolve(wasmSource())
      else if (gift.engine === 'failed') reject(new Error((gift as { why: string }).why))
      else resolve(gift.engine)
    }
    self.addEventListener('message', take)
  })
}
