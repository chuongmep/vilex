import sys
f=open(sys.argv[1],'a',encoding='utf8',buffering=1)
while 1: f.write(input()+'\n')
