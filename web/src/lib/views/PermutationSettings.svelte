<script lang="ts">
  // 行列式の項の図の ⚙（文書 35 の DT1）。計算エンジンの側は core/src/views/permutation.rs
  // 3 次の和の行だけの項目。ほかの行にも同じ高さで出し、使えない理由を書く（行の n を変えても、下の項目が動かないように）
  import { hasTerms } from './permutationRow'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const usable = $derived(hasTerms(item, 3))
</script>

<label class="check">
  <input type="checkbox" checked={item.view?.sarrus === true} disabled={!usable && item.view?.sarrus !== true} onchange={(e) => onView({ sarrus: e.currentTarget.checked || undefined })} />
  サラスの線（3 次の行列だけ。右に 2 列を書き足して、駒を斜めに結ぶ）
</label>
