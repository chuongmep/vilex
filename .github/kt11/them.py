VMAIN='To6i d9ang go4 tie6ng1 vie6t5 pha6m3 qua1 su7a3 lo6i4 va2 d9i ho5c '
CODE=['# ddaay laf ghi chus','title = "tieengs vieetj"','print(title)',"name = {'teen': 'Vieetj Nam'}"]
def flat(s): return ''.join((s or '').split())
# a changed word is remembered, so every test needs a new one
NEW=['maf','laf','nhaf','baf','thaf','raf','caf','taf','haf','gaf']
def lib(app,read=None,clean=None):
    # habits of developers that the first round did not try
    r=read or grab; c=clean or wipe
    keys(MAIN); time.sleep(.8); rep(app,'telex',r(),WMAIN); c()
    keys(VMAIN); time.sleep(.6); rep(app,'vni',r(),want(VMAIN)); c()
    fast(VMAIN); time.sleep(.8); rep(app,'vni fast',r(),want(VMAIN)); c()
    keys('va\x01\x02f '); time.sleep(.5); rep(app,'arrow keys inside a word, then its mark',r(),'và'); c()
    w=NEW.pop(); keys('tooi '+w); time.sleep(.6); keys('\x03'); time.sleep(.8); rep(app,'Shift once after a word',r(),'tôi '+w); c()
    w=NEW.pop(); keys('tooi '+w); time.sleep(.6); keys('\x03'); keys(' ddi '); time.sleep(.6); rep(app,'Shift once, next key at once',r(),'tôi '+w+' đi'); c()
    keys('ddi hocj\x01\x01\x01\x02\x02\x02 baif '); time.sleep(.6); rep(app,'arrow keys three back and forth',r(),'đi học bài'); c()
    keys('tooi choi'); time.sleep(.6); keys('\x03\x03'); time.sleep(1.2); shot(app+' Shift twice') if 'Charm' in app else None; keys('!'); time.sleep(.3); rep(app,'Shift twice after a word',r(),'tôi choi'); c()
def codefile(app):
    for l in CODE: keys(l+'\n'); time.sleep(.3)
    time.sleep(.8); g=grab(); ok=[want(l) for l in CODE]; rep(app,'python code with auto close',flat(g),flat('\n'.join(ok))); wipe()
def caps(app):
    if not WIN: return
    one(20,0); one(20,1); time.sleep(.2); keys('vieetj nam '.lower()); one(20,0); one(20,1); time.sleep(.5); rep(app,'Caps Lock',grab(),'VIỆT NAM'); wipe()
def full(app,code=True):
    shot(app+' start'); lib(app)
    if code: codefile(app)
    caps(app)
def screen():
    import pyte
    c,l=json.load(open('/tmp/rec.size')); s=pyte.Screen(c,l); pyte.ByteStream(s).feed(open('/tmp/rec.out','rb').read()); return '\n'.join(x.rstrip() for x in s.display)
