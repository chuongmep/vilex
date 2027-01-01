# Playwright opens the programs, finds the place to click and reads the text. Keys and clicks come from inj.py.
# usage: run.py app part of-parts [max seconds]
import json,os,sys,time,subprocess as S,threading,http.server,shutil,re,unicodedata as U,collections,tempfile,glob
from inj import *
VX=os.environ['VILEX']; APP=sys.argv[1]; PART,OF=int(sys.argv[2]),int(sys.argv[3]); END=time.time()+float(sys.argv[4] if len(sys.argv)>4 else 1e9); TMP=tempfile.gettempdir()
sys.stdout.reconfigure(encoding='utf8',line_buffering=True); PORT=8000+PART%90; DP=str(9333+PART%90)
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s,*a): super().__init__(*a,directory=os.path.join(HERE,'web'))
    def do_POST(s): s.rfile.read(int(s.headers['content-length'])); s.send_response(204); s.end_headers()
    def log_message(s,*a): pass
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',PORT),H).serve_forever,daemon=True).start(); URL=f'http://127.0.0.1:{PORT}/index.html?k='
def quiet(c,**k): return S.run(c,shell=isinstance(c,str),stdout=S.PIPE,stderr=S.STDOUT,**k).stdout.decode('utf8','replace')
def vilex():
    """starts Vilex again without anything it learned"""
    if WIN and os.environ.get('VER')=='tsfold':
        open(os.path.join(TMP,'vilex-tsf.new'),'w').write(str(time.time())); print('TSF',quiet([VX]).strip()); time.sleep(.3)
    elif WIN:
        quiet('taskkill /f /im vilex.exe'); d=os.path.join(os.environ['APPDATA'],'vilex'); shutil.rmtree(d,ignore_errors=True); os.makedirs(d,exist_ok=True); open(d+r'\cai-dat.txt','w',newline='\n').write('bat=1\nkieu-go=mix\n'); S.Popen([VX,'--an']); time.sleep(2.2)
    elif MAC:
        quiet(['pkill','-9','-x','vilex']); d=os.path.expanduser('~/Library/Application Support/vilex'); shutil.rmtree(d,ignore_errors=True); os.makedirs(d); open(d+'/cai-dat.txt','w').write('bat=1\nkieu-go=mix\n'); time.sleep(.5); quiet(['open','/Applications/Vilex.app','--args','--an']); time.sleep(3)
    else:
        d=os.path.expanduser('~/.config/vilex'); quiet('ibus engine xkb:us::eng; pkill -x vilex -P '+os.environ.get('IBUS_PID','$(pgrep -o ibus-daemon)')); shutil.rmtree(d,ignore_errors=True); os.makedirs(d,exist_ok=True); open(d+'/cai-dat.txt','w').write('bat=1\nkieu-go=mix\n'); time.sleep(.3); quiet('ibus engine vilex'); time.sleep(.6)
def alive(): return ('vilex.exe' in quiet('tasklist')) if WIN else bool(quiet(['pgrep','-x','vilex']).strip())
def same(s): return re.sub(r'(?i)(o[àáảãạèéẻẽẹ]|u[ỳýỷỹỵ])\b',lambda m:U.normalize('NFC',m[0][0]+U.normalize('NFD',m[0][1])[1:]+U.normalize('NFD',m[0][1])[0]),s)
lo=str.lower if APP=='word' else str
def norm(s): return lo(U.normalize('NFC',same(U.normalize('NFC',(s or '').replace('\xa0',' ').replace('\r','').replace('\ufeff','')).strip())))
AT='''n=>{let d=document,e=window.__ed?d.querySelector('.part.editor .view-lines'):d.activeElement;while(e&&e.shadowRoot&&e.shadowRoot.activeElement)e=e.shadowRoot.activeElement;
 if('value' in e&&e.tagName!='BUTTON'){let s=getComputedStyle(e),c=d.createElement('canvas').getContext('2d');c.font=s.fontSize+' '+s.fontFamily;let r=e.getBoundingClientRect();
  let t=e.value.slice(0,n).split('\\n'),lh=parseFloat(s.lineHeight)||parseFloat(s.fontSize)*1.18;
  return [r.left+parseFloat(s.borderLeftWidth)+parseFloat(s.paddingLeft)+c.measureText(t[t.length-1]).width-e.scrollLeft,e.tagName=='INPUT'?r.top+r.height/2:r.top+parseFloat(s.borderTopWidth)+parseFloat(s.paddingTop)+lh*(t.length-.5)]}
 let w=d.createTreeWalker(e,4),x,k=n,last;while(x=w.nextNode()){last=x;if(k<=x.length)break;k-=x.length}
 let g=d.createRange(),o=Math.min(k,last.length);g.setStart(last,o);g.setEnd(last,o);let r=g.getClientRects()[0]||g.getBoundingClientRect();
 if(!r.height&&o){g.setStart(last,o-1);r=g.getBoundingClientRect();return [r.right,r.top+r.height/2]}
 return [r.left,r.top+r.height/2]}'''
