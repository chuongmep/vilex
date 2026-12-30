import sys
f=open(sys.argv[1],'w',encoding='utf8')
for l in iter(sys.stdin.readline,''): f.write(l); f.flush()