SHOWTUI=['claude','codex','gemini','opencode','python','node','zsh','bash']
if WIN:
    def gui(app,exe,args,secs,code=True,kill=None):
        def f():
            old=windows(); pop([find(*exe)]+args); h=front(old,45); time.sleep(secs); full(app,code); close(h)
            if kill: S.run('taskkill /f /im '+kill,shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL)
        return f
    L=os.environ['LOCALAPPDATA']; n=lambda x:txt(x)
    code2=gui('VS Code',[PF+r'\Microsoft VS Code\Code.exe'],['--skip-welcome','--disable-workspace-trust','--user-data-dir',os.path.join(TMP,'vsc9'),n('v9.py')],10,kill='Code.exe')
    npp2=gui('Notepad++',[PF+r'\Notepad++\notepad++.exe'],['-nosession','-multiInst',n('n9.py')],3)
    notepad2=gui('Notepad',[r'C:\Windows\System32\notepad.exe'],[n('p9.txt')],2,False)
    sublime2=gui('Sublime Text',[PF+r'\Sublime Text*\sublime_text.exe'],[n('s9.py')],4)
    def pycharm2():
        o=os.path.join(TMP,'jb.vmoptions'); open(o,'w').write('-Xmx2g\n-Djb.privacy.policy.text=<!--999.999-->\n-Djb.consents.confirmation.enabled=false\n-Didea.trust.all.projects=true\n-Dide.show.tips.on.startup.default.value=false\n'); os.environ['PYCHARM_VM_OPTIONS']=o
        gui('PyCharm',[PF+r'\JetBrains\**\bin\pycharm64.exe',PF86+r'\JetBrains\**\bin\pycharm64.exe'],[txt('j9.py')],55,kill='pycharm64.exe')()
    emacs=gui('Emacs',[r'C:\ProgramData\chocolatey\lib\emacs\**\runemacs.exe',PF+r'\Emacs\**\runemacs.exe'],['-Q','--eval','(progn (cua-mode 1) (global-set-key (kbd "C-a") (quote mark-whole-buffer)))',n('e9.py')],6,kill='emacs.exe')
    obsidian=gui('Obsidian',[L+r'\Programs\Obsidian\Obsidian.exe',L+r'\Obsidian\Obsidian.exe',PF+r'\Obsidian\Obsidian.exe'],[],12,False,'Obsidian.exe')
    zed=gui('Zed',[L+r'\Programs\Zed\Zed.exe',PF+r'\Zed\Zed.exe',PF+r'\Zed\**\Zed.exe'],[n('z9.py')],10,kill='Zed.exe')
    cursor=gui('Cursor',[L+r'\Programs\cursor\Cursor.exe',PF+r'\cursor\Cursor.exe'],['--user-data-dir',os.path.join(TMP,'cur'),'--disable-workspace-trust',n('c9.py')],15,kill='Cursor.exe')
    dbeaver=gui('DBeaver',[PF+r'\DBeaver\dbeaver.exe',L+r'\DBeaver\dbeaver.exe'],[],40,False,'dbeaver.exe')
    rstudio=gui('RStudio',[PF+r'\RStudio\rstudio.exe',PF+r'\RStudio\**\rstudio.exe'],[n('r9.R')],25,False,'rstudio.exe')
    def wterm(app,exe,args): return lambda:term2(app,exe,args)
    def term2(app,exe,args):
        f=os.path.join(TMP,app+'9.txt'); old=windows(); pop([find(*exe)]+args+LINE+[f]); h=front(old,30); time.sleep(3)
        def r(): keys('\n'); time.sleep(.7); return open(f,encoding='utf8').read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
        shot(app+' start'); keys(MAIN); time.sleep(.6); rep(app,'telex',r(),WMAIN); fast(MAIN); time.sleep(.8); rep(app,'telex fast',r(),WMAIN); keys(VMAIN); rep(app,'vni',r(),want(VMAIN)); close(h)
    wezterm=wterm('WezTerm',[PF+r'\WezTerm\wezterm-gui.exe',r'C:\ProgramData\chocolatey\lib\wezterm\**\wezterm-gui.exe'],['start','--'])
    alacritty=wterm('Alacritty',[PF+r'\Alacritty\alacritty.exe',r'C:\ProgramData\chocolatey\lib\alacritty\**\alacritty*.exe'],['-e'])
    def tui():
        global WTOK; WTOK=shutil.which('wt.exe') is not None
        h9=os.path.join(TMP,'h9'); p9=os.path.join(TMP,'p9'); os.makedirs(p9,exist_ok=True); os.makedirs(h9+'/.codex',exist_ok=True); os.makedirs(h9+'/.gemini',exist_ok=True); K='sk-ant-api03-'+'x'*80
        json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':[K[-20:]],'rejected':[]},'projects':{d:{'hasTrustDialogAccepted':True} for d in (p9,p9.replace('\\','/'))}},open(h9+'/.claude.json','w'))
        json.dump({'OPENAI_API_KEY':'sk-x','auth_mode':'apikey'},open(h9+'/.codex/auth.json','w')); open(h9+'/.codex/config.toml','w').write("[projects.'"+p9.lower()+"']\ntrust_level='trusted'\n[windows]\nsandbox='unelevated'\n")
        json.dump({'security':{'auth':{'selectedType':'gemini-api-key'}},'general':{'disableAutoUpdate':True}},open(h9+'/.gemini/settings.json','w'))
        env=dict(os.environ,USERPROFILE=h9,HOME=h9,CODEX_HOME=h9+r'\.codex',CLAUDE_CONFIG_DIR=h9,ANTHROPIC_API_KEY=K,OPENAI_API_KEY='sk-x',GEMINI_API_KEY='x')
        B=os.path.join(TMP,'npm9'); os.makedirs(B,exist_ok=True); open(B+'/package.json','w').write('{}'); print(S.run('npm i @anthropic-ai/claude-code @openai/codex @google/gemini-cli opencode-ai',shell=True,cwd=B,stdout=S.PIPE,stderr=S.STDOUT).stdout.decode(errors='replace')[-200:])
        for n in ['claude','codex','gemini','opencode','python','node']:
          for host in (['conhost'] if not WTOK else ['wt','conhost'] if n in('claude','codex') else ['wt']):
            c={'python':sys.executable+' -q','node':'node'}.get(n,B+'\\node_modules\\.bin\\'+n+'.cmd'+(' --skip-trust' if n=='gemini' else ''))
            bat=os.path.join(TMP,'t-'+n+'.cmd'); open(bat,'w').write('@echo off\nchcp 65001 >nul\ncd /d "'+p9+'"\n'+''.join(f'set "{k}={env[k]}"\n' for k in ['USERPROFILE','HOME','CODEX_HOME','CLAUDE_CONFIG_DIR','ANTHROPIC_API_KEY','OPENAI_API_KEY','GEMINI_API_KEY'])+('call ' if n in B else '')+c+'\n')
            app=n+' in '+host; old=windows(); (newcon if host=='conhost' else pop)(['cmd','/k',bat] if host=='conhost' else ['wt.exe','-w','new','cmd','/k',bat]); h=front(old,30); time.sleep(16 if n not in('python','node') else 4)
            if n=='claude' : shot(app+' start'); key('>') if 0 else None; one(0x28,0); one(0x28,1); time.sleep(.5); keys('\n'); time.sleep(4)
            def sc():
                if host=='conhost': return None
                setclip('NONE'); one(0xA2,0); one(0xA0,0); one(65,0); one(65,1); time.sleep(.3); one(67,0); one(67,1); one(0xA0,1); one(0xA2,1); time.sleep(.6); return getclip()
            for t,s,f in [('telex',MAIN,keys),('telex fast',VMAIN,fast)]:
                f(s); time.sleep(1.2); g=sc(); w=want(s).strip()
                if g is None: shot(app+' '+t+' READ')
                else:
                    ok=w in g.replace('\r',''); print(('OK    | ' if ok else 'WRONG | ')+app+' | '+t+('' if ok else ' | got '+repr([l.strip() for l in g.split('\n') if 'ng' in l][-4:])),flush=True)
                    if not ok: shot(app+' '+t)
            close(h); S.run('taskkill /f /im node.exe & taskkill /f /im claude.exe & taskkill /f /im codex.exe & taskkill /f /im opencode.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL); time.sleep(1)
    def obsidian():
        d=os.path.join(os.environ['APPDATA'],'obsidian'); v=os.path.join(TMP,'vault'); os.makedirs(d,exist_ok=True); os.makedirs(v+'/.obsidian',exist_ok=True); open(v+'/a.md','w').write(''); open(v+'/.obsidian/workspace.json','w').write(json.dumps({'main':{'id':'m','type':'split','children':[{'id':'t','type':'tabs','children':[{'id':'l','type':'leaf','state':{'type':'markdown','state':{'file':'a.md','mode':'source','source':False}}}]}],'direction':'vertical'},'active':'l'}))
        json.dump({'vaults':{'abcdef0123456789':{'path':v,'ts':1,'open':True}}},open(d+'/obsidian.json','w'))
        old=windows(); pop([find(L+r'\Programs\Obsidian\Obsidian.exe',L+r'\Obsidian\Obsidian.exe',PF+r'\Obsidian\Obsidian.exe')]); h=front(old,45); time.sleep(12); r=W.RECT(); u.GetWindowRect(h,C.byref(r)); u.SetCursorPos((r.left+r.right)//2,(r.top+r.bottom)//2); u.mouse_event(2,0,0,0,0); u.mouse_event(4,0,0,0,0); time.sleep(1); full('Obsidian',False); close(h)
    def perf():
        print(S.run(['powershell','-NoProfile','Get-Process vilex | Select-Object Id,WorkingSet64,PrivateMemorySize64,CPU,StartTime | Format-List'],stdout=S.PIPE).stdout.decode())
else:
    def gui(app,args,secs,code=True,pre=None,file=None):
        def f():
            p=file or '/tmp/'+app.split()[0]+'9.py'; open(p,'w').write(''); S.run(['open','-a',app]+([p] if file!='' else [])+(['--args']+args if args else []),timeout=90); time.sleep(secs); act(app)
            if pre: pre()
            full(app,code); quit(app)
        return f
    VS='/Applications/Visual Studio Code.app/Contents/MacOS/'
    def code2():
        open('/tmp/v9.py','w').write(''); pop([VS+('Code' if os.path.exists(VS+'Code') else 'Electron'),'--user-data-dir=/tmp/vsc9','--skip-welcome','--disable-workspace-trust','--use-mock-keychain','/tmp/v9.py']); time.sleep(12); act('Visual Studio Code'); full('VS Code'); quit('Visual Studio Code')
    def cursor():
        open('/tmp/c9.py','w').write(''); pop(['/Applications/Cursor.app/Contents/MacOS/Cursor','--user-data-dir=/tmp/cur9','--disable-workspace-trust','--use-mock-keychain','/tmp/c9.py']); time.sleep(18); act('Cursor'); full('Cursor'); quit('Cursor')
    def textedit2():
        open('/tmp/t9.txt','w').write(''); S.run(['open','-a','TextEdit','/tmp/t9.txt']); act('TextEdit'); full('TextEdit',False); quit('TextEdit')
    def zed2():
        d=os.path.expanduser('~/.config/zed'); os.makedirs(d,exist_ok=True); open(d+'/settings.json','w').write('{"session":{"trust_all_worktrees":true},"telemetry":{"metrics":false}}'); gui('Zed',[],12)()
    def pycharm2():
        a=[x for x in os.listdir('/Applications') if x.startswith('PyCharm')]; print('   apps',a); o='/tmp/jb.vmoptions'; open(o,'w').write('-Xmx2g\n-Djb.privacy.policy.text=<!--999.999-->\n-Djb.consents.confirmation.enabled=false\n-Didea.trust.all.projects=true\n-Dide.show.tips.on.startup.default.value=false\n'); os.environ['PYCHARM_VM_OPTIONS']=o
        open('/tmp/j9.py','w').write(''); pop(['/Applications/'+a[0]+'/Contents/MacOS/pycharm','/tmp/j9.py']); time.sleep(55); act('pycharm') if 0 else S.run(['open','-a',a[0][:-4]]); time.sleep(3); full('PyCharm'); quit('PyCharm')
    emacs=gui('Emacs',['-Q','--eval','(progn (setq mac-command-modifier (quote super)) (global-set-key (kbd "s-a") (quote mark-whole-buffer)) (global-set-key (kbd "s-c") (quote kill-ring-save)) (find-file "/tmp/e9.py") (delete-selection-mode 1))'],8,file='')
    obsidian=gui('Obsidian',[],12,False,file=''); 
    def mterm(app,cmd): return lambda:mterm2(app,cmd)
    def mterm2(app,cmd):
        f='/tmp/'+app+'9.txt'; pop(cmd+[sys.executable,HERE+'/line.py',f]); time.sleep(6); act(app)
        def r(): keys('\n'); time.sleep(.7); return open(f,encoding='utf8').read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
        shot(app+' start'); keys(MAIN); time.sleep(.6); rep(app,'telex',r(),WMAIN); fast(MAIN); time.sleep(.8); rep(app,'telex fast',r(),WMAIN); keys(VMAIN); rep(app,'vni',r(),want(VMAIN)); quit(app)
    kitty2=mterm('kitty',['open','-na','kitty','--args']); wezterm=mterm('WezTerm',['open','-na','WezTerm','--args','start','--']); alacritty=mterm('Alacritty',['open','-na','Alacritty','--args','-e'])
    def jupyter2():
        d='/tmp/nb'; os.makedirs(d,exist_ok=True); open(d+'/a.ipynb','w').write(json.dumps({'cells':[{'cell_type':'markdown','id':'a1','metadata':{},'source':''}],'metadata':{},'nbformat':4,'nbformat_minor':5}))
        S.run([sys.executable,'-m','venv','/tmp/jv']); S.run(['/tmp/jv/bin/pip','install','-q','jupyterlab'],stdout=S.DEVNULL,stderr=S.DEVNULL); j=pop(['/tmp/jv/bin/jupyter','lab','--no-browser','--port=8899','--IdentityProvider.token=','--notebook-dir='+d]); time.sleep(12)
        pop([A.format('Google Chrome'),'--user-data-dir=/tmp/cj','--window-position=0,30','--window-size=1000,700','--no-first-run','--no-default-browser-check','--use-mock-keychain','--password-store=basic','http://127.0.0.1:8899/lab/tree/a.ipynb']); time.sleep(20); act('Google Chrome'); ty('click','650','262'); time.sleep(.5); keys('\n'); time.sleep(.6); shot('Jupyter start'); lib('JupyterLab'); shot('Jupyter end'); j.kill(); quit('Google Chrome')
    def tui():
        os.makedirs('/tmp/npm',exist_ok=True); open('/tmp/npm/package.json','w').write('{}'); print(S.run('npm i @anthropic-ai/claude-code @openai/codex @google/gemini-cli opencode-ai',shell=True,cwd='/tmp/npm',stdout=S.PIPE,stderr=S.STDOUT).stdout.decode()[-200:])
        for n in SHOWTUI:
            for f in ('/tmp/rec.out','/tmp/rec.in'):
                if os.path.exists(f): os.remove(f)
            open('/tmp/tui.sh','w').write(f'#!/bin/sh\nexec {sys.executable} {HERE}/rec.py {n}\n'); os.chmod('/tmp/tui.sh',0o755); S.run(['open','-a','Terminal','/tmp/tui.sh']); act('Terminal',14 if n in SHOWTUI[:4] else 3)
            if n=='claude' and 'trust' in screen(): keys('\n')if 'trust' not in screen() else (ty('arrowdown'),keys('\n')); time.sleep(4)
            for t,s,f in [('telex',MAIN,keys),('telex fast',MAIN,fast),('vni',VMAIN,keys)]:
                f(s); time.sleep(1.2)
            g=screen(); c=flat(g).count(flat(WMAIN)); ok=c>=3; print(('OK    | ' if ok else 'WRONG | ')+n+' in Terminal | telex, fast, vni'+('' if ok else ' | '+str(c)+' of 3 | '+repr([l.strip() for l in g.split('\n') if 'ng' in l][-5:])),flush=True)
            if not ok: shot(n); print('   in',open('/tmp/rec.in','rb').read()[:500])
            quit('Terminal'); S.run(['pkill','-9','-f','rec.py']); time.sleep(1)
    def perf(): print(S.run(['ps','-axo','pid,rss,time,etime,comm'],stdout=S.PIPE).stdout.decode().split('\n')[0]); os.system('ps -axo pid,rss,time,etime,comm | grep -i vilex')
APPS.update({n:f for n,f in list(globals().items()) if callable(f)} if WIN else {n:f for n,f in list(globals().items()) if callable(f) and n not in APPS})
