def act(app,secs=4):
    t=time.time()
    while time.time()-t<20:
        S.run(['open','-a',app],stderr=S.DEVNULL,timeout=30); time.sleep(1)
        f=S.run(['osascript','-e','tell application "System Events" to get name of first process whose frontmost is true'],stdout=S.PIPE,timeout=20).stdout.decode().strip()
        if f.lower() in (app.lower(),{'Visual Studio Code':'code','iTerm':'iterm2','LibreOffice':'soffice'}.get(app,'?')): break
    print('   front',f); time.sleep(secs)
def quit(app): S.run(['pkill','-9','-f',app]); time.sleep(1)
def textedit():
    open('/tmp/t.txt','w').write(''); S.run(['open','-a','TextEdit','/tmp/t.txt']); act('TextEdit'); tests('TextEdit',grab,wipe); quit('TextEdit')
def term(app):
    open('/tmp/term.sh','w').write(f'#!/bin/sh\nexec {sys.executable} {HERE}/line.py /tmp/term.txt\n'); os.chmod('/tmp/term.sh',0o755)
    if os.path.exists('/tmp/term.txt'): os.remove('/tmp/term.txt')
    S.run(['open','-a',app,'/tmp/term.sh']); act(app)
    def r(): keys('\n'); time.sleep(.7); return (open('/tmp/term.txt',encoding='utf8').read().rstrip('\n').split('\n')[-1]) if os.path.exists('/tmp/term.txt') else 'NOFILE'
    tests(app,r,lambda:None,False); quit(app)
def code():
    open('/tmp/v.txt','w').write(''); pop(['/Applications/Visual Studio Code.app/Contents/MacOS/'+('Code' if os.path.exists('/Applications/Visual Studio Code.app/Contents/MacOS/Code') else 'Electron'),'--user-data-dir=/tmp/vsc','--skip-welcome','--disable-workspace-trust','--use-mock-keychain','/tmp/v.txt']); time.sleep(12); act('Visual Studio Code'); tests('VS Code',grab,wipe); quit('Visual Studio Code')
def writer():
    pop(['/Applications/LibreOffice.app/Contents/MacOS/soffice','--norestore','--nologo','--writer']); time.sleep(20); act('LibreOffice'); tests('LibreOffice Writer',grab,wipe); quit('LibreOffice')
def calc():
    pop(['/Applications/LibreOffice.app/Contents/MacOS/soffice','--norestore','--nologo','--calc']); time.sleep(20); act('LibreOffice'); calc_test('LibreOffice Calc'); quit('LibreOffice')
def calc_test(app):
    # column with earlier words, so that Calc offers to complete them
    keys('phaamr chaats\ncos theer\nsuwar chuwax\n'); keys('phaamr \ncos \nsuwar \n'); time.sleep(.5); rep(app,'six cells with completion',grab().replace('\t',''),'phẩm chất\ncó thể\nsửa chữa\nphẩm \ncó \nsửa ')
def chromium(name,path,prof):
    def o(u): pop([path,'--user-data-dir=/tmp/'+prof,'--no-first-run','--no-default-browser-check','--use-mock-keychain','--password-store=basic',u]); time.sleep(6)
    browser(name,o,lambda:act(name)); quit(name)
def firefox():
    os.makedirs('/tmp/ff',exist_ok=True); open('/tmp/ff/user.js','w').write(''.join(f'user_pref("{a}",{b});\n' for a,b in [("browser.aboutwelcome.enabled","false"),("datareporting.policy.dataSubmissionEnabled","false"),("browser.shell.checkDefaultBrowser","false"),("browser.startup.homepage_override.mstone",'"ignore"'),("termsofuse.bypassNotification","true")]))
    browser('Firefox',lambda u:(pop(['/Applications/Firefox.app/Contents/MacOS/firefox','--profile','/tmp/ff',u]),time.sleep(8)),lambda:act('Firefox')); quit('Firefox')