CSS='input,textarea,[contenteditable],.cm-editor{font:15px Consolas,Menlo,"DejaVu Sans Mono",monospace!important;width:1000px;min-height:26px} textarea,[contenteditable],.cm-editor{min-height:120px} .ProseMirror{min-height:120px;white-space:pre-wrap}'
KINDS=['textarea','input','ce','pm','lexical','react','quill','cm','slate','trim']
KINDS=os.environ['KINDS'].split(',') if os.environ.get('KINDS') else KINDS
def shot():
    try:
        f=os.path.join(TMP,'shot.jpg')
        if MAC: quiet(['screencapture','-x','-t','jpg',f]); quiet(['sips','-Z','900','-s','formatOptions','35',f])
        elif WIN: from PIL import ImageGrab; im=ImageGrab.grab(); im.thumbnail((900,700)); im.convert('RGB').save(f,'JPEG',quality=35)
        else: quiet('import -window root -resize 60% -quality 40 '+f)
        print('SHOT',__import__('base64').b64encode(open(f,'rb').read()).decode())
    except Exception as e: print('NOTE no picture',repr(e)[:100])
class Page:
    """a page or an Electron window that Playwright can read"""
    web=True; can=set('ckp')
    def origin(s):
        # where the mouse really went, against where the page saw it
        s.p.evaluate("window.M=null;window.MM||(window.MM=1,addEventListener('mousemove',e=>window.M=[e.clientX,e.clientY],true))")
        for i in range(10):
            s.p.evaluate('window.M=null'); x,y=500+9*i,400+7*i; move(x,y); time.sleep(.15); m=s.p.evaluate('window.M')
            if m: s.o=[x-m[0],y-m[1]]; return
        print('NOTE no mouse in the window'); s.o=[0,90]
    def at(s,n):
        x,y=s.p.evaluate(AT,n)
        if os.environ.get('SAY'): print('NOTE at',n,x,y,s.o)
        click(s.o[0]+x+.5,s.o[1]+y)
        if os.environ.get('SAY'): time.sleep(.5); s.p.screenshot(path='/tmp/shot.png'); os.system('import -window root /tmp/root.png')
    def text(s):
        # quill and slate take the unfinished word into their own text only later: read what stands on the page
        if s.k in('quill','slate'): return s.p.evaluate("[...(document.querySelector('.ql-editor')||document.querySelector('#s')).children].map(e=>e.textContent).join('\\n').replace(/[\\u200b\\ufeff]/g,'')")
        return s.p.evaluate('G()')
    def focus(s): s.p.evaluate('F()')
    def ready(s):
        if not s.p.evaluate('document.hasFocus()'):
            COUNT['refocus']+=1; s.p.bring_to_front(); s.origin(); click(s.o[0]+600,s.o[1]+450); s.focus(); time.sleep(.2)
    def clear(s):
        for i in range(4):
            tap('a',CMD,after=15); tap('\b',after=25 if i==0 else 150)
            if not norm(s.text()): return
            s.focus()
        print('NOTE not cleared',repr(s.text())[:80])
class Browser(Page):
    def __init__(s,pw):
        a={'chrome':dict(channel='chrome'),'edge':dict(channel='msedge')}.get(APP,{})
        if os.environ.get('CHROME') and APP=='chrome': a=dict(executable_path=os.environ['CHROME'])
        t={'firefox':pw.firefox,'webkit':pw.webkit}.get(APP,pw.chromium); args=['--start-maximized','--window-size=1240,860','--window-position=0,0','--password-store=basic','--use-mock-keychain']+(['--no-sandbox'] if hasattr(os,'getuid') and os.getuid()==0 else []) if t is pw.chromium else []
        s.b=t.launch(headless=False,args=args,**a); s.p=s.b.new_context(no_viewport=True).new_page(); print('browser',APP,s.b.version)
    def kind(s,n):
        s.k=KINDS[n%len(KINDS)]; s.p.goto(URL+s.k); s.p.add_style_tag(content=CSS); s.p.bring_to_front(); time.sleep(.5); s.origin(); click(s.o[0]+600,s.o[1]+450); s.focus(); time.sleep(.15)
    def close(s): s.b.close()
