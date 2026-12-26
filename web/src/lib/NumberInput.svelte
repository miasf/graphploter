<script lang="ts">
  // 数値の入力欄。スマホでは端末の数字キーボードではなく、サイトの数式キーボードで入力する。
  // 2π や 1/3 のような式も書ける（値に直して onChange に渡す）。
  // onExpr を渡した欄は、a・2a+1 のようなパラメータの式も書ける（文書 20 の PF0）: 式は App が今のスライダーの値で計算し、
  // 欄の set 関数で値を入れる（exprState が結果）。欄には書いた式を出したままにする（D4）
  import { evalNumber } from './evalExpr'
  import { fieldNumber, type FieldState } from './fieldExprs'
  import MathInput from './MathInput.svelte'
  import { prettyName } from './params'

  interface Props {
    value: number
    label: string
    onChange: (value: number) => void
    /** 表示されたらすぐ入力を始める */
    autofocus?: boolean
    /** 入力欄から出た・エンターを押したとき */
    onDone?: () => void
    /** 値を欄に書くときの形（例: 小数第1位まで）。無ければ有効数字 12 桁 */
    format?: (value: number) => string
    /** 枠を消して文字のように見せる（入力中だけ枠を出す） */
    plain?: boolean
    /** 式で決めているときの式（LaTeX）。あれば欄にはこれを出し、value で書き換えない */
    expr?: string
    /** パラメータを使う式を書いた（latex）・数に戻した（null）。無い欄は今までどおり数と定数だけ */
    onExpr?: (latex: string | null) => void
    /** App が計算した式の結果。誤りなら赤い枠と理由、値なら title に今の値 */
    exprState?: FieldState
    /** 数として読めないわけ（読めたら空）。欄の外に文を出すとき */
    onProblem?: (why: string) => void
  }
  let { value, label, onChange, autofocus = false, onDone, format, plain = false, expr, onExpr, exprState, onProblem }: Props = $props()

  /** 入力欄の中身（LaTeX） */
  let text = $state('')
  /** 最後に外へ知らせた値。これと違う値が来たときだけ「外から変わった」とみなして欄を書き換える */
  let emitted: number | null = null
  let invalid = $state(false)
  /** 読めない理由（欄に重ねる説明）。文字（a など）を書いたときは、この欄ではスライダーを使えないことを言う（BF23） */
  let why = $state('数値として読めません')
  /** 入力中か。入力中は、外から値が変わっても欄を書き換えない */
  let editing = false
  /** 欄に出している式（expr が外から変わった・外れたことを見分ける） */
  let shownExpr: string | undefined = undefined

  const show = (v: number) => (format ? format(v) : String(Number(v.toPrecision(12)))) // 0.30000000000000004 → 0.3

  $effect(() => {
    const e = expr
    const v = value
    // 式で決めている欄: 値が動いても欄の文字は式のまま（D4。value で書き直すと書いた式が消える。文書 20 の 6 章）
    if (e !== undefined) {
      emitted = v
      if (e !== shownExpr) {
        shownExpr = e
        if (!editing) {
          text = e
          invalid = false
        }
      }
      return
    }
    // 式が外れた（数を書いた・⟲・表示範囲のリセットなど）: 入力中でなければ今の値を書く
    if (shownExpr !== undefined) {
      shownExpr = undefined
      emitted = v
      if (!editing) {
        text = show(v)
        invalid = false
      }
      return
    }
    if (v !== emitted) {
      emitted = v
      // 入力中に知らせた値が範囲の端にそろえられて戻ってきた（下限 0.25 の欄で 0.25 → 0.2 と消した途中など）ときも、
      // ここで書き換えると打っている途中の文字が消えて先へ進めない。欄を出たときに書き直す
      if (editing) return
      text = show(v)
      invalid = false
    }
  })

  /**
   * 入力欄から出たとき: 入れた値が範囲の端にそろえられていた・数値として読めない（空など）なら、実際の値を書く
   * （欄の文字と、実際に使っている値が食い違ったままにしない）。式で決めている欄は、決めている式に戻す（打ちかけの読めない式を残さない）
   */
  function finish() {
    editing = false
    if (expr !== undefined) {
      if (text !== expr) {
        text = expr
        invalid = false
      }
      return
    }
    const r = evalNumber(text, () => {})
    if (r && ('error' in r || r.value !== value)) {
      emitted = value
      text = show(value)
      invalid = false
    }
  }

  function run() {
    const r = evalNumber(text, run)
    if (r === null) return // 計算エンジンの準備待ち（できたら run が呼ばれる）
    const named = 'error' in r && /変数 '.+?' はここでは使えません/.test(r.error)
    // 名前（a など）を使う式: App に渡して、今のスライダーの値で計算してもらう（赤くしない。App の結果を待つ）
    if (named && onExpr) {
      invalid = false
      onProblem?.('')
      onExpr(text)
      return
    }
    invalid = 'error' in r
    why = named ? 'この欄は数と π などの定数で書きます（a などの文字・スライダーは使えません）' : '数値として読めません'
    onProblem?.(invalid ? why : '')
    if ('value' in r) {
      // 数・定数を書いた: 式を外して、今までどおり数の欄（D4）
      if (expr !== undefined) onExpr?.(null)
      if (r.value !== emitted) {
        emitted = r.value
        onChange(r.value)
      }
    }
  }

  /** 式で決めている欄の誤り（App が計算した結果） */
  const exprError = $derived(expr !== undefined && !invalid && exprState && 'error' in exprState ? exprState.error : null)
  const title = $derived(
    invalid
      ? why
      : exprError
        ? exprError
        : expr !== undefined && exprState && 'value' in exprState
          ? `= ${fieldNumber(exprState.value)}（${exprState.uses.length > 0 ? `${exprState.uses.map(prettyName).join(', ')} で動きます` : '式で決めています'}）。欄に数を書くと式が外れます`
          : undefined,
  )
</script>

<div class="num" class:invalid={invalid || exprError !== null} class:plain {title}>
  <MathInput
    small
    value={text}
    {label}
    {autofocus}
    onFocusChange={(f) => {
      if (f) editing = true
      else {
        finish()
        onDone?.()
      }
    }}
    onEnter={() => onDone?.()}
    onInput={(v) => {
      text = v
      run()
    }}
  />
</div>

<style>
  .num {
    min-width: 0;
  }
  .invalid :global(math-field) {
    border-color: #c74440;
  }
  /* 枠を消して文字のように見せる。押せることが分かるよう下に点線を引き、入力中だけ枠を出す */
  .plain :global(math-field.small) {
    padding: 0 2px;
    border-color: transparent;
    border-bottom: 1px dashed var(--border-strong);
    border-radius: 0;
    background: transparent;
    font-size: 13px;
  }
  .plain :global(math-field.small:focus-within) {
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
  }
</style>
