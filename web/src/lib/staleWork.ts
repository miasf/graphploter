// 式を書き換えた後に残る、前の式の計算を捨てる決まり（plotClient.ts の dropStale・exactClient.ts）。Worker に依存しない部分だけで、テストから使う。
//
// 1 字ずつ打つと、途中の式も計算される。途中の式の計算が長い（10 秒を超える行もある）と、打ち終えた式は、それが終わるまで始まらなかった。
// 計算エンジンは途中で止められないので、計算担当ごと作り直す。作り直しには時間がかかるので、短い計算は終わるのを待つ。
// 捨てるのは「もう画面に無い文」の計算だけ。今の文の計算は、どれだけ長くても捨てない（機械の速さで答えが変わらないように）

/** 古い計算を始めてから、捨てるまでの時間。これより短い計算は、計算担当を作り直すより、待つほうが早い */
export const DROP_AFTER_MS = 1500

/** 担当ごとの、今計算している頼み（担当は届いた順に 1 つずつ計算するので、待っている頼みの先頭）。pending は頼んだ順 */
export function heads<P extends { worker: number }>(pending: Iterable<[number, P]>): [number, P][] {
  const seen = new Set<number>()
  return [...pending].filter(([, p]) => !seen.has(p.worker) && seen.add(p.worker))
}

/** 行ごとの、最後に計算を頼んだときの文（自分の式と、渡したほかの行の文。スライダーの値は入れない） */
export class AskedText {
  private asked = new Map<number, { latex: string; context: string }>()

  note(id: number, latex: string, context: string) {
    this.asked.set(id, { latex, context })
  }

  /** 頼んだ後に、文が変わったか。値だけの変化（スライダー・▶）は、前の計算の図も見せるので数えない */
  outdated(id: number, latex: string, context: () => string): boolean {
    const was = this.asked.get(id)
    return was !== undefined && (was.latex !== latex || was.context !== context())
  }

  forget(id: number) {
    this.asked.delete(id)
  }
}