def safari(): browser('Safari',lambda u:(S.run(['open','-a','Safari',u],timeout=30),time.sleep(6)),lambda:act('Safari')); quit('Safari')
def spotlight():
    for w in ['cos ','phaamr ','quas ','suwar ']: ty('spotlight'); keys(w,90); rep('Spotlight',w.strip(),grab(),want(w)); keys('!'); keys('!'); time.sleep(1)
def edit(app,args,secs,pre=None,proc=None):
    f='/tmp/'+app.split()[0]+'.txt'; open(f,'w').write(''); S.run(['open','-a',app]+args+[f],timeout=60); time.sleep(secs); act(app)
    if pre: pre()
    tests(app,grab,wipe); quit(app)
def zed(): edit('Zed',[],10)
def sublime(): edit('Sublime Text',[],5)
def pycharm():
    app=[a for a in os.listdir('/Applications') if a.startswith('PyCharm')][0][:-4]; o='/tmp/jb.vmoptions'; open(o,'w').write('-Xmx2g\n-Djb.privacy.policy.text=<!--999.999-->\n-Djb.consents.confirmation.enabled=false\n-Didea.trust.all.projects=true\n-Dide.show.tips.on.startup.default.value=false\n'); os.environ['PYCHARM_VM_OPTIONS']=o
    open('/tmp/jb.txt','w').write(''); pop([f'/Applications/{app}.app/Contents/MacOS/pycharm','/tmp/jb.txt']); time.sleep(50); act(app); shot('PyCharm start'); tests('PyCharm (JetBrains)',grab,wipe); quit(app)
def rterm(app,cmd):
    if os.path.exists('/tmp/term.txt'): os.remove('/tmp/term.txt')
    pop(cmd+[sys.executable,HERE+'/line.py','/tmp/term.txt']); time.sleep(5); act(app)
    def r(): keys('\n'); time.sleep(.7); return (open('/tmp/term.txt',encoding='utf8').read().rstrip('\n').split('\n')[-1]) if os.path.exists('/tmp/term.txt') else 'NOFILE'
    tests(app,r,lambda:None,False); quit(app)
def ghostty(): rterm('Ghostty',['open','-na','Ghostty','--args','-e'])
def kitty(): rterm('kitty',['/Applications/kitty.app/Contents/MacOS/kitty'])
def vimterm():
    open('/tmp/vimrc','w').write('set enc=utf-8\n'); print(S.run(['vim','--version'],stdout=S.PIPE).stdout.decode()[:60])
    def o(f):
        open('/tmp/vim.sh','w').write(f'#!/bin/sh\nexec vim -N -n -u /tmp/vimrc -i NONE {f}\n'); os.chmod('/tmp/vim.sh',0o755); S.run(['open','-a','Terminal','/tmp/vim.sh']); act('Terminal',2)
    vim('Vim (Terminal)',o,lambda h:quit('Terminal'))
def codeterm():
    f='/tmp/ct.txt'; d='/tmp/vsc2/User'; os.makedirs(d,exist_ok=True); open(d+'/settings.json','w').write(json.dumps({'terminal.integrated.profiles.osx':{'c':{'path':sys.executable,'args':[HERE+'/line.py',f]}},'terminal.integrated.defaultProfile.osx':'c'}))
    b='/Applications/Visual Studio Code.app/Contents/MacOS/'; open('/tmp/v2.txt','w').write(''); pop([b+('Code' if os.path.exists(b+'Code') else 'Electron'),'--user-data-dir=/tmp/vsc2','--skip-welcome','--disable-workspace-trust','--use-mock-keychain','/tmp/v2.txt']); time.sleep(12); act('Visual Studio Code'); ty('grave'); time.sleep(6)
    def r(): keys('\n'); time.sleep(.8); return open(f,encoding='utf8').read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
    tests('VS Code terminal',r,lambda:None,False); quit('Visual Studio Code')
