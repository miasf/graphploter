<script lang="ts">
  // データの点の ⚙ の項目（文書 25 の FV2）: 使った点・残差の線・ずれの小さなグラフ・ベジエの制御点を結ぶ線、
  // 平面の図形（FV12）の外接円・最小全域木・領分の色・乱数の組の標本の数（鍵は core/src/views/data/plane.rs）
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）。
  // 「点を足す」「表を貼る」は、行の LaTeX を書き換えるので FV0b が出す（中身は pointInput.ts）
  import NumberInput from '../NumberInput.svelte'
  import { isPointsLatex } from './jointRow'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const has = (name: string) => item.latex.includes(`\\operatorname{${name}}`)
  /** 平面の図形（文書 25 の FV12）の行: 行の全体が命令 1 つ（名前を付けた A = hull(P) も） */
  const plane = $derived(/^\s*(?:[A-Za-z][\w{}]*\s*=\s*)?\\operatorname\{(hull|delaunay|voronoi)\}/.exec(item.latex)?.[1])
  /** 点の並びの定義の行 `P=[(0,1),…]`・`L=[A,B]`（計算エンジンが点の並びと読んだ行）か */
  const listed = $derived(/^\s*[A-Za-z][\w{}]*\s*=\s*(?:\\left)?\[/.test(item.latex) && (isPointsLatex(item.latex) || /点の並び（/.test(item.kind ?? '')))
  /** 乱数の組の標本か（標本の数の欄を出す） */
  const sampled = $derived(plane !== undefined && (item.scene?.notes ?? []).some((n) => n.startsWith('標本の点')))
  /** 鍵・文・既定の入り切り（既定と同じ値は消す） */
  const items = $derived<(readonly [string, string, boolean])[]>([
    ...(plane || ['fit', 'interp', 'spline', 'bezier'].some(has) ? [['points', '使った点', true] as const] : []),
    ...(has('fit') ? [['residual', '点と式のずれを縦の線で見せる', true] as const, ['graph', 'ずれの小さなグラフ', true] as const] : []),
    ...(has('bezier') ? [['polygon', '制御点を結ぶ線', true] as const] : []),
    ...(plane === 'delaunay' ? [['circles', 'すべての三角形の外接円', false] as const, ['tree', '最小全域木（すべての点をつなぐ、長さの合計が最小の木）', false] as const] : []),
    ...(listed ? [['pointline', '点を順に線で結ぶ', false] as const] : []),
    ...(plane === 'voronoi' ? [['colors', '領分の色', true] as const] : []),
  ])
  function on(key: string, fallback: boolean): boolean {
    const v = item.view?.[key]
    return v === undefined ? fallback : v !== false && v !== 'false'
  }
  const count = $derived(Number(item.view?.n ?? 1000))
</script>

{#if items.length > 0}
  <div class="data-settings">
    {#each items as [key, label, fallback] (key)}
      <label class="check">
        <input type="checkbox" checked={on(key, fallback)} onchange={(e) => onView({ [key]: e.currentTarget.checked === fallback ? undefined : !fallback })} />
        {label}
      </label>
    {/each}
    {#if sampled}
      <div class="check">
        <span>標本の数 N</span>
        <NumberInput
          label="標本の数 N"
          value={count}
          onChange={(v) => {
            const n = Math.max(1, Math.floor(v))
            onView({ n: n === 1000 ? undefined : n })
          }}
        />
      </div>
    {/if}
  </div>
{/if}

<style>
  .data-settings {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>
