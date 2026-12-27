import subprocess as S,time,json,os,sys,signal
D=sys.argv[1]; which=sys.argv[2].split(',')
env=dict(os.environ,DISPLAY=D,GTK_IM_MODULE='ibus',QT_IM_MODULE='ibus',XMODIFIERS='@im=ibus',HOME='/tmp/kt/home'+D[1:],WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS='1',QTWEBENGINE_DISABLE_SANDBOX='1',LIBGL_ALWAYS_SOFTWARE='1',NO_AT_BRIDGE='1',LANG='C.UTF-8',LC_ALL='C.UTF-8')
os.makedirs(env['HOME'],exist_ok=True)
def sh(c,t=20):
    try: return S.run(c,shell=True,env=env,capture_output=True,text=True,timeout=t).stdout
    except S.TimeoutExpired: return 'TIMEOUT'
def keys(s,ms=60):
    names={' ':'space','<':'BackSpace','\n':'Return','[':'Home',']':'End','^':'Left'}
    for c in s: sh(f'xdotool key --clearmodifiers {names.get(c,c)}'); time.sleep(ms/1000)
def fast(s):
    names={' ':'space','<':'BackSpace','\n':'Return'}
    sh('xdotool key --delay 8 '+' '.join(names.get(c,c) for c in s),40)
def combo(k): sh('xdotool key '+k); time.sleep(.4)
def want(s): return S.run(['vilex','--thu'],input=s+'\n',capture_output=True,text=True).stdout.rstrip('\n')
MAIN='Tooi ddang gox tieengs vieetj phaamr quas suwar looxi vaf ddi hocj '
def clip():
    return sh('timeout 3 xclip -selection clipboard -o')
def state():
    time.sleep(.9)
    try: return json.load(open(f'/tmp/state{D[1:]}.json'))
    except Exception as e: return {'text':repr(e),'kind':'?'}
def rep(app,test,got,exp):
    g=got.replace('\xa0',' ').replace('\r','').rstrip(); e=exp.rstrip()
    print(f"{'OK   ' if g==e else 'WRONG'} | {app} | {test}"+('' if g==e else f" | got {got!r} | want {exp!r}"),flush=True)
def start(cmd,wait):
    p=S.Popen(cmd,shell=True,env=env,stdout=S.DEVNULL,stderr=S.DEVNULL,start_new_session=True); time.sleep(wait); return p
def stop(p):
    try: os.killpg(p.pid,signal.SIGKILL)
    except ProcessLookupError: pass
    time.sleep(1)
def wins(): return sh("for w in $(xdotool search --onlyvisible --name '.'); do xdotool getwindowname $w; done").split('\n')
def native(app,cmd,wait,read=None,clear='ctrl+a',pre=None):
    p=start(cmd,wait)
    if pre: pre()
    sh(f'import -window root /tmp/kt/{app.split()[0]}.png')
    def r():
        if read: return read()
        keys(']'); combo('ctrl+a'); combo('ctrl+c'); return clip()
    def wipe():
        if clear: combo(clear); combo('BackSpace')
    for name,s,f in [('thuong',MAIN,keys),('nhanh 8ms',MAIN,fast),('xoa lui','tooi ddif<<ddi hocj<<oc ',keys)]:
        f(s); time.sleep(.6); rep(app,name,r(),want(s) if '<' not in s else 'tôi đi hoc'); wipe()
    if not read:
        keys('banj tooi'); keys('['); keys('vieetj '); time.sleep(.4); rep(app,'chen dau dong',r(),'việt bạn tôi'); wipe()
        keys('hocj'); keys('\n'); keys('vieetj '); time.sleep(.4); rep(app,'Enter giua cau',r().strip(),'học\nviệt'); wipe()
    sh(f'import -window root /tmp/kt/{app.split()[0]}-end.png'); stop(p)
def term(app,cmd,wait=4):
    f=f'/tmp/kt/{app.split()[0]}.txt'
    open('/tmp/kt/cat.sh','w').write('#!/bin/sh\nexec cat > "$1"\n')
    if os.path.exists(f): os.remove(f)
    p=start(cmd+f' sh /tmp/kt/cat.sh {f}',wait)
    for name,s,k in [('thuong',MAIN,keys),('nhanh 8ms',MAIN,fast),('xoa lui','tooi ddif<<ddi hocj<<oc ',keys)]:
        k(s); keys('\n'); time.sleep(.6); got=open(f).read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
        rep(app,name,got,want(s) if '<' not in s else 'tôi đi hoc')
    sh(f'import -window root /tmp/kt/{app.split()[0]}-end.png'); stop(p)
def browser(app,cmd,wait,again=None):
    U=f'http://127.0.0.1:80{D[1:]}/index.html?k='
    p=None
    for k in ['input','trim','ce','pm','lexical','react','quill','cm','slate']:
        json.dump({'text':'NOPAGE','kind':'?'},open(f'/tmp/state{D[1:]}.json','w'))
        if p is None: p=start(f'{cmd} "{U}{k}"',wait)
        else:
            combo('ctrl+l'); fastraw(U+k); keys('\n'); time.sleep(2)
        if k=='input': sh(f'import -window root /tmp/kt/{app.split()[0]}.png')
        keys(MAIN); d=state(); (print('   log |',d.get('log',[])[:30],flush=True) if k=='input' and 'Tôi' not in d.get('text','') else 0); rep(app,k+(' ?'+d['kind'] if d['kind']!=k else ''),d['text'],want(MAIN))
        if k in('input','pm'):
            fast(MAIN); d=state(); rep(app,k+' nhanh 8ms',d['text'],want(MAIN)+want(MAIN))
    for w in ['cos ','phaamr ','quas ']:
        combo('ctrl+l'); keys(w); keys(']'); combo('ctrl+a'); combo('ctrl+c'); rep(app,'thanh dia chi '+w.strip(),clip(),want(w)); combo('Escape')
    sh(f'import -window root /tmp/kt/{app.split()[0]}-end.png'); stop(p)
def fastraw(s):
    # paste, so that Vilex does not read the address
    sh(f"printf %s '{s}' | timeout 5 xclip -selection clipboard -i >/dev/null 2>&1; sleep .3; xdotool key ctrl+v"); time.sleep(.4)
exec(open('/tmp/kt/apps.py').read())
exec(open('/tmp/kt/them.py').read())
for w in which:
    try: APPS[w]()
    except Exception as e: import traceback; print('ERR',w,repr(e),traceback.format_exc()[-300:].replace(chr(10),' '),flush=True)
