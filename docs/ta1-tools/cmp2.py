"""cmp2.py 前の行.tsv 前の答え.tsv 後の行.tsv 後の答え.tsv: 行の並びが違っても、同じ式（定義・スライダーまで同じ）の種類の文を比べる"""
import sys, re
r = lambda f: open(f).read().split('\n')
def table(rows, ans):
    return {tuple(a.split('\t')[1:]): b.split('\t') for a, b in zip(r(rows), r(ans)) if '\t' in a}
old, new = table(sys.argv[1], sys.argv[2]), table(sys.argv[3], sys.argv[4])
same = kind = 0
loose = lambda t: re.sub(r'[\d.,×⁰¹²³⁴⁵⁶⁷⁸⁹]+', '#', t)
for k, a in old.items():
    b = new.get(k)
    if b is None:
        continue
    if len(a) > 1 and len(b) > 1 and loose(a[1]) != loose(b[1]):
        kind += 1
        print('■', (k[-2][-160:] + ' ; ' + k[-1])[-260:]); print('   前', a[1][:220]); print('   後', b[1][:220])
    else:
        same += 1
print('同じ', same, '種類の文が違う', kind, '前だけにある行', sum(k not in new for k in old))