class Code(Page):
    """VS Code, read through its debugging port"""
    def __init__(s,pw):
        d=tempfile.mkdtemp(); os.makedirs(d+'/User'); json.dump({'security.workspace.trust.enabled':False,'workbench.startupEditor':'none','telemetry.telemetryLevel':'off','update.mode':'none','chat.commandCenter.enabled':False,'workbench.secondarySideBar.defaultVisibility':'hidden','extensions.ignoreRecommendations':True,'window.restoreWindows':'none','window.titleBarStyle':'native' if not MAC else 'custom'},open(d+'/User/settings.json','w')); f=d+'/a.txt'; open(f,'w').close()
        s.pr=S.Popen([os.environ['CODE'],'--user-data-dir='+d,'--remote-debugging-port='+DP,'--skip-welcome','--skip-release-notes','--disable-workspace-trust','--use-mock-keychain','--password-store=basic','--no-sandbox','--disable-gpu',f],stdout=S.DEVNULL,stderr=S.DEVNULL)
        for i in range(60):
            time.sleep(1)
            try: s.b=pw.chromium.connect_over_cdp('http://127.0.0.1:'+DP); s.p=[p for c in s.b.contexts for p in c.pages if 'workbench' in p.url][0]; s.p.wait_for_selector('.view-lines',timeout=20000); break
            except Exception as e: err=e
        else: raise err
        time.sleep(5); tap('esc'); s.k='editor'; s.p.evaluate("window.__ed=1;window.G=()=>[...document.querySelectorAll('.part.editor .view-lines .view-line')].sort((a,b)=>parseFloat(a.style.top)-parseFloat(b.style.top)).map(e=>e.textContent).join('\\n');window.F=()=>{let e=document.querySelector('.native-edit-context,.inputarea');e&&e.focus()}")
    def kind(s,n): s.origin(); b=s.p.query_selector('.part.editor .view-lines').bounding_box(); click(s.o[0]+b['x']+300,s.o[1]+b['y']+200); s.focus()
    def close(s): s.b.close(); quiet('taskkill /f /im Code.exe') if WIN else quiet(['pkill','-9','-f','remote-debugging-port='+DP])
class Obsidian(Page):
    def __init__(s,pw):
        d=tempfile.mkdtemp(); v=d+'/v'; os.makedirs(v+'/.obsidian'); open(v+'/a.md','w').close(); json.dump({'main':{'id':'m','type':'split','children':[{'id':'t','type':'tabs','children':[{'id':'l','type':'leaf','state':{'type':'markdown','state':{'file':'a.md','mode':'source','source':False}}}]}],'direction':'vertical'},'active':'l','lastOpenFiles':['a.md']},open(v+'/.obsidian/workspace.json','w'))
        c=os.path.join(os.environ['APPDATA'],'obsidian') if WIN else os.path.expanduser('~/Library/Application Support/obsidian' if MAC else '~/.config/obsidian'); os.makedirs(c,exist_ok=True); json.dump({'vaults':{'a1b2c3d4e5f60718':{'path':os.path.abspath(v),'ts':1766000000000,'open':True}}},open(c+'/obsidian.json','w'))
        s.pr=S.Popen([os.environ['OBSIDIAN'],'--remote-debugging-port='+DP,'--no-sandbox','--disable-gpu'],stdout=S.DEVNULL,stderr=S.DEVNULL); err=None
        for i in range(60):
            time.sleep(1)
            try: s.b=pw.chromium.connect_over_cdp('http://127.0.0.1:'+DP); s.p=[p for c in s.b.contexts for p in c.pages][0]; s.p.wait_for_selector('.cm-content',timeout=15000); break
            except Exception as e: err=e
        else: raise err
        time.sleep(3); s.k='note'; s.p.evaluate("window.G=()=>[...document.querySelectorAll('.cm-content .cm-line')].map(e=>e.textContent).join('\\n').replace(/\u200b/g,'');window.F=()=>document.querySelector('.cm-content').focus()")
    def kind(s,n): s.origin(); b=s.p.query_selector('.cm-content').bounding_box(); click(s.o[0]+b['x']+200,s.o[1]+b['y']+15); s.focus()
    def close(s): s.b.close(); quiet('taskkill /f /im Obsidian.exe') if WIN else quiet(['pkill','-9','-f','remote-debugging-port='+DP])
