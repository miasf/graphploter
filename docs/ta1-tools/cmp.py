"""cmp.py 前.tsv 後.tsv 行.tsv 出力: 種類の文の違う行を見せ、違う行（流し直す分）を出力に書く"""
import sys
a = open(sys.argv[1]).read().split('\n')
b = open(sys.argv[2]).read().split('\n')
rows = open(sys.argv[3]).read().split('\n')
out = open(sys.argv[4], 'w')
print(len(a), len(b), len(rows))
n = 0
for x, y, r in zip(a, b, rows):
    if x == y:
        continue
    n += 1
    out.write(r + '\n')
    p, q = x.split('\t'), y.split('\t')
    if len(p) > 1 and len(q) > 1 and p[1] != q[1]:
        c = r.split('\t')
        print('■', p[0][-60:], '|', (c[5] + ' ; ' + c[-1])[-200:] if len(c) > 5 else '')
        print('   前', p[1][:300])
        print('   後', q[1][:300])
print('違う行', n)