def jupyter():
    d='/tmp/nb'; os.makedirs(d,exist_ok=True); open(d+'/a.ipynb','w').write(json.dumps({'cells':[{'cell_type':'markdown','id':'a1','metadata':{},'source':''}],'metadata':{},'nbformat':4,'nbformat_minor':5}))
    S.run([sys.executable,'-m','venv','/tmp/jv']); S.run(['/tmp/jv/bin/pip','install','-q','jupyterlab'],stdout=S.DEVNULL,stderr=S.DEVNULL); j=pop(['/tmp/jv/bin/jupyter','lab','--no-browser','--port=8899','--IdentityProvider.token=','--notebook-dir='+d]); time.sleep(12)
    pop([A.format('Google Chrome'),'--user-data-dir=/tmp/cj','--no-first-run','--no-default-browser-check','--use-mock-keychain','--password-store=basic','http://127.0.0.1:8899/lab/tree/a.ipynb']); time.sleep(20); act('Google Chrome'); keys('\n'); time.sleep(.5); keys(MAIN); time.sleep(1); rep('JupyterLab','markdown cell',grab(),WMAIN); wipe(); fast(MAIN); time.sleep(1); rep('JupyterLab','markdown cell fast',grab(),WMAIN); shot('Jupyter'); j.kill(); quit('Google Chrome')
def vimback():
    # Vim starts slowly in a Terminal behind another app
    open('/tmp/vimrc','w').write('set enc=utf-8\n'); open('/tmp/t.txt','w').write('')
    for i in range(6):
        open('/tmp/vb.txt','w').write('mot nam\nhai ba\nbon\n'); open('/tmp/vim.sh','w').write("#!/bin/sh\nexec vim --cmd 'sleep 4' -N -n -u /tmp/vimrc -i NONE /tmp/vb.txt\n"); os.chmod('/tmp/vim.sh',0o755)
        S.run(['open','-a','TextEdit','/tmp/t.txt']); act('TextEdit',1); S.run(['open','-g','-a','Terminal','/tmp/vim.sh']); time.sleep(9); act('Terminal',2)
        keys('ddohocj ',120); keys('!'); time.sleep(.6); keys('ZZ',120); time.sleep(1); rep('Vim (Terminal)','opens behind %d'%i,open('/tmp/vb.txt').read(),'hai ba\nhọc \nbon\n'); quit('Terminal')
def msword():
    for app in [a for a in ['Microsoft Word','Microsoft Excel'] if os.path.exists('/Applications/'+a+'.app')]:
        S.run(['open','-a',app],timeout=60); time.sleep(45); shot(app+' start'); act(app); keys('!'); time.sleep(2); ty('cmd','n'); time.sleep(5); keys(MAIN); time.sleep(1); print('   back',app,repr(grab())[:200]); shot(app+' end'); quit(app)
A='/Applications/{0}.app/Contents/MacOS/{0}'
FARV=[('ddohocj !odd','hai ba\nhọc \nđ\nbon\n'),('ohocj !odd','mot nam\nhọc \nđ\nhai ba\nbon\n'),('dd','hai ba\nbon\n'),('odd','mot nam\nđ\nhai ba\nbon\n'),('ciwtooi ddi !jddohocj baif','tôi đi  nam\nbon\nhọc bài\n')]
def farset():
    global VIMS
    VIMS=FARV
    S.run("""cd /tmp; rm -f hk kf; ssh-keygen -q -t ed25519 -N '' -f hk; ssh-keygen -q -t ed25519 -N '' -f kf; cp kf.pub ak; chmod 600 ak""",shell=True)
    pop('/usr/sbin/sshd -D -p 2222 -h /tmp/hk -o AuthorizedKeysFile=/tmp/ak -o StrictModes=no -o UsePAM=no -o PidFile=/tmp/sshd.pid >/tmp/sshd.log 2>&1'); pop([sys.executable,HERE+'/slow.py','2280','80']); time.sleep(2)
    S.run(['cp',HERE+'/far.vim',os.path.expanduser('~/.vim/plugin/vilex.vim')])
    print(S.run(FSSH+' "echo ssh works; head -14 ~/.vim/plugin/vilex.vim | grep file"',shell=True,stdout=S.PIPE,stderr=S.STDOUT).stdout.decode())
