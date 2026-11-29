import re,glob,sys
PART={1:'Part 0/I',2:'Part II',3:'Part III',4:'Part III',5:'Part III',6:'Part III',7:'Part IV',8:'Part V',9:'Part VI',10:'Part VII',11:'Part VIII',12:'Part IX',13:'Part X',14:'Part XI',15:'the appendices'}
apply='--apply' in sys.argv
pat=re.compile(r'(?<![A-Za-z0-9_/.–-])D(1[0-5]|[1-9])(?![0-9A-Za-z_/–.-])(\'s)?( §)?')
total=0
for p in sorted(glob.glob('[0-9][0-9]_*.md')):
    t=open(p).read()
    m0=re.search(r'```[^\n]*\n(?:(?!```).)*?DRAFTER NOTES', t, flags=re.S)
    cut=m0.start() if m0 else len(t)
    body,notes=t[:cut],t[cut:]
    out=[];last=0;n=0
    for m in pat.finditer(body):
        k=int(m.group(1)); ctx=body[m.end():m.end()+40]; pre=body[max(0,m.start()-12):m.start()]
        if k<=2 and not (m.group(3) or re.match(r', D(?:[3-9]|1[0-5])\b', body[m.end():m.end()+6])): continue
        if p.startswith('07_') and 3<=k<=7: continue
        if re.search(r'robotics\s*$', pre): continue
        if k<=7 and re.search(r'RIN|/D[3-7]|D[3-7]/', body[max(0,m.start()-20):m.end()+40]): continue
        if re.search(r'B7|PD-', pre): continue
        rep = '§' if m.group(3) else (PART[k] + ("'s" if m.group(2) else ''))
        if m.group(3) and m.group(2): rep=PART[k]+"'s §"
        out.append(body[last:m.start()]); out.append(rep); last=m.end(); n+=1
        if not apply: print(p[:2],'|',body[max(0,m.start()-40):m.end()+25].replace('\n',' '),'=>',rep)
    out.append(body[last:])
    if apply and n: open(p,'w').write(''.join(out)+notes)
    total+=n
print('replacements',total)
