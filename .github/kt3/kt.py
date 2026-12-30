# Types into real apps through the real keyboard and reads the text back. usage: kt.py app,app
import subprocess as S,time,json,os,sys,tempfile,shutil,base64,io,threading,http.server
WIN=os.name=='nt'; HERE=os.path.dirname(os.path.abspath(__file__)); TMP=tempfile.gettempdir()
VX=os.environ['VILEX']
STATE={}
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s,*a): super().__init__(*a,directory=os.path.join(HERE,'web'))
    def do_POST(s):
        d=json.loads(s.rfile.read(int(s.headers['content-length']))); STATE.clear(); STATE.update(d); s.send_response(204); s.end_headers()
    def log_message(s,*a): pass
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',8000),H).serve_forever,daemon=True).start()
MAIN='Tooi ddang gox tieengs vieetj phaamr quas suwar looxi vaf ddi hocj '
MENDS='tooi ddif<<ddi hocj<<oc '
VNI=os.environ.get('METHOD')=='vni'
W2={k:v for k,v in (x.split('=') for x in 'tooi=to6i ddang=d9ang gox=go4 tieengs=tie61ng vieetj=vie65t phaamr=pha63m quas=qua1 suwar=su73a looxi=lo64i vaf=va2 ddi=d9i hocj=ho5c ddif=d9i2 banj=ba5n cos=co1 theer=the63 chaats=cha61t chuwax=chu74a chuwx=chu74 ohocj=oho5c ddohocj=ddoho5c baif=ba2i itooi=ito6i cwtooi=cwto6i ciwtooi=ciwto6i dwitooi=dwito6i uddddohocj=uddddoho5c odd=od9'.split())}
def vn(s):
    if not VNI: return s
    return __import__('re').sub(r'[A-Za-z]+',lambda m:(lambda r:(r[0].upper()+r[1:] if m[0][0].isupper() else r))(W2.get(m[0].lower(),m[0])),s)
def want(s): return S.run([VX,'--thu'],input=(vn(s)+'\n').encode(),stdout=S.PIPE).stdout.decode().rstrip('\r\n')
WMAIN=want(MAIN); print('WANT',repr(WMAIN))
if WIN:
    import ctypes as C, ctypes.wintypes as W, pyperclip
    from PIL import ImageGrab
    u=C.WinDLL('user32'); k=C.WinDLL('kernel32'); u.SystemParametersInfoW(0x2001,0,C.c_void_p(0),2)
    u.keybd_event.argtypes=[C.c_ubyte,C.c_ubyte,C.c_uint,C.c_size_t]
    VK={' ':32,'<':8,'\n':13,'[':36,']':35,'!':27,'>':39,'/':0xBF}; EXT={36,35,39}
    def one(v,up): u.keybd_event(v,u.MapVirtualKeyW(v,0)&255,(2 if up else 0)|(1 if v in EXT else 0),0)
    def key(c,hold=0.008):
        sh=c.isupper(); v=VK.get(c) or ord(c.upper())
        if sh: one(0xA0,0)
        one(v,0); time.sleep(hold); one(v,1)
        if sh: one(0xA0,1)
    def combo(c): one(0xA2,0); time.sleep(.03); key(c); time.sleep(.03); one(0xA2,1); time.sleep(.4)
    def windows():
        out={}
        def f(h,_):
            if u.IsWindowVisible(h):
                b=C.create_unicode_buffer(200); u.GetWindowTextW(h,b,200); p=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(p))
                if b.value: out[h]=(p.value,b.value)
            return True
        u.EnumWindows(C.WINFUNCTYPE(C.c_bool,W.HWND,W.LPARAM)(f),0); return out
    def front(old,secs=25):
        t=time.time()
        while time.time()-t<secs:
            new=[h for h in windows() if h not in old]
            if new: time.sleep(2.5); new=[h for h in windows() if h not in old] or new; break
            time.sleep(.3)
        else: print('   no window'); return None
        h=new[0]
        for i in range(6):
            if u.GetForegroundWindow()==h: break
            if i: key('!')
            u.ShowWindow(h,6 if i>2 else 5); u.ShowWindow(h,9); one(0x12,0); u.SetForegroundWindow(h); one(0x12,1); time.sleep(.8)
        else: print('   NOT IN FRONT')
        f=u.GetForegroundWindow(); print('   front',windows().get(f)); return h
    def close(h):
        if h: u.PostMessageW(h,0x10,0,0); time.sleep(1)
    def getclip(): return pyperclip.paste()
    def setclip(s): pyperclip.copy(s)
    def shot(n):
        b=io.BytesIO(); im=ImageGrab.grab(); im.thumbnail((900,700)); im.convert('RGB').save(b,'JPEG',quality=35); print('SHOT',n.replace(' ','_'),base64.b64encode(b.getvalue()).decode())
    RAW=[sys.executable,os.path.join(HERE,'line.py')]
else:
    T=['sudo',os.path.join(HERE,'typer')]
    def ty(*a):
        try: return S.run(T+list(a),stdout=S.PIPE,timeout=40).stdout.decode()
        except S.TimeoutExpired: print('   typer timeout')
    def combo(c): ty('cmd',c); time.sleep(.4)
    def windows(): return {}
    def getclip(): return S.run(['pbpaste'],stdout=S.PIPE,env=dict(os.environ,LANG='en_US.UTF-8')).stdout.decode('utf8','replace')
    def setclip(s): S.run(['pbcopy'],input=s.encode(),env=dict(os.environ,LANG='en_US.UTF-8'))
    def shot(n):
        p='/tmp/shot.jpg'; S.run(['screencapture','-x','-t','jpg',p]); S.run(['sips','-Z','900','-s','formatOptions','35',p],stdout=S.DEVNULL)
        if os.path.exists(p): print('SHOT',n.replace(' ','_'),base64.b64encode(open(p,'rb').read()).decode())
