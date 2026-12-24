<script lang="ts">
  // 番号で並べる族の ⚙ の項目（文書 25 の FV21）: 番号で色分け（本数は種類の文に出る）
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  /** 漸化式の項の点（分岐図）: 2D では濃さの図（views/densityGlow.ts）。点で描いた絵には印が無いので、設定も見る */
  const dense = $derived(item.view?.dots === true || !!item.scene?.points.some((l) => l.density))
</script>

{#if dense}
<label class="check">
  <input type="checkbox" checked={item.view?.dots === true} onchange={(e) => onView({ dots: e.currentTarget.checked || undefined })} />
  1 個ずつの点で描く（入れなければ、2D では点の重なりを明るさと色にした濃さの図）
</label>
<label class="check">
  <input type="checkbox" checked={item.view?.ridges !== false} disabled={item.view?.dots === true} onchange={(e) => onView({ ridges: e.currentTarget.checked ? undefined : false })} />
  枝と濃い筋を線でつなぐ（帯の縁と中の筋は、f′(c) = 0 の点を写した f(c)、f(f(c))、… の曲線。拡大すると細かい筋が増える）
</label>
{:else}
<label class="check">
  <input type="checkbox" checked={item.view?.color === true} onchange={(e) => onView({ color: e.currentTarget.checked || undefined })} />
  番号で色分け（12 個までは 1 つずつ違う色、多ければ番号の順に変わる色）
</label>
{/if}