FSSH='ssh -t -i /tmp/kf -p 2280 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR 127.0.0.1'
def farrun(app,opener):
    first=[1]
    def o(f):
        open('/tmp/vim.sh','w').write(f'#!/bin/sh\nexport TERM=xterm-256color\n{FSSH} vim -N -n -i NONE {f} || sleep 60\n'); os.chmod('/tmp/vim.sh',0o755); opener(); time.sleep(3); act(app,2)
        if first: first.pop(); shot(app+' far')
    vim('Vim over SSH 80 ms, '+app,o,lambda h:quit(app))
def farterm(): farset(); farrun('Terminal',lambda:S.run(['open','-a','Terminal','/tmp/vim.sh']))
def farkitty(): farset(); farrun('kitty',lambda:pop(['/Applications/kitty.app/Contents/MacOS/kitty','/bin/sh','/tmp/vim.sh']))
def fariterm(): farset(); farrun('iTerm',lambda:(S.run(['open','-a','iTerm','/tmp/vim.sh']),time.sleep(3),act('iTerm',1),keys('\n')))
def docurl(): return open(os.path.join(os.environ['RUNNER_TEMP'],'link.txt')).read().strip()
def gdoc(name,app,opener,wait=22):
    global shot
    def shot(n):
        p='/tmp/shot.png'; S.run(['screencapture','-x',p]); from PIL import Image; b=io.BytesIO(); im=Image.open(p).convert('RGB'); im=im.crop((0,im.height//6,im.width,im.height)); im.thumbnail((900,700)); im.save(b,'JPEG',quality=35); print('SHOT',n.replace(' ','_'),base64.b64encode(b.getvalue()).decode())
    opener(); act(app); time.sleep(wait); shot(name+' opened'); wipe(); wipe(); tests(name,grab,wipe)
    keys('hocj tieengs vieetj, phaamr chaats. '+MAIN*3); time.sleep(2); shot(name+' end'); wipe(); quit(app)
def gchrome(): gdoc('Google Docs in Chrome','Google Chrome',lambda:pop(['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome','--user-data-dir=/tmp/gc','--no-first-run','--no-default-browser-check','--use-mock-keychain','--password-store=basic','--app='+docurl()]))
def gsafari(): gdoc('Google Docs in Safari','Safari',lambda:S.run(['open','-a','Safari',docurl()],timeout=30))
def gfirefox():
    os.makedirs('/tmp/gf',exist_ok=True); open('/tmp/gf/user.js','w').write(''.join(f'user_pref("{a}",{b});\n' for a,b in [("browser.aboutwelcome.enabled","false"),("datareporting.policy.dataSubmissionEnabled","false"),("browser.shell.checkDefaultBrowser","false"),("browser.startup.homepage_override.mstone",'"ignore"'),("termsofuse.bypassNotification","true"),("browser.preonboarding.enabled","false"),("trailhead.firstrun.didSeeAboutWelcome","true")]))
    F=['/Applications/Firefox.app/Contents/MacOS/firefox','--profile','/tmp/gf']; pop(F+['about:blank']); time.sleep(20); quit('Firefox'); time.sleep(4)
    gdoc('Google Docs in Firefox','Firefox',lambda:pop(['/Applications/Firefox.app/Contents/MacOS/firefox','--profile','/tmp/gf',docurl()]),28)
APPS=dict(gchrome=gchrome,gsafari=gsafari,gfirefox=gfirefox,farterm=farterm,farkitty=farkitty,fariterm=fariterm,vimback=vimback,msword=msword,zed=zed,sublime=sublime,pycharm=pycharm,ghostty=ghostty,kitty=kitty,vimterm=vimterm,codeterm=codeterm,jupyter=jupyter,textedit=textedit,terminal=lambda:term('Terminal'),iterm=lambda:term('iTerm'),code=code,writer=writer,calc=calc,firefox=firefox,safari=safari,spotlight=spotlight,
 chrome=lambda:chromium('Google Chrome',A.format('Google Chrome'),'chrome'),edge=lambda:chromium('Microsoft Edge',A.format('Microsoft Edge'),'edge'),brave=lambda:chromium('Brave Browser',A.format('Brave Browser'),'brave'))