def setclip(t):
    if WIN: S.run(['powershell','-NoProfile','-Command','-'],input=("Set-Clipboard -Value ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('"+__import__('base64').b64encode(t.encode()).decode()+"')))\n").encode()) if 0 else __import__('pyperclip').copy(t)
    elif MAC: S.run(['pbcopy'],input=t.encode(),env=dict(os.environ,LANG='en_US.UTF-8'))
    else: S.run('timeout 5 xclip -selection clipboard -i >/dev/null 2>&1',shell=True,input=t.encode())
def getclip():
    if WIN: return __import__('pyperclip').paste()
    if MAC: return S.run(['pbpaste'],stdout=S.PIPE,env=dict(os.environ,LANG='en_US.UTF-8')).stdout.decode('utf8','replace')
    return S.run('timeout 3 xclip -selection clipboard -o',shell=True,stdout=S.PIPE,stderr=S.DEVNULL).stdout.decode('utf8','replace')
class Native:
    """a program without Playwright: the text is cut to the clipboard"""
    web=False; can=set('kp'); k='text'
    def __init__(s,pw):
        S.run('true' if not WIN else 'cd',shell=True); s.pr=S.Popen(NATIVE[APP],shell=isinstance(NATIVE[APP],str),stdout=None if APP=='wt' else S.DEVNULL,stderr=None if APP=='wt' else S.DEVNULL); time.sleep(float(os.environ.get('WAIT') or {'word':20}.get(APP,6))); (shot(),[tap('esc',after=700) for _ in range(3)],shot()) if APP=='word' else 0
    def kind(s,n): (click(500,450) if n==0 or 1 else 0)
    def ready(s): pass
    def clear(s): tap('a',CMD,after=30); tap('\b',after=60)
    def text(s):
        for i in range(4):
            setclip('@@none'); tap('a',CMD,after=30+40*i); tap('c',CMD,after=50+80*i); g=getclip()
            if g!='@@none': return g
        if APP=='word' and COUNT['blank']<3: COUNT['blank']+=1; shot()
        return ''
    def close(s): (None if APP=='wt' else quiet('taskkill /f /im '+{'word':'winword'}.get(APP,APP)+'.exe')) if WIN else s.pr.kill()
LINE=os.path.join(TMP,'line'+os.environ.get('DISPLAY','')[1:]+'.txt')
class Term(Native):
    """a shell line in a terminal: Enter hands the text over"""
    can=set('k'); k='line'; F=LINE
    def clear(s): open(s.F,'w').close()
    def text(s):
        if not s.done: tap('\n',after=30); s.done=True
        return open(s.F,encoding='utf8',errors='replace').read()
SHELL='while IFS= read -e -r l; do printf "%s\\n" "$l" >> '+LINE+'; done'
NATIVE={'mousepad':['mousepad','--disable-server'],'kate':['kate','-n','/tmp/k'+os.environ.get('DISPLAY','')[1:]+'.txt'],'gedit':['gnome-text-editor'],'writer':['soffice','--norestore','--nologo','--writer'],'xterm':['xterm','-fa','DejaVu Sans Mono','-geometry','140x40','-e','bash','-c',SHELL],'konsole':['konsole','-e','bash','-c',SHELL],
 'notepad++':r'"C:\Program Files\Notepad++\notepad++.exe" -nosession -multiInst','notepad':'notepad.exe','word':r'"C:\Program Files\Microsoft Office\root\Office16\WINWORD.EXE" /q /w','wt':['wt.exe','-w','new','--pos','0,0','--size','120,30',sys.executable,os.path.join(HERE,'line.py'),LINE]}
KIND={'wt':Term,'vscode':Code,'obsidian':Obsidian,'xterm':Term,'konsole':Term}
COUNT=collections.Counter(); R=collections.defaultdict(collections.Counter); APPS={'chrome':Browser,'edge':Browser,'firefox':Browser,'webkit':Browser,'chromium':Browser}
LOG=os.path.join(TMP,'vilex-tsf.log')
def tail(at):
    # what the TSF service saw in the last case
    try:
        f=open(LOG,encoding='utf8',errors='replace'); f.seek(at); print(''.join('  LOG '+l for l in f.read().split('\n')[:160] for l in [l+'\n']),end='')
    except OSError: pass
