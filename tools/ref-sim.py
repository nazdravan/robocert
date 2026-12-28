#!/usr/bin/env python3
"""Simularea de referință a exemplelor originale din Robocert 1.10.

Robocert 1.10 nu are documentație, iar exe-ul vechi rulează doar pe Windows.
Comportamentul lui a fost dedus cu acest script, scris independent de programul
în Rust: o interpretare minimă a limbajului (doar comenzile din exemple, în rusă),
cu ciclurile pe o stivă de execuție și săriturile prin text, ca în original.

    python3 tools/ref-sim.py            # exemplele pe câmpul 16 × 20, ca în program
    python3 tools/ref-sim.py --search   # caută colțul, direcția și sensul de rotire

Fără argumente, afișează pentru fiecare exemplu rezultatul și numărul de linii
desenate. Aceste numere sunt cele din testul `vm::tests::examples_match_reference`:
dacă se schimbă execuția în `src/vm.rs`, rezultatele trebuie să rămână aceleași.

`--search` încearcă toate colțurile (și centrul), cele 8 direcții și ambele sensuri
de rotire și arată combinațiile la care cel puțin 3 exemple rulează fără să iasă
din câmp. Așa s-a aflat că robotul pornește din (0, 0), privind spre est, și se
rotește în sensul acelor de ceasornic.
"""
import pathlib
import re
import sys

def rtf(p):
    s=open(p,'rb').read().decode('latin1')
    s=re.sub(r"\\'([0-9a-f]{2})",lambda m:bytes([int(m.group(1),16)]).decode('cp1251'),s)
    s=re.sub(r'\{\\fonttbl.*?\}\}|\{\\colortbl.*?\}','',s,flags=re.S)
    s=re.sub(r'\\par(?![a-z])','\n',s); s=re.sub(r'\\[a-z]+-?\d* ?','',s); s=s.replace('{','').replace('}','')
    return [l.strip() for l in s.splitlines() if l.strip()]
D8=[(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1)]  # clockwise in screen coords (y down)
def run(lines,W,H,pos,d,cw=True):
    procs={}; i=0
    while not lines[i].startswith('НАЧАЛО'):
        if lines[i].startswith('ПРОЦЕДУРА'):
            n=lines[i].split(None,1)[1].upper(); j=i
            while not lines[j].startswith('КОНЕЦ ПРОЦЕДУРЫ'): j+=1
            procs[n]=(i+1,j); i=j
        i+=1
    def match(k,opn,cls,others=()):
        dep=0; j=k
        while True:
            j+=1; L=lines[j]
            if L.startswith(opn): dep+=1
            elif L.startswith(cls) or (dep==0 and any(L.startswith(o) for o in others)):
                if dep==0: return j
                if L.startswith(cls): dep-=1
    x,y=pos; seg={}; steps=0
    def ahead(): return x+D8[d][0], y+D8[d][1]
    def inside(p): return 0<=p[0]<=W and 0<=p[1]<=H
    def key(a,b): return (min(a,b),max(a,b))
    def cond(c):
        neg=c.startswith('НЕ ')
        a=ahead()
        v = (not inside(a)) if 'КРАЙ' in c else (key((x,y),a) in seg or not inside(a))
        return v!=neg
    stack=[]; calls=[]; pc=i+1; end_main=None
    while True:
        steps+=1
        if steps>200000: return 'inf',seg
        L=lines[pc]
        if L.startswith('*'): pc+=1; continue
        if L.startswith('КОНЕЦ АЛГОРИТМА'): return 'ok',seg
        if L in('ШАГ','ПРЫЖОК'):
            a=ahead()
            if not inside(a): return 'OUT@%d'%pc,seg
            if L=='ШАГ': seg[key((x,y),a)]=1
            x,y=a; pc+=1; continue
        if L.startswith('ПОВОРОТ'):
            n=int(L.split()[1])//45; d=(d+(n if cw else -n))%8; pc+=1; continue
        if L.startswith('ЦИКЛ. ВЫПОЛНИТЬ'):
            n=int(L.split()[2]); stack.append([pc,n]); 
            if n<=0: stack.pop(); pc=match(pc,'ЦИКЛ','КОНЕЦ ЦИКЛА')+1; continue
            pc+=1; continue
        if L.startswith('ЦИКЛ. ВЫПОЛНЯТЬ ПОКА'):
            c=L.split('ПОКА ')[1]
            if cond(c): stack.append([pc,None]); pc+=1
            else: pc=match(pc,'ЦИКЛ','КОНЕЦ ЦИКЛА')+1
            continue
        if L.startswith('КОНЕЦ ЦИКЛА'):
            top=stack.pop()
            if top[1] is None: pc=top[0]
            else:
                top[1]-=1
                if top[1]>0: stack.append(top); pc=top[0]+1
                else: pc+=1
            continue
        if L.startswith('УСЛОВИЕ. ЕСЛИ'):
            c=L.split('ЕСЛИ ')[1]
            if cond(c): pc+=1
            else:
                j=match(pc,'УСЛОВИЕ','КОНЕЦ УСЛОВИЯ',('ИНАЧЕ',)); pc=j+1
            continue
        if L=='ИНАЧЕ': pc=match(pc,'УСЛОВИЕ','КОНЕЦ УСЛОВИЯ')+1; continue
        if L in('ТОГДА','КОНЕЦ УСЛОВИЯ') or L.startswith('ЦВЕТ') or L in('УНИЧТОЖИТЬ','ВОССТАНОВИТЬ'): pc+=1; continue
        if L.startswith('ВЫПОЛНИТЬ'):
            n=L.split(None,1)[1].upper(); calls.append(pc+1); pc=procs[n][0]; continue
        if L.startswith('КОНЕЦ ПРОЦЕДУРЫ'): pc=calls.pop(); continue
        return 'UNK '+L,seg


def main() -> None:
    W, H = 16, 20
    examples = pathlib.Path(__file__).resolve().parent.parent / "tests/originale"
    progs = {p.name: rtf(p) for p in sorted(examples.glob("*.rbc"))}
    if "--search" not in sys.argv[1:]:
        for name, lines in progs.items():
            result, seg = run(lines, W, H, (0, 0), 0, True)
            print(f"{name:18} {result:8} linii: {len(seg)}")
        return
    corners = [((0, 0), "TL"), ((W, 0), "TR"), ((0, H), "BL"), ((W, H), "BR"), ((W // 2, H // 2), "C")]
    for cw in (True, False):
        for pos, pn in corners:
            for d in range(8):
                res = {n: run(L, W, H, pos, d, cw)[0] for n, L in progs.items()}
                ok = sum(v == "ok" for v in res.values())
                if ok >= 3:
                    print("ceas" if cw else "invers", pn, d, ok, res)


if __name__ == "__main__":
    main()
