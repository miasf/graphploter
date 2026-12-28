<script lang="ts">
  // 積分核 K(x, y) と積分方程式の図の ⚙。計算の側は core/src/views/kernel.rs（鍵の名前の一覧はその頭）。
  // 展開の 4 つの見方（元・1 項・足した所まで・差）は 1 つの選ぶ欄。使わない項目は消さずに薄くする（選び直しても、ほかの項目が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const show = $derived(String(item.view?.ikShow ?? ''))
  /** 固有値の式（解の図・1 行の積が無い）・解の行にできない式 */
  const eigen = $derived(/固有値/.test(item.kind ?? ''))
  const open = $derived(/積分方程式: /.test(item.kind ?? '') || item.view?.ikC !== undefined)
  const line = $derived(!eigen && show === 'row')
  const bars = $derived(line && item.view?.ikBars === true)
  const series = $derived(!eigen && (show === 'svd' || show === 'steps'))
  const PARTS: Record<string, [string, string][]> = {
    svd: [['', '元の核 K'], ['term', '選んだ 1 項'], ['sum', '足した所まで'], ['rest', '元との差']],
    steps: [['', '解 u'], ['term', '選んだ 1 項'], ['sum', '足した所まで'], ['rest', '解との差']],
  }
  const TITLE = '欄に式を書いています（欄に数を書くと式が外れます）'
  const bound = (key: string) => item.fieldExprs?.[`view.${key}`] !== undefined
  const num = (key: string, initial: number) => {
    const v = Number(item.view?.[key] ?? initial)
    return Number.isFinite(v) ? v : initial
  }
  const terms = $derived(num('ikR', 1))
</script>

{#snippet slider(key: string, label: string, from: number, to: number, step: number, initial: number, off: boolean, whole: boolean)}
  <div class="row" class:off>
    <span class="name">{label}</span>
    <input
      type="range"
      min={from}
      max={Math.max(to, num(key, initial))}
      {step}
      value={num(key, initial)}
      disabled={off || bound(key)}
      title={bound(key) ? TITLE : undefined}
      aria-label={label}
      oninput={(e) => onView({ [key]: e.currentTarget.valueAsNumber })}
    />
    <EditableValue chars={5} value={num(key, initial)} {label} disabled={off} onChange={(v) => (!whole || v >= from) && onView({ [key]: whole ? Math.round(v) : v })} {...field(`view.${key}`)} />
  </div>
{/snippet}

<label class="row" class:off={eigen}>
  <span class="name">見る図</span>
  <select value={show} disabled={eigen} onchange={(e) => onView({ ikShow: e.currentTarget.value || undefined })}>
    <option value="">解</option>
    {#if !open}<option value="row">核と、選んだ x₀ の 1 行の面積</option>{/if}
    <option value="svd">核の展開（特異値の順）</option>
    <option value="steps">くり返しの展開</option>
  </select>
</label>
<label class="row" class:off={!series}>
  <span class="name">展開の見る所</span>
  <select value={String(item.view?.ikPart ?? '')} disabled={!series} onchange={(e) => onView({ ikPart: e.currentTarget.value || undefined })}>
    {#each PARTS[show === 'steps' ? 'steps' : 'svd'] as [key, name] (key)}
      <option value={key}>{name}</option>
    {/each}
  </select>
</label>
{@render slider('ikR', eigen ? '固有関数の番号' : '項の数（番号）', 1, 12, 1, 1, !series && !eigen, true)}
{#if open}
  {@render slider('ikC', '足す関数の倍率 C', -3, 3, 0.05, 0, show !== '', false)}
{:else if !eigen}
  <p class="hint" class:off={!line}>選んだ x₀ は、図の点をつかんで動かします</p>
  <label class="check" class:off={!line}>
    <input type="checkbox" checked={item.view?.ikBars === true} disabled={!line} onchange={(e) => onView({ ikBars: e.currentTarget.checked || undefined })} />
    面積を棒にする（行列の 1 行）
  </label>
  {@render slider('ikN', '棒の数', 1, 40, 1, 8, !bars, true)}
  <label class="row" class:off={!bars}>
    <span class="name">点の取り方</span>
    <select value={String(item.view?.ikRule ?? '')} disabled={!bars} onchange={(e) => onView({ ikRule: e.currentTarget.value || undefined })}>
      <option value="">等間隔（重みはどれも同じ）</option>
      <option value="gauss">ガウスの点（重みは点ごとに違う）</option>
    </select>
  </label>
{/if}
{#if series && terms > 1}
  <p class="hint">足す項は有限個です。無限に足した和が収束するかは、式の下の説明に別に書いています</p>
{:else}
  <p class="hint">&nbsp;</p>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 8em;
  }

  .row input,
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }

  .hint {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--muted);
  }

  .off {
    opacity: 0.5;
  }
</style>
