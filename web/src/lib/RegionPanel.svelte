<script lang="ts">
  // 設定の「表示範囲」の、形の欄: 直方体・球・円柱・トーラス・式。形の並びはいつも一番上の同じ所にあり、直方体を押せば今までの範囲に戻る。
  // 直方体の 3 組の欄は children（円柱の高さ・式で書くときに探す範囲にも使う）
  import type { Snippet } from 'svelte'
  import MathInput from './MathInput.svelte'
  import { REGION_NAMES, REGION_SHAPES, regionLatex, regionText, withShape, type RegionSpec } from './regionShape'
  import { convertLatexToMarkup } from 'mathlive'

  interface Props {
    spec: RegionSpec
    /** 見ている空間の次元 */
    n: number
    /** 今の範囲の半幅の一番小さいもの（スライダーの端・初めの大きさ） */
    half: number
    flat: boolean
    /** 計算エンジンが読めなかったわけ（枠を作るとき） */
    error: string
    onChange: (spec: RegionSpec) => void
    /** 4 次元以上で、範囲が世界と一緒に回るか（3 次元なら undefined） */
    turning?: boolean
    onTurning: (on: boolean) => void
    children: Snippet
  }
  let { spec, n, half, flat, error, onChange, turning, onTurning, children }: Props = $props()

  const text = $derived(regionText(spec, n))
  const why = $derived(text.problem ?? error)
  const numeric = (s: string) => (/^\s*\d+(\.\d+)?\s*$/.test(s) ? Number(s) : null)
  const set = (change: Partial<RegionSpec>) => onChange({ ...spec, center: [...spec.center], ...change })
  const setCenter = (k: number, v: string) => set({ center: spec.center.map((c, i) => (i === k ? v : c)) as RegionSpec['center'] })
  const step = $derived(half >= 20 ? 1 : half >= 2 ? 0.1 : half / 100)
  const max = $derived(Number((half * 1.5).toPrecision(2)))
</script>

{#snippet size(key: 'radius' | 'tube', name: string)}
  {@const v = numeric(spec[key])}
  <label class="size">
    <span>{name}</span>
    <input type="range" min={step} {max} {step} value={v ?? max / 2} disabled={v === null} aria-label={name}
      title={v === null ? '欄の式で決めています（数を書くと、スライダーで動かせます）' : name}
      oninput={(e) => set({ [key]: String(Number(e.currentTarget.value)) })} />
    <MathInput small keyboardToggle={false} value={spec[key]} label="{name}（スライダーの名前も書けます）" onInput={(l) => l !== spec[key] && set({ [key]: l })} />
  </label>
{/snippet}

<div class="shapes" role="radiogroup" aria-label="表示範囲の形">
  {#each REGION_SHAPES as s (s)}
    <button role="radio" aria-checked={spec.shape === s} onclick={() => spec.shape !== s && onChange(withShape(spec, s, half))}>{REGION_NAMES[s]}</button>
  {/each}
</div>
{#if spec.shape !== 'box'}
  <div class="form">
    {#if spec.shape === 'formula'}
      <MathInput value={spec.formula} label="表示範囲の条件" placeholder="x^2+y^2\le4" onInput={(l) => l !== spec.formula && set({ formula: l })} />
    {:else}
      {@render size('radius', spec.shape === 'torus' ? '輪の半径' : '半径')}
      {#if spec.shape === 'torus'}{@render size('tube', '管の半径')}{/if}
      <div class="size">
        <span>中心</span>
        <div class="center">
          {#each spec.shape === 'cylinder' ? ['x', 'y'] : ['x', 'y', 'z'] as c, k (c)}
            <MathInput small keyboardToggle={false} value={spec.center[k]} label="中心の {c}" onInput={(l) => l !== spec.center[k] && setCenter(k, l)} />
          {/each}
        </div>
      </div>
      <div class="formula">{@html convertLatexToMarkup(regionLatex(spec, n))}</div>
    {/if}
    <!-- 誤りは、出入りしても欄が動かないように、1 行分をいつも空けておく -->
    <p class="why" role="status">
      {why || (flat ? '2D では、見ている平面での切り口の中だけを描きます' : '')}
      {#if !flat && text.inside && text.outside}
        <button class="secondary small" onclick={() => set({ formula: text.inside })}>≤ にする</button>
        <button class="secondary small" onclick={() => set({ formula: text.outside })}>≥ にする</button>
      {/if}
    </p>
  </div>
  {#if turning !== undefined}
    <label class="check"><input type="checkbox" checked={turning} onchange={(e) => onTurning(e.currentTarget.checked)} /> 世界と一緒に回す</label>
  {/if}
  {#if spec.shape === 'cylinder' || spec.shape === 'formula'}<p class="box-note">{spec.shape === 'cylinder' ? '高さ' : '探す範囲（この箱の中で、条件に合う所が枠になります）'}</p>{/if}
{/if}
{@render children()}

<style>
  .shapes {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    margin-bottom: 10px;
    border: 1px solid var(--border-strong);
    border-radius: 9px;
    overflow: hidden;
  }
  .shapes button {
    min-height: 36px;
    padding: 0 2px;
    border: 0;
    border-left: 1px solid var(--border);
    border-radius: 0;
    background: var(--bg);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
  }
  .shapes button:first-child {
    border-left: 0;
  }
  .shapes button[aria-checked='true'] {
    background: var(--accent-soft, #e3f1ee);
    color: var(--accent, #07685c);
    font-weight: 700;
  }
  /* 形を選び替えても下の欄が動かないように、一番高いトーラスの高さをいつも空けておく */
  .form {
    display: grid;
    align-content: start;
    min-height: 236px;
    gap: 8px;
  }
  .size {
    display: grid;
    grid-template-columns: 5.2em 1fr 84px;
    align-items: center;
    gap: 10px;
    font-size: 13px;
  }
  .size input[type='range'] {
    width: 100%;
    min-width: 0;
  }
  .center {
    grid-column: 2 / 4;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
    grid-auto-flow: column;
    gap: 6px;
  }
  .formula {
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 8px;
    overflow-x: auto;
  }
  .why {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-height: 30px;
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    font-size: 13px;
  }
  .box-note {
    margin: 2px 0 6px;
    font-size: 12px;
    color: var(--muted);
  }
</style>
