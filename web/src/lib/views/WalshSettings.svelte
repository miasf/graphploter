<script lang="ts">
  // ブール関数のスペクトル・多重線形の拡張の ⚙ の項目（文書 32 の BA4）。値は item.view に入れる。鍵の意味は core/src/views/walsh.rs の表。
  // - walsh(f) の行: 立方体に重ねる模様（棒をたたいても選べる）と、下の足した分を出すか
  // - mle(f) の行で変数が 3 個以上: 横・奥に使わない変数の値（切り口）。名前は計算エンジンが絵に付けて渡す（scene.surface）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const bars = $derived(item.scene?.fills.find((l) => l.pick === 'wpick') ?? null)
  const spectrum = $derived((item.scene?.fills.length ?? 0) > 0)
  const cuts = $derived(item.scene?.surface?.names ?? [])
  /** 「組 xz: 係数 1/4」の、組の名前だけ */
  const setName = (tag: string) => tag.replace(/^組 /, '').replace(/: 係数 .*$/, '')
  const cutValue = (k: number) => {
    const v = Number(item.view?.[`mat${k + 2}`] ?? 0.5)
    return Number.isFinite(v) ? v : 0.5
  }
</script>

{#if spectrum}
  <div class="sliders">
    <span class="label">立方体の模様</span>
    <select value={String(item.view?.wpick ?? '')} disabled={!bars} aria-label="立方体に重ねる模様（変数の組）" onchange={(e) => onView({ wpick: e.currentTarget.value === '' ? undefined : Number(e.currentTarget.value) })}>
      <option value="">重ねない（棒をたたいても選べます）</option>
      {#each (bars?.tags ?? []).slice(0, 256) as tag, k (k)}
        <option value={String(k)}>{setName(tag)}</option>
      {/each}
    </select>
  </div>
  <label class="check">
    <input type="checkbox" checked={item.view?.wsum !== false} onchange={(e) => onView({ wsum: e.currentTarget.checked ? undefined : false })} />
    下に、足した分と (−1)^f を並べる
  </label>
{/if}
{#each cuts as name, k (k)}
  <div class="sliders">
    <span class="label">{name} の値</span>
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      value={cutValue(k)}
      disabled={field(`view.mat${k + 2}`).expr !== undefined}
      aria-label={`切り口の ${name} の値（0 から 1 まで）`}
      oninput={(e) => onView({ [`mat${k + 2}`]: e.currentTarget.valueAsNumber })}
    />
    <span class="value"><EditableValue chars={5} value={cutValue(k)} label={`切り口の ${name} の値`} onChange={(v) => v >= 0 && v <= 1 && onView({ [`mat${k + 2}`]: v })} {...field(`view.mat${k + 2}`)} /></span>
  </div>
{/each}
