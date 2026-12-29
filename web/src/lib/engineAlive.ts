// 計算エンジン（WASM）が途中で止まったかどうか（core/src/alive.rs の stack_mark）。
//
// 途中で止まった（スタックあふれ・中の誤り）計算エンジンは、スタックの位置も借りた物も戻っていないので、そのまま次の行を計算させると
// 正しい行まで落ちたり、違う答えになったりする。計算担当は、頼み 1 つが終わるごとに印を見比べ、ずれていれば作り直してもらう。

/** 途中で止まった行に出す文（WASM の「unreachable」をそのまま出さない） */
export const STOPPED = 'この行の計算が途中で止まりました（アプリの不具合です）。ほかの行はそのまま使えます。式を短くするか、行を分けてください'

/** 頼みの返事のうち、計算担当を作り直してほしい知らせ */
export interface EngineStopped {
  engineStopped: true
}

export const isEngineStopped = (data: unknown): data is EngineStopped => typeof data === 'object' && data !== null && 'engineStopped' in data

export class EngineAlive {
  private readonly mark: () => number
  private base: number | null = null
  constructor(mark: () => number) {
    this.mark = mark
  }

  /** 読み込んだ直後（どの頼みの途中でもないとき）に呼ぶ */
  started() {
    this.base = this.mark()
  }

  /** 途中で止まった頼みがあったか。頼みと頼みの間で呼ぶ */
  stopped(): boolean {
    if (this.base === null) return false
    try {
      return this.mark() !== this.base
    } catch {
      return true
    }
  }
}

/** 作り直した計算担当に頼み直す物と、頼み直せない物（中身を移動で渡したので、もう手元に無い）に分ける */
export function toAskAgain<P extends { worker: number; request?: unknown }>(pending: Iterable<[number, P]>, worker: number): { again: [number, P][]; lost: [number, P][] } {
  const own = [...pending].filter(([, p]) => p.worker === worker)
  return { again: own.filter(([, p]) => p.request !== undefined), lost: own.filter(([, p]) => p.request === undefined) }
}