def keys(s,ms=60):
    s=vn(s)
    if WIN:
        for c in s: key(c); time.sleep(ms/1000)
    else: ty('keys',s,str(ms))
def fast(s): keys(s,6)
def norm(s): return (s or '').replace('\xa0',' ').replace('\r','').replace('\ufeff','').rstrip()
BAD={}
def rep(app,test,got,exp):
    ok=norm(got)==norm(exp); print(('OK    | ' if ok else 'WRONG | ')+app+' | '+test+('' if ok else f' | got {got!r} | want {exp!r}'))
    if not ok and BAD.setdefault(app,0)<2: BAD[app]+=1; shot(app+' '+test)
    sys.stdout.flush(); return ok
def pop(cmd): return S.Popen(cmd,shell=isinstance(cmd,str),stdout=S.DEVNULL,stderr=S.DEVNULL,stdin=S.DEVNULL)
def grab():
    for i in range(4):
        combo('a'); setclip('NONE'); time.sleep(.2); combo('c'); time.sleep(.3+.4*i); g=getclip()
        if g!='NONE': break
    return g
def settled():
    old=None; t=time.time()
    while time.time()-t<12:
        time.sleep(1.3)
        if STATE.get('text')==old: break
        old=STATE.get('text')
    return STATE.get('text')
def wipe(): combo('a'); key('<') if WIN else ty('keys','<','60'); time.sleep(.3)
def tests(app,read,clean,middle=True):
    for name,s,f in [('normal',MAIN,keys),('fast',MAIN,fast),('backspace',MENDS,keys)]:
        f(s); time.sleep(.8); g=read(); w=WMAIN if s==MAIN else 'tôi đi hoc'
        if not rep(app,name,g,w): clean(); f(s); time.sleep(1); rep(app,name+' lan 2',read(),w)
        clean()
    if middle:
        keys('banj tooi'); (keys('[') if WIN else ty('home')); keys('vieetj '); time.sleep(.5); rep(app,'insert before',read(),'việt bạn tôi'); clean()
        keys('hocj\nvieetj '); time.sleep(.5); rep(app,'enter',read(),'học\nviệt'); clean()
VIMS=[('dd','hai ba\nbon\n'),('x','ot nam\nhai ba\nbon\n'),('dw','nam\nhai ba\nbon\n'),('ofoo','mot nam\nfoo\nhai ba\nbon\n'),('itooi ','tôi mot nam\nhai ba\nbon\n'),('ohocj baif','mot nam\nhọc bài\nhai ba\nbon\n'),('ohocj baif!dd','mot nam\nhai ba\nbon\n'),('cwtooi ','tôi  nam\nhai ba\nbon\n'),('ohocj !uddddohocj ','bon\nhọc \n'),('ddohocj !odd','hai ba\nhọc \nđ\nbon\n')]
def vim(app,opencmd,closefn):
    f=os.path.join(TMP,'vc.txt')
    for ms in (120,20):
        for c,exp in VIMS:
            open(f,'w',newline='\n').write('mot nam\nhai ba\nbon\n'); h=opencmd(f); print('   T0',int(time.time()*1000)%1000000,c,ms); keys(c,ms); time.sleep(.4); keys('!'); time.sleep(.5); keys('ZZ',120); time.sleep(1); g=open(f,encoding='utf8').read(); rep(app,f'vim {c} {ms}ms',g,exp); closefn(h)
def bar(app,w,label=''):
    combo('l'); keys(w,90); time.sleep(.5); rep(app,'address bar '+label+w.strip(),grab(),want(w)); keys('!'); keys('!')
def browser(app,open_url,ready):
    U='http://127.0.0.1:8000/'; open_url(U+'index.html?k=input'); ready(); time.sleep(5)
    if not WIN: ty('arrow')
    def go(u): STATE.clear(); combo('l'); setclip(u); combo('v'); keys('\n'); time.sleep(2.2)
    go('http://coc.localhost:8000/index.html?k=input')
    for n in ['input','trim','ce','pm','lexical','react','quill','cm','slate']:
        go(U+'index.html?k='+n)
        if STATE.get('kind')!=n: time.sleep(3)
        if STATE.get('kind')!=n: rep(app,n,'NOPAGE '+repr(STATE)[:80],n); continue
        keys(MAIN); ok=rep(app,'page '+n,settled(),WMAIN)
        go(U+'index.html?k='+n+'&2'); fast(MAIN); rep(app,'page '+n+' fast',settled(),WMAIN)
    go(U+'pw.html'); keys('matjkhaaur'); time.sleep(.8); rep(app,'password box keeps keys',STATE.get('text'),'matjkhaaur')
    for w in ['cos ','phaamr ','quas ','suwar ']: bar(app,w)
exec(open(os.path.join(HERE,'win_apps.py' if WIN else 'mac_apps.py'),encoding='utf8').read())
exec(open(os.path.join(HERE,'moi.py'),encoding='utf8').read())
for n in sys.argv[1].split(','):
    print('##',n,time.strftime('%H:%M:%S'),flush=True)
    try: APPS[n]()
    except Exception as e: print('ERR',n,repr(e),flush=True)
