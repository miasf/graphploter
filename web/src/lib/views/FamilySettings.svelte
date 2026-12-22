<script lang="ts">
  // 番号で並べる族の ⚙ の項目（文書 25 の FV21）: 番号で色分け（本数は種類の文に出る）
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()
</script>

<label class="check">
  <input type="checkbox" checked={item.view?.color === true} onchange={(e) => onView({ color: e.currentTarget.checked || undefined })} />
  番号で色分け（12 個までは 1 つずつ違う色、多ければ番号の順に変わる色）
</label>
