<script lang="ts">
  // 式の行の右下の厳密値（計画 docs/plan-exact-core.md の EX5）。
  // 見つかった: 「= 厳密値」と小さく「≈ 近似値」（押すと 10 → 17 → 50 桁。D9）。答えが文字を含むなら「行に追加」（D2）。
  // 方程式の行の解（文書 8 の SC1）: 「x = ±√2」をそのまま（前に「=」を付けない）。
  // 命題論理の式（文書 8 の DM3）・論理回路の記法（文書 9）: 「= 最小の形」と「詳しく」（標準形・真理値表の欄が開く）。
  // 推定（EX11）: 「= 式 ？（推定）」を薄く（D8）。近似値は元の問題の高い精度の数値（押すと 50 桁まで）。
  // 存在しない: 理由（`$…$` の中は数式。多変数の極限の経路の式と値。文書 8 の LM3）。見つからない: 何も出さない（近似値は今までどおり値の行。高い精度の数値があれば、そこで 50 桁まで）
  // 常微分方程式の解曲線を厳密解で描いたら（文書 8 の OD2）: 「厳密解 y = … で描いています」
  // 極形式（文書 8 の区切りで利用者が決めた 8）: 値が実数でなく偏角が π の有理数倍なら、近似値の横に「= √2e^{πi/4}」
  // 示した理由（決めたこと 12。極限のはさみうち。LM4）: 厳密値の下に 1 行（「厳密解 … で描いています」と同じ置き方）
  import { convertLatexToMarkup } from 'mathlive'
  import 'mathlive/static.css'
  import type { ExactState } from './types'
  import { shortened } from './longLatex'
  import { formatApprox, sameDigits } from './valueText'
  import { keptLook } from './rowLooks.svelte'
  import LogicPanel from './LogicPanel.svelte'
  import MultiOutputPanel from './MultiOutputPanel.svelte'
  import FsmPanel from './FsmPanel.svelte'

  let { exact, onAddRow, drawn = [] }: { exact: ExactState; onAddRow?: (latex: string, opts?: { boolean?: boolean }) => void; drawn?: string[] } = $props()
  /** 厳密解で描いた解曲線の式（LaTeX。1 本なら y = …、リストなら値ごと） */
  const drawnMarkup = $derived(drawn.length > 0 ? convertLatexToMarkup(drawn.join(',\\ ')) : '')

  /** 近似値の桁: 0 は 10 桁、1 は 17 桁、2 は 50 桁 */
  const level = keptLook('exact.digits', 0)
  /** 厳密値の LaTeX を、MathLive の静的な表示（入力欄ではない）にする */
  const long = $derived(exact.kind === 'found' || exact.kind === 'guess' ? shortened(exact.latex) : null)
  const markup = $derived(exact.kind === 'found' || exact.kind === 'guess' ? convertLatexToMarkup(long?.latex ?? exact.latex) : '')
  const digitsText = $derived.by(() => {
    if (exact.kind !== 'found' && exact.kind !== 'guess') return ''
    const [re, im] = exact.approx
    // 答えが文字を含む（不定積分の原始関数など）なら近似値は無い
    if (!Number.isFinite(re)) return ''
    // 厳密値が整数・小数そのもので、近似値と同じ文字なら 1 回だけ出す（「= 3 ≈ 3」にしない）
    if (exact.kind === 'found' && sameDigits(exact.latex, formatApprox(re, im, 10))) return ''
    if (level.value === 2 && exact.digits) return exact.digits
    return formatApprox(re, im, level.value === 1 ? 17 : 10)
  })
  /** 極形式の表示（無ければ空） */
  const polarMarkup = $derived(exact.kind === 'found' && exact.polar ? convertLatexToMarkup(exact.polar) : '')
  /**
   * 文を、地の文と数式（`$…$` の中の LaTeX。多変数の極限の経路の式と値。文書 8 の LM3）に分ける。
   * 数式は文の中の大きさ（inline-math）で出す。読めない LaTeX はそのまま文字で出す
   */
  const reasonPieces = $derived(exact.kind === 'notExist' && exact.reason ? pieces(exact.reason) : [])
  /** 示した理由（はさみうち。LM4）。何個あっても 1 行に「。」でつなぐ */
  const notePieces = $derived(exact.kind === 'found' && exact.notes?.length ? pieces(exact.notes.join('。')) : [])
  function pieces(text: string): { s: string; markup: string }[] {
    return text
      .split('$')
      .map((s, k) => {
        let markup = ''
        if (k % 2 === 1) {
          try {
            markup = convertLatexToMarkup(s, { defaultMode: 'inline-math' })
          } catch {
            markup = ''
          }
        }
        return { s, markup }
      })
      .filter((p) => p.s !== '')
  }
  /** 論理式の「詳しく」の欄を開いているか（文書 9 の BL2） */
  const logicOpen = keptLook('exact.more', false)
  const logic = $derived(exact.kind === 'found' ? exact.logic : undefined)
  const multi = $derived(exact.kind === 'found' ? exact.multi : undefined)
  const fsm = $derived(exact.kind === 'found' ? exact.fsm : undefined)
  /**
   * 厳密値の式は、ふだんははみ出しを切らずに全部見せる（根号の上などが箱の計算より少し上に出るため。
   * overflow-x: auto にすると縦もスクロールになり、▲▼ が出て上が切れていた。2026-12-09）。
   * 横に収まらない長い式のときだけ、横に流せるようにする（.wide）。根号は箱より 2px ほど横にも出るので、4px までは流さない
   */
  function scrollIfWide(node: HTMLElement) {
    const update = () => {
      node.classList.remove('wide')
      if (node.scrollWidth > node.clientWidth + 4) node.classList.add('wide')
    }
    const resized = new ResizeObserver(update)
    resized.observe(node)
    const changed = new MutationObserver(update)
    changed.observe(node, { childList: true, subtree: true })
    update()
    return {
      destroy() {
        resized.disconnect()
        changed.disconnect()
      },
    }
  }
  function cycle() {
    const max = (exact.kind === 'found' || exact.kind === 'guess') && exact.digits ? 2 : 1
    level.value = level.value >= max ? 0 : level.value + 1
  }