def once(b,c):
    global FROM; FROM=os.path.getsize(LOG) if os.path.exists(LOG) else 0
    b.done=False; b.ready(); b.clear(); nap(30); first=True
    for s in c['s']:
        if isinstance(s,str): typ(s[:-1] if isinstance(b,Term) and s.endswith('\n') else s,c['mode'])
        elif s[0]=='c': nap(60); settle(b); b.at(s[1])
        elif s[0]=='k':
            for _ in range(s[2] if len(s)>2 else 1): tap(s[1],*[CMD if m=='ctrl' else m for m in s[3:]],after=25)
        elif s[0]=='p': setclip(s[1]); nap(60); tap('v',CMD,after=200)
    want={norm(c['w']),norm(c['c'] or c['w'])}; t=time.time(); old=None; g=b.text()
    while time.time()-t<(2.5 if b.web else 1):
        if norm(g) in want: nap(25); h=b.text() if b.web else g; 
        else: nap(140); h=b.text()
        if norm(g)==norm(h) and (norm(g) in want or old==norm(g)): break
        old=norm(g); g=h
    return norm(g)
def settle(b):
    a=b.text()
    for _ in range(8):
        nap(40); h=b.text()
        if h==a: return
        a=h
def need(c): return {s[0] for s in c['s'] if not isinstance(s,str)}
def main():
    from playwright.sync_api import sync_playwright
    cs=json.load(open(os.path.join(HERE,os.environ.get('CASES') or 'cases.json'),encoding='utf8')); cls=KIND.get(APP) or APPS.get(APP) or Native; cs=[c for c in cs if need(c)<=cls.can and not(cls is Term and c['g']=='select all, replace')]
    skip=set(json.load(open(os.path.join(HERE,'skip.json')))); cs=[c for c in cs if c['i'] not in skip]
    if os.environ.get('ONLY'): o=set(map(int,os.environ['ONLY'].split(','))); cs=[c for c in cs if c['i'] in o][PART%OF::OF]
    else: cs=cs[PART::OF]
    cs.sort(key=lambda c:c['m']); chunks=[]
    for m in('telex','vni'): x=[c for c in cs if c['m']==m]; chunks+=[x[i:i+50] for i in range(0,len(x),50)]
    chunks=[c for i in range(7) for c in chunks[i::7]]; n=0; b=None; errs=0; T0=time.time()
    with sync_playwright() as pw:
        for ci,chunk in enumerate(chunks):
            if time.time()>END: break
            try:
                vilex()
                if b is None: b=cls(pw)
                b.kind(ci); b.done=False; typ('ta '); time.sleep(.3); b.text(); b.clear()
                for c in chunk:
                    if time.time()>END: break
                    g=once(b,c); w=norm(c['w']); k=norm(c['c'] or c['w']); n+=1; key=(c['g'],b.k)
                    if g==w: R[key]['ok']+=1; continue
                    if g==k: R[key]['core']+=1; continue
                    os.environ.get('LOG') and tail(FROM); more=[once(b,c)]
                    if more[0] not in(w,k): vilex(); b.kind(ci); more.append(once(b,c))
                    how='always' if len(more)==2 and more[1] not in(w,k) else 'once'; R[key][how]+=1
                    print('BAD',json.dumps(dict(i=c['i'],how=how,app=APP,k=b.k,g=c['g'],mode=c['mode'],s=c['s'],got=g,again=more,want=w),ensure_ascii=False))
                errs=0
            except Exception as e:
                errs+=1; print('ERR',ci,repr(e)[:300]); shot(); COUNT['err']+=1
                try: b and b.close()
                except Exception: pass
                b=None
                if errs>3: break
            if ci%5==0: print('AT',ci,n,f'{time.time()-T0:.0f}s',flush=True)
        try: b and b.close()
        except Exception: pass
    print('SUM',json.dumps(dict(app=APP,os='windows' if WIN else 'macos' if MAC else 'linux',ver=quiet([VX,'--phien-ban']).strip(),part=PART,n=n,secs=round(time.time()-T0),alive=alive(),count=COUNT,r=[[*k,dict(v)] for k,v in R.items()]),ensure_ascii=False)); os._exit(0)
main()
