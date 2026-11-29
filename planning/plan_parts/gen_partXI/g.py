import sys,re,glob
gates=sys.argv[1:]
files=sorted(glob.glob('B*.md'))+sorted(glob.glob('R1_*.md'))+sorted(glob.glob('X*.md'))
for g in gates:
    print('==',g)
    n=0
    for f in files:
        for line in open(f,encoding='utf-8'):
            if g in line and ('|' in line or ':' in line):
                i=line.find(g)
                print(' ',f[:12],line[max(0,i-20):i+260].strip().replace('\n',' '))
                n+=1
                if n>=2: break
        if n>=2: break
