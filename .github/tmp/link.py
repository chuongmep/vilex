# The link of the test document must not be readable in a public repository.
# link.py key: makes a key pair, prints the public half. link.py wait: waits for the link, encrypted for this key
import sys,os,subprocess as S,time
from nacl.public import PrivateKey,SealedBox
K=os.path.join(os.environ['RUNNER_TEMP'],'k.bin'); L=os.path.join(os.environ['RUNNER_TEMP'],'link.txt')
if sys.argv[1]=='key':
    k=PrivateKey.generate(); open(K,'wb').write(bytes(k)); open(os.environ['GITHUB_OUTPUT'],'a').write('pub='+bytes(k.public_key).hex()+'\n')
else:
    k=PrivateKey(open(K,'rb').read()); p=bytes(k.public_key).hex()[:16]
    for i in range(100):
        S.run(['git','fetch','-q','origin','claude/tmp-windows-tests'],stdout=S.DEVNULL)
        r=S.run(['git','show','FETCH_HEAD:.github/tmp/link/'+p],stdout=S.PIPE,stderr=S.DEVNULL)
        if r.returncode==0: break
        time.sleep(6)
    else: sys.exit('no link')
    u=SealedBox(k).decrypt(r.stdout).decode(); i=u.split('/d/')[1].split('/')[0]
    print('::add-mask::'+u); print('::add-mask::'+i); open(L,'w').write(u); print('link received')
