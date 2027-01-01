// 行の答えが、今の行の並びで計算したものかを確かめる（App.svelte の checkSheet）。
//
// 行の答えは、ほかの行の定義・条件・宣言・曲線の行を一緒に渡して計算する（App.svelte の currentDefinitions）。渡す行は、行の種類ごとの決まりで、
// 名前だけでなく並び（上の行だけ・いちばん近い上の行）でも変わる。並べ替え・削除・「元に戻す」・「やり直す」の後に、渡す行が変わったのに
// 計算し直されない行があると、開き直した時と答えが違う。種類ごとに「何が変わったらどの行を計算し直すか」を書くと、種類が増えるたびに漏れるので、
// 最後の計算で渡した文を行ごとに覚え、落ち着いたときに今の文と比べる。
// 画面・Svelte に依存しない（sheetCheck.test.ts）

/** 同じ並び・同じ式の間に、同じ行を計算し直す回数の上限。渡す文が自分の答えで変わり続ける行で、いつまでも計算しないため */
const MAX_ROUNDS = 4

export interface SheetRow {
  id: number
  latex: string
  /** 今、この行の計算に渡すほかの行の文 */
  context: () => string
}

export class SheetCheck {
  private sent = new Map<number, string>()
  private rounds = new Map<number, number>()
  private sheet = ''

  /** 行 id を、ほかの行の文 context を渡して計算した */
  note(id: number, context: string) {
    this.sent.set(id, context)
  }

  forget(id: number) {
    this.sent.delete(id)
    this.rounds.delete(id)
  }

  /** 渡す文が、最後の計算から変わった行（一度も計算していない行は入れない） */
  changed(rows: readonly SheetRow[]): number[] {
    const sheet = JSON.stringify(rows.map((r) => [r.id, r.latex]))
    if (sheet !== this.sheet) {
      this.sheet = sheet
      this.rounds.clear()
    }
    return rows.flatMap(({ id, context }) => {
      const before = this.sent.get(id)
      const round = this.rounds.get(id) ?? 0
      if (before === undefined || round >= MAX_ROUNDS || before === context()) return []
      this.rounds.set(id, round + 1)
      return [id]
    })
  }
}
