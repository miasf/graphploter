<script lang="ts">
  // 確率の推移（マルコフ連鎖）の ⚙ の項目（文書 30 の DF11）。計算エンジンの側は core/src/views/chain.rs（鍵の意味もそこの表）
  // 入り切りのスイッチはいちばん上で、中身の欄はその下に出す（押しても、押した所は動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import MathInput from '../MathInput.svelte'
  import { latexToText } from '../latex.ts'
  import { clearedPlaces, evenStart, isCourse, isHiddenStates, startOf, stateNames } from '../chainView'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.chain === true)
  /** 見えない状態の列の行・時刻ごとの推移の行（図の形が違うので、使う欄だけを出す） */
  const hidden = $derived(isHiddenStates(item.latex))
  const course = $derived(isCourse(item.latex))
  const names = $derived(stateNames(item))
  const start = $derived(startOf(item))
  const path = $derived(item.view?.mcplay === 'path')
  const moved = $derived(Object.keys(clearedPlaces(item.view)).length > 0)
  const steps = $derived(Number(item.view?.[path ? 'mcwalk' : 'mcn'] ?? (path ? 100 : 20)))
  const stepKey = $derived(path ? 'mcwalk' : 'mcn')

  /** 初めの分布の式の欄に出す LaTeX（画面だけの鍵 panel.… に覚える） */
  const LATEX = 'panel.mcinitLatex'
  let unread = $state(false)
  function putStart(latex: string) {
    if (latex.trim() === '') return
    try {
      const text = latexToText(latex).trim()
      unread = false
      // 整数だけの文は状態の番号の意味になるので、式としては送らない
      if (!/^\d+$/.test(text)) onView({ mcinit: text, [LATEX]: latex })
    } catch {
      unread = true
    }
  }
  function chooseStart(v: string) {
    unread = false
    if (v === 'expr') putStart(evenStart(names.length))
    else onView({ mcinit: v === '0' ? undefined : Number(v), [LATEX]: undefined })
  }
</script>

{#snippet ownNames()}
  <label class="chain-row">
    <span class="label">状態の名前</span>
    <input type="text" value={String(item.view?.mcnames ?? '')} placeholder="晴れ, 雨（空なら番号）" autocapitalize="off" autocomplete="off" spellcheck="false" onchange={(e) => onView({ mcnames: e.currentTarget.value.trim() || undefined })} />
  </label>
{/snippet}

{#if !hidden}
<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ chain: e.currentTarget.checked || undefined })} />
  {course ? '推移の図（横が時刻、縦が状態）' : '推移の図（状態の丸と、確率の矢印）'}
</label>
{/if}
{#if hidden}
  {@render ownNames()}
{:else if on && course}
  {@render ownNames()}
  <div class="chain-row">
    <span class="label">歩数</span>
    <span class="value"><EditableValue chars={7} value={Number(item.view?.mcn ?? 10)} label="歩数" onChange={(v) => v >= 1 && onView({ mcn: Math.round(v) })} {...field('view.mcn')} /></span>
  </div>
{:else if on}
  <div class="sliders">
    <span class="label">確率の向き</span>
    <select value={item.view?.mcby === 'cols' ? 'cols' : 'rows'} aria-label="確率の向き" onchange={(e) => onView({ mcby: e.currentTarget.value === 'cols' ? 'cols' : undefined })}>
      <option value="rows">行 i → 列 j（行の和が 1）</option>
      <option value="cols">列 j → 行 i（列の和が 1）</option>
    </select>
  </div>
  {@render ownNames()}
  <div class="sliders">
    <span class="label">初めの分布</span>
    <select value={String(start)} aria-label="初めの分布" onchange={(e) => chooseStart(e.currentTarget.value)}>
      {#each names as name, k (k)}
        <option value={String(k)}>{name} から始める</option>
      {/each}
      <option value="expr">割合を式で書く</option>
    </select>
  </div>
  <!-- 決め方を替えても下の欄が動かないように、式の欄はいつも場所を取る -->
  <div class="chain-row start" class:off={start !== 'expr'} class:unread title={unread ? '式がまだ読めません（前の式のまま描いています）' : undefined}>
    <span class="label">割合の式</span>
    {#if start === 'expr'}
      <MathInput small value={String(item.view?.[LATEX] ?? item.view?.mcinit ?? '')} placeholder="(1/2, 1/2)" label="初めの分布の式（状態の順の組か、ほかの行の名前）" onInput={putStart} />
    {:else}
      <span class="hint">図の丸をたたいても選べます</span>
    {/if}
  </div>
  <div class="sliders">
    <span class="label">▶ で</span>
    <select value={path ? 'path' : 'spread'} aria-label="▶ で動かすもの" onchange={(e) => onView({ mcplay: e.currentTarget.value === 'path' ? 'path' : undefined })}>
      <option value="spread">分布を 1 ステップずつ進める</option>
      <option value="path">1 本の標本経路を描く</option>
    </select>
  </div>
  <div class="chain-row">
    <span class="label">歩数</span>
    <span class="value"><EditableValue chars={7} value={steps} label="歩数" onChange={(v) => v >= 1 && onView({ [stepKey]: Math.round(v) })} {...field(`view.${stepKey}`)} /></span>
  </div>
  <div class="sliders">
    <span class="label">丸の並べ方</span>
    <select value={item.view?.mclayout === 'line' ? 'line' : 'circle'} aria-label="丸の並べ方" onchange={(e) => onView({ ...clearedPlaces(item.view), mclayout: e.currentTarget.value === 'line' ? 'line' : undefined })}>
      <option value="circle">円の上</option>
      <option value="line">横 1 列</option>
    </select>
  </div>
  <label class="check">
    <input type="checkbox" checked={item.view?.mcbars !== false} onchange={(e) => onView({ mcbars: e.currentTarget.checked ? undefined : false })} />
    割合の棒を並べる
  </label>
  <div class="places">
    <button type="button" disabled={!moved} onclick={() => onView(clearedPlaces(item.view))}>動かした丸を戻す</button>
    <button type="button" onclick={() => onView({ mcframe: undefined, ...clearedPlaces(item.view) })}>今の表示範囲に合わせる</button>
  </div>
{/if}

<style>
  .chain-row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 8px;
    min-height: 28px;
  }
  .chain-row input {
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
  }
  .chain-row .value {
    text-align: left;
  }
  .start {
    min-height: 48px;
  }
  .start.off .label {
    opacity: 0.5;
  }
  .start.unread {
    opacity: 0.6;
  }
  .places {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .places button {
    padding: 4px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .places button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