</script>

{#if exact.kind === 'computing'}
  <p class="exact computing" aria-live="polite">厳密値を計算中…</p>
{:else if exact.kind === 'found' || exact.kind === 'guess'}
  <div class="exact" class:guess={exact.kind === 'guess'} aria-live="polite">
    {#if !(exact.kind === 'found' && exact.equation)}<span class="rel">=</span>{/if}
    <span class="exact-math" use:scrollIfWide role="math" aria-label={`厳密値 ${long?.latex ?? exact.latex}`}>{@html markup}</span>
    {#if long}<span class="parts">（{long.count.toLocaleString('ja-JP')} 成分）</span>{/if}
    {#if exact.kind === 'guess'}
      <span class="guess-mark" title="数値から推定した形です。証明ではありません">？（推定）</span>
    {/if}
    {#if digitsText}
      <button type="button" class="approx" title={`押すと、近似値の桁を ${exact.digits ? '10 → 17 → 50' : '10 → 17'} 桁の順に切り替えます（整数のような短い値は同じ表示のまま）`} onclick={cycle}>≈ {digitsText}</button>
    {/if}
    {#if polarMarkup}
      <!-- 近似値の後ろ（右）に置く: 近似値を押して桁が変わっても、極形式と近似値の右端は動かない（右寄せのため） -->
      <span class="polar" title="極形式（r e の iθ 乗）"><span class="rel">=</span> <span class="exact-math" role="math" aria-label={`極形式 ${exact.kind === 'found' ? exact.polar : ''}`}>{@html polarMarkup}</span></span>
    {/if}
    {#if exact.kind === 'found' && exact.addable && onAddRow}
      <button type="button" class="add-row" onclick={() => onAddRow?.(exact.inputLatex)}>行に追加</button>
    {/if}
    {#if logic || multi || fsm}
      <button type="button" class="add-row" aria-expanded={logicOpen.value} onclick={() => (logicOpen.value = !logicOpen.value)}>
        {logicOpen.value ? '閉じる' : fsm ? '詳しく（状態遷移表・状態図・設計）' : '詳しく（標準形・真理値表）'}
      </button>
    {/if}
  </div>
  {#if notePieces.length > 0}
    <!-- 示した理由（はさみうち。LM4）。「厳密解 … で描いています」と同じ置き方 -->
    <p class="exact drawn note" aria-live="polite">{#each notePieces as piece, k (k)}{#if piece.markup}<span class="reason-math" role="math" aria-label={piece.s}>{@html piece.markup}</span>{:else}{piece.s}{/if}{/each}</p>
  {/if}
  {#if drawnMarkup}
    <p class="exact drawn" aria-live="polite">厳密解 <span class="exact-math" use:scrollIfWide role="math" aria-label={`厳密解 ${drawn.join(', ')}`}>{@html drawnMarkup}</span> で描いています</p>
  {/if}
  {#if logic && logicOpen.value}
    <LogicPanel report={logic} {onAddRow} />
  {:else if multi && logicOpen.value}
    <MultiOutputPanel report={multi} />
  {:else if fsm && logicOpen.value}
    <FsmPanel report={fsm} />
  {/if}
{:else if exact.kind === 'notExist'}
  <!-- 地の文と数式を 1 つの箱に入れる（.exact の flex の間隔が、文の切れ目ごとに入らないように） -->
  <p class="exact not-exist" aria-live="polite">
    <span class="reason">存在しません{#if reasonPieces.length > 0}（{#each reasonPieces as piece, k (k)}{#if piece.markup}<span class="reason-math" role="math" aria-label={piece.s}>{@html piece.markup}</span>{:else}{piece.s}{/if}{/each}）{/if}</span>
  </p>
{/if}

<style>
  .exact {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 0.35em;
    margin: 0.1rem 0 0.2rem;
    font-size: 0.85rem;
    line-height: 1.2;
    color: var(--text, inherit);
  }
  .drawn {
    color: var(--muted, #777);
    font-size: 0.8rem;
  }
  .drawn .exact-math {
    font-size: 0.95rem;
  }
  .computing,
  .not-exist {
    justify-content: flex-end;
    text-align: right;
    color: var(--muted, #777);
  }
  .reason,
  .note {
    overflow-wrap: anywhere;
  }
  /* 示した理由の文は 1 つの箱（.exact の flex の間隔が文の切れ目ごとに入らないように） */
  .note {
    display: block;
    text-align: right;
  }
  .polar {
    color: var(--muted, #777);
    white-space: nowrap;
  }
  .polar .exact-math {
    font-size: 0.95rem;
  }
  .reason-math {
    font-size: 1.05em;
    white-space: nowrap;
  }
  .exact-math {
    font-size: 1.05rem;
    max-width: 100%;
  }
  /* 横に収まらない長い式だけ横に流す（縦のスクロールの印 ▲▼ を出さず、根号の上が切れないだけの余白を付ける） */
  .exact-math:global(.wide) {
    overflow-x: auto;
    overflow-y: hidden;
    padding-block: 0.3em;
  }
  .guess .exact-math,
  .guess .rel {
    opacity: 0.6;
  }
  .parts,
  .guess-mark {
    color: var(--muted, #777);
    font-size: 0.8rem;
  }
  .approx {
    border: none;
    background: transparent;
    color: var(--muted, #777);
    font: inherit;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    padding: 0 0.2em;
    word-break: break-all;
  }
  .add-row {
    font: inherit;
    font-size: 0.8rem;
    padding: 0.05rem 0.5rem;
    cursor: pointer;
  }
</style>
