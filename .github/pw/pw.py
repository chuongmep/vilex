# Playwright opens the browser, finds the boxes and reads the text. The keys and the clicks are real Windows ones,
# because keys sent by Playwright itself go straight to the page and never reach an input method.
# usage: pw.py browser part of-parts (or: pw.py browser edit | form)
import ctypes as C,ctypes.wintypes as W,json,os,sys,time,subprocess as S,base64,threading,http.server,shutil,io
from PIL import ImageGrab
from playwright.sync_api import sync_playwright
HERE=os.path.dirname(os.path.abspath(__file__)); VX=os.environ['VILEX']; B=sys.argv[1]; MODE=sys.argv[2]; CONF=os.path.join(os.environ['APPDATA'],'vilex')
u=C.WinDLL('user32'); u.SetProcessDPIAware(); u.SystemParametersInfoW(0x2001,0,C.c_void_p(0),2); u.keybd_event.argtypes=[C.c_ubyte,C.c_ubyte,C.c_uint,C.c_size_t]
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s,*a): super().__init__(*a,directory=os.path.join(HERE,'web'))
    def do_POST(s): s.rfile.read(int(s.headers['content-length'])); s.send_response(204); s.end_headers()
    def log_message(s,*a): pass
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',8000),H).serve_forever,daemon=True).start()
BACK,TAB,ENTER,ESC,END,HOME,LEFT,RIGHT,UP,DOWN,DEL=8,9,13,27,35,36,37,39,38,40,46; EXT={35,36,37,38,39,40,46}
def one(v,up): u.keybd_event(v,u.MapVirtualKeyW(v,0)&255,(2 if up else 0)|(1 if v in EXT else 0),0)
def tap(v,*mods,hold=.008):
    for m in mods: one(m,0); time.sleep(.02)
    one(v,0); time.sleep(hold); one(v,1)
    for m in mods[::-1]: time.sleep(.02); one(m,1)
CTRL,SHIFT=0xA2,0xA0
def typ(s,gap=.028):
    for c in s:
        if c=='<<'[0]: tap(BACK)
        elif c=='\n': tap(ENTER)
        elif c=='\t': tap(TAB)
        else:
            r=u.VkKeyScanW(ord(c)); sh=r>>8&1
            if sh: one(SHIFT,0); time.sleep(.012)
            one(r&255,0); time.sleep(.008); one(r&255,1)
            if sh: time.sleep(.012); one(SHIFT,1)
        time.sleep(gap)
def click(x,y,n=1):
    u.SetCursorPos(int(x),int(y)); time.sleep(.06)
    for _ in range(n): u.mouse_event(2,0,0,0,0); time.sleep(.03); u.mouse_event(4,0,0,0,0); time.sleep(.06)
    time.sleep(.2)
def vilex():
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL); shutil.rmtree(CONF,ignore_errors=True); os.makedirs(CONF); open(CONF+r'\cai-dat.txt','w',newline='\n').write('bat=1\nkieu-go=mix\n'); S.Popen([VX,'--an']); time.sleep(2.5)
def norm(s): return (s or '').replace('\xa0',' ').replace('\r','').replace('\ufeff','').rstrip()
def shot(n):
    b=io.BytesIO(); im=ImageGrab.grab(); im.thumbnail((1000,750)); im.convert('RGB').save(b,'JPEG',quality=40); print('SHOT',n.replace(' ','_'),base64.b64encode(b.getvalue()).decode())
def fg():
    b=C.create_unicode_buffer(200); u.GetWindowTextW(C.c_void_p(u.GetForegroundWindow()),b,200); return b.value
CSS='input,textarea,[contenteditable],.cm-editor{font:22px Consolas!important;width:820px;min-height:34px} textarea,[contenteditable],.cm-editor{min-height:150px} .ProseMirror{min-height:150px} body{margin:20px}'
# where a letter of the focused box is, in the page: works in inputs by measuring, elsewhere by the DOM
AT='''n=>{let d=document,e=d.activeElement;while(e&&e.shadowRoot&&e.shadowRoot.activeElement)e=e.shadowRoot.activeElement;
 if('value' in e&&e.tagName!='BUTTON'){let s=getComputedStyle(e),c=d.createElement('canvas').getContext('2d');c.font=s.fontSize+' '+s.fontFamily;let r=e.getBoundingClientRect();
  let t=e.value.slice(0,n).split('\\n'),lh=parseFloat(s.lineHeight)||parseFloat(s.fontSize)*1.18;
  return [r.left+parseFloat(s.borderLeftWidth)+parseFloat(s.paddingLeft)+c.measureText(t[t.length-1]).width-e.scrollLeft,e.tagName=='INPUT'?r.top+r.height/2:r.top+parseFloat(s.borderTopWidth)+parseFloat(s.paddingTop)+lh*(t.length-.5)]}
 let w=d.createTreeWalker(e,4),x,k=n,last;while(x=w.nextNode()){last=x;if(k<=x.length)break;k-=x.length}
 if(!last){let r=e.getBoundingClientRect();return [r.left+5,r.top+15]}
 let g=d.createRange(),o=Math.min(k,last.length);g.setStart(last,o);g.setEnd(last,o);let r=g.getClientRects()[0]||g.getBoundingClientRect();
 if(!r.height&&o){g.setStart(last,o-1);r=g.getBoundingClientRect();return [r.right,r.top+r.height/2]}
 return [r.left,r.top+r.height/2]}'''
class Br:
    def __init__(s,pw):
        kw=dict(headless=False)
        s.b=pw.firefox.launch(**kw) if B=='firefox' else pw.chromium.launch(channel={'chrome':'chrome','edge':'msedge'}[B],args=['--start-maximized'],**kw)
        s.c=s.b.new_context(no_viewport=True); s.p=s.c.new_page(); s.p.goto('http://127.0.0.1:8000/index.html?k=input'); s.p.bring_to_front(); time.sleep(1.5); s.cal()
    def cal(s):
        # where the page is on the screen, from one real mouse move
        s.p.evaluate("window.M=null;addEventListener('mousemove',e=>window.M=[e.screenX-e.clientX,e.screenY-e.clientY],true)")
        for i in range(8):
            u.SetCursorPos(400+7*i,420+5*i); time.sleep(.15); s.o=s.p.evaluate('window.M')
            if s.o: break
        else: print('   NO MOUSE',fg()); shot('no mouse'); s.o=[0,90]
        # the first click also brings the window to the front
        click(s.o[0]+900,s.o[1]+500)
    def kind(s,k):
        s.k=k; s.p.goto('http://127.0.0.1:8000/index.html?k='+k); s.p.add_style_tag(content=CSS); time.sleep(.6); s.cal(); s.focus()
    def focus(s): s.p.evaluate('F()'); time.sleep(.1)
    def text(s): return s.p.evaluate('G()')
    def read(s,f=None):
        f=f or s.text; time.sleep(.22); a=f(); t=time.time()
        while time.time()-t<3:
            time.sleep(.13); b=f()
            if a==b: break
            a=b
        return a
    def clear(s):
        s.focus()
        for _ in range(3):
            tap(65,CTRL); time.sleep(.05); tap(BACK); time.sleep(.12)
            if not norm(s.text()): return
        print('   not cleared',s.k,repr(s.text()),fg())
    def at(s,n,times=1): x,y=s.p.evaluate(AT,n); click(s.o[0]+x+.5,s.o[1]+y,times)
    def ready(s):
        if not s.p.evaluate('document.hasFocus()'):
            print('   lost focus to',repr(fg())); shot('lost focus'); s.p.bring_to_front(); click(s.o[0]+900,s.o[1]+500); s.focus()
R=dict(habit=0,ok=0,core=0,once=0,wrong=0,two=0); SHOTS=[0]
def judge(n,g,run,want,core=None,two=False):
    """run() types the case and gives the text back. A wrong case runs two more times, to tell a bug from an accident"""
    got=norm(run()); w=norm(want); c=norm(core if core is not None else want)
    if got==w: R['ok']+=1; return 'ok'
    if two and got==c: R['two']+=1; return 'two'
    if got==c: R['core']+=1; print('CORE  |',B,'|',g,'|',n,'| got',repr(got),'| want',repr(w)); return 'core'
    more=[norm(run())]; vilex(); more.append(norm(run())); k='once' if all(m in (w,c) for m in more) else 'habit' if more[1] in (w,c) else 'wrong'; R[k]+=1
    print(k.upper().ljust(5),'|',B,'|',g,'|',n,'| got',repr(got),'| again',more,'| want',repr(w),'' if c==w else '| core '+repr(c),flush=True)
    if SHOTS[0]<6: SHOTS[0]+=1; shot(g+' '+n[:30])
    return k
KINDS=['textarea','input','ce','pm','lexical','react','quill','cm','slate','trim']
def batch(n,name,f):
    t=time.time(); old=dict(R); vilex()
    try:
        with sync_playwright() as pw:
            b=Br(pw); f(b); b.b.close()
    except Exception as e: print('ERR batch',n,repr(e)[:400]); shot('error')
    d={k:R[k]-old[k] for k in R}; print(f'BATCH {B} {n} {name}: {sum(d.values())} cases, {d}, {time.time()-t:.0f}s, vilex alive: {S.run('tasklist',shell=True,stdout=S.PIPE).stdout.count(b"vilex.exe")}',flush=True)
def words():
    cs=json.load(open(os.path.join(HERE,'cases.json'),encoding='utf8')); part,of=int(MODE),int(sys.argv[3]); off={'chrome':0,'edge':3,'firefox':6}[B]
    for i in range(0,len(cs),50):
        n=i//50
        if n%of!=part: continue
        k=KINDS[(n+off)%len(KINDS)]
        def f(b):
            b.kind(k)
            for c in cs[i:i+50]:
                def run():
                    b.ready(); b.clear(); typ(c['k']+' '); return b.read()
                judge(c['k'],c['g']+' in '+k,run,c['w'],c['c'],c.get('two',False))
        batch(n+1,k,f)
MAIN='Tooi ddang gox tieengs vieetj phaamr quas suwar looxi vaf ddi hocj '; WMAIN='Tôi đang gõ tiếng việt phẩm quá sửa lỗi và đi học'
E=[ # name, steps, what must come out. A number clicks before that letter, ('d',n) double-clicks
 ('ru, click, awr',['ru',2,'awr '],'rửa'),('Ru, click, awr',['Ru',2,'awr '],'Rửa'),('tooi hoc, click, j',['tooi hoc',7,'j '],'tôi học'),
 ('tieeng, End, s',['tieeng',END,'s '],'tiếng'),('dduong, click, f',['dduong',5,'f '],'đường'),('click after the space, Backspace, j',['tooi hoc ',8,'<j '],'tôi học'),
 ('mark on a word in the middle',['tooi hoc ba',7,'j'],'tôi học ba'),('mark on the first word',['toi hocj',3,'o'],'tôi học'),('delete a letter, type it again',['hocj baif',3,'<c'],'học bài'),
 ('vowel inside a word',['vit nam',2,'eej'],'việt nam'),('Home, new word',['hocj',HOME,'anh '],'anh học'),('Home, new word with marks',['hocj',HOME,'tooi '],'tôi học'),
 ('select all, type over',['tooi ddi hocj ',(65,CTRL),'vaf '],'và'),('type over a selected word',['tooi hocj',(LEFT,SHIFT),(LEFT,SHIFT),(LEFT,SHIFT),'ddi '],'tôi đi'),
 ('double click a word, type over',['tooi hocj baif',('d',6),'ddi '],'tôi đi bài'),('Ctrl+Left, new word',['tooi thichs',(LEFT,CTRL),'raats '],'tôi rất thích'),
 ('Ctrl+Backspace, new word',['tooi hocj',(BACK,CTRL),'ddi '],'tôi đi'),('paste, then a mark',['tooi ',('p','xin chao'),'f '],'tôi xin chào'),('paste over all, new word',['hocj ',(65,CTRL),('p','nhà '),'cuar '],'nhà của'),
 ('Left into a word, mark',['hoc baf',LEFT,LEFT,LEFT,'j'],'học bà'),('Delete key, new word',['tooi hocj',3,DEL,' ddi '],'tôi đi học'),('change the tone after a click',['tooi hocs',7,'j '],'tôi học'),
 ('click, new sentence',['tooi ',4,MAIN],'tôi '+WMAIN),('click, English',['tooi ',4,'hello world test '],'tôi hello world test'),('click, new word at once',['anh ',4,'ddi ',7,'hocj ',11,'baif '],'anh đi học bài'),
]
def steps(b,ss):
    for s in ss:
        if isinstance(s,str): typ(s)
        elif isinstance(s,tuple) and s[0]=='d': b.read(); b.at(s[1],2)
        elif isinstance(s,tuple) and s[0]=='p': S.run('clip',input=s[1].encode('utf-16'),shell=True); time.sleep(.2); tap(86,CTRL); time.sleep(.35)
        elif isinstance(s,tuple): tap(*s); time.sleep(.12)
        elif s in EXT: tap(s); time.sleep(.1)
        else: b.read(); b.at(s)
def edit():
    ks=[k for k in KINDS if k!='trim']+['slow']
    for n in range(0,len(ks),2):
        def f(b):
            for k in ks[n:n+2]:
                b.kind(k)
                for name,ss,w in E:
                    def run():
                        b.ready(); b.clear(); time.sleep(.1); steps(b,ss); return ' '.join(b.read().split())
                    judge(name,'edit in '+k,run,w)
        batch(n//2+1,'+'.join(ks[n:n+2]),f)
PAGE='''<!doctype html><meta charset=utf-8><style>'''+CSS+'''input,textarea{min-height:0;display:block;margin:4px} textarea{min-height:60px;height:60px}</style>
<input id=a><input id=b><input id=pw type=password><input id=se type=search><input id=em type=text inputmode=email><input id=te type=tel><input id=ur type=url><input id=nu type=number><input id=up style="text-transform:uppercase">
<input id=max maxlength=9><input id=dl list=l><datalist id=l><option>phaamr<option>phẩm chất<option>công ty</datalist><input id=ac><textarea id=chat></textarea><div id=out></div>
<div id=bold contenteditable>xin <b>cha</b> anh</div><iframe id=fr srcdoc="<input id=fi style='font:22px Consolas'>" height=50></iframe><div id=sh></div><textarea id=long></textarea><input id=re><input id=cap>
<script>let q=i=>document.getElementById(i);sh.attachShadow({mode:'open'}).innerHTML='<input id=si style="font:22px Consolas">';
let W=['công ty','phẩm chất','có mặt','quang','sửa'];ac.oninput=e=>{if(e.inputType=='insertText'||1){let v=ac.value,m=v&&!(e.inputType||'').startsWith('delete')&&W.find(w=>w.startsWith(v)&&w!=v);if(m){ac.value=m;ac.setSelectionRange(v.length,m.length)}}};
chat.onkeydown=e=>{if(e.key=='Enter'&&!e.shiftKey){e.preventDefault();out.textContent+=chat.value+'|';chat.value=''}};re.oninput=()=>{let v=re.value,s=re.selectionStart;setTimeout(()=>{re.value=v==re.value?v:re.value},0)};cap.oninput=()=>{let s=cap.selectionStart;cap.value=cap.value.replace(/(^|\\s)(\\S)/g,(m,a,b)=>a+b.toUpperCase());cap.setSelectionRange(s,s)};
long.value=('một hai ba bốn năm sáu bảy tám chín mười '.repeat(600)).trim();</script>'''
def form():
    open(os.path.join(HERE,'web','form.html'),'w',encoding='utf8').write(PAGE); M=MAIN; WM=WMAIN
    def f(b):
        p=b.p
        def fresh(z=1):
            p.goto('http://127.0.0.1:8000/form.html'); time.sleep(.3); b.cal()
        V=lambda i:(lambda:p.evaluate("i=>document.getElementById(i).value",i)); F=lambda i:(p.evaluate("i=>{let e=document.getElementById(i);e.scrollIntoView({block:'center'});e.focus()}",i),time.sleep(.3))
        def field(i,k,w,name=None,read=None):
            def run():
                b.ready() if 0 else None; F(i); tap(65,CTRL); tap(BACK); time.sleep(.1); typ(k); return b.read(read or V(i))
            judge(name or i+' '+k[:14],'form',run,w)
        def bold(n,k):
            def g():
                fresh(); F('bold'); b.at(n); typ(k); return b.read(lambda:p.evaluate('bold.innerText'))
            return g
        judge('mark inside bold text','form',bold(7,'f'),'xin chà anh'); judge('new word after bold text','form',bold(8,'cacs '),'xin cha các anh'); b.close() if 0 else None; return
        fresh()
        for i in ('a','se','em','te','ur','re'): field(i,M,WM,i+' sentence')
        field('pw','matjkhaaur vaf123','matjkhaaur vaf123','password keeps keys'); field('a','vaf ','và','after the password box'); field('nu','123','123'); field('up',M,WM,'uppercase style'); field('cap','nguyeenx vawn an ','Nguyễn Văn An','page rewrites the capital letters')
        field('max','tieengs vieetj ','tiếng việt'[:9],'maxlength 9'); field('max','vieetj ','việt','maxlength, short word')
        for k,w in [('phaamr ','phẩm'),('cos ','có'),('coong ty ','công ty')]: field('dl',k,w,'suggestion list '+k)
        for k,w in [('phaamr ','phẩm chất'),('cos ','có mặt'),('suwar ','sửa'),('quas ','quá'),('coong vieecj ','công việc')]: field('ac',k,w,'box that completes '+k)
        def tabs():
            fresh(); F('a'); typ('hocj\tbaif '); return b.read(lambda:V('a')()+'/'+V('b')())
        judge('Tab right after a word','form',tabs,'học/bài')
        def tabs2():
            fresh(); F('a'); typ('ddi\tquas'); return b.read(lambda:V('a')()+'/'+V('b')())
        judge('Tab, first word of the next box','form',tabs2,'đi/quá')
        def clicks():
            fresh(); F('a'); typ('ru'); F('b'); b.at(0); typ('hocj '); F('a'); b.at(2); typ('awr'); return b.read(lambda:V('a')()+'/'+V('b')())
        judge('two boxes, back to the first word','form',clicks,'rửa/học')
        def chat():
            fresh(); F('chat'); typ('ddi vaf\nhocj baif\nquas\nok nhes\nvaf\n',.01); return b.read(lambda:p.evaluate('out.textContent'))
        judge('chat, Enter right after the mark','form',chat,'đi và|học bài|quá|ok nhé|và|')
        judge('mark inside bold text','form',bold(7,'f'),'xin chà anh'); judge('new word after bold text','form',bold(8,'cacs '),'xin cha các anh')
        def ifr():
            fresh(); F('fr'); x=p.evaluate("()=>{let r=fr.getBoundingClientRect();return[r.left+30,r.top+20]}"); click(b.o[0]+x[0],b.o[1]+x[1]); typ('ru '); tap(LEFT); typ('awr'); return b.read(lambda:p.evaluate("fr.contentDocument.getElementById('fi').value"))
        judge('iframe, arrow, mark','form',ifr,'rửa')
        def sha():
            fresh(); p.evaluate("sh.scrollIntoView({block:'center'});sh.shadowRoot.getElementById('si').focus()"); typ('ru'); b.at(2); typ('awr '+M); return b.read(lambda:p.evaluate("sh.shadowRoot.getElementById('si').value"))
        judge('shadow DOM, click, mark, sentence','form',sha,'rửa '+WM)
        def longs(k,w):
            def g():
                fresh(); F('long'); x=p.evaluate("()=>{long.scrollTop=0;let r=long.getBoundingClientRect();return[r.left,r.top]}"); b.at(7); t=time.time(); typ(k); return b.read(lambda:V('long')()[:len(w)])
            return g
        judge('24,000 letters, word in the middle','form',longs(' vaf','một hai và ba bốn'),'một hai và ba bốn'); judge('24,000 letters, sentence','form',longs(' '+M.strip(),'một hai '+WM),'một hai '+WM)
        def zoom():
            fresh(); [tap(0xBB,CTRL) or time.sleep(.3) for _ in range(3)]; F('a'); typ('ru'); tap(END); typ('awr '+M); g=b.read(V('a')); tap(48,CTRL); time.sleep(.3); return g
        judge('zoomed page','form',zoom,'rửa '+WM)
        def tabsw():
            fresh(); F('a'); typ('tooi hoc'); q=b.c.new_page(); q.goto('http://127.0.0.1:8000/index.html?k=input'); time.sleep(.8); typ('ddi '); q.close(); p.bring_to_front(); time.sleep(.6); F('a'); tap(END); typ('j '); return b.read(V('a'))
        judge('another tab and back, mark','form',tabsw,'tôi học')
        def undo():
            fresh(); F('a'); typ('tooi hocj '); tap(90,CTRL); time.sleep(.3); tap(65,CTRL); typ('vaf '); return b.read(V('a'))
        judge('Ctrl+Z, select all, type','form',undo,'và')
        def gaps(g,s=M,w=WM):
            def r():
                F('a'); tap(65,CTRL); tap(BACK); typ(s,g); return b.read(V('a'))
            return r
        fresh()
        for g in (0,.004,.01,.02,.08,.15): judge(f'{int(g*1000)} ms between keys','form',gaps(g),WM)
        for i in range(8):
            def cf():
                F('a'); tap(65,CTRL); tap(BACK); typ('tooi ru'); b.at(6); typ('awr nhaf ',.004); return b.read(V('a'))
            judge('click, then fast typing '+str(i+1),'form',cf,'tôi rửa nhà')
    batch(1,'form',f); print('ALIVE',S.run('tasklist /fi "imagename eq vilex.exe"',shell=True,stdout=S.PIPE).stdout.count(b'vilex.exe'))
BOX={'input placeholder':'<input id=x placeholder="Search the web">','input aria-label':'<input id=x aria-label="Search the web">','input label and placeholder':'<input id=x aria-label="Search" placeholder="Type here to search">',
 'textarea placeholder':'<textarea id=x placeholder="Write a message"></textarea>','textarea label and placeholder':'<textarea id=x aria-label="Message" placeholder="Write a message to Claude"></textarea>',
 'editable aria-label':'<div id=x contenteditable role=textbox aria-label="Write your message"></div>','editable, placeholder drawn by CSS':'<style>#x:empty::before,#x p.e::before{content:"Write a message";color:gray;float:left;height:0}</style><div id=x contenteditable role=textbox aria-label="Message"></div>',
 'editable p, placeholder by CSS':'<style>#x p.e::before{content:"Write a message";color:gray;float:left;height:0;pointer-events:none}</style><div id=x contenteditable role=textbox aria-label="Message"><p class=e><br></p></div><script>x.oninput=()=>x.firstElementChild&&x.firstElementChild.classList.toggle("e",!x.innerText.trim())</script>',
 'editable aria-placeholder':'<div id=x contenteditable role=textbox aria-placeholder="Write a message"></div>','search in a label':'<label>Find people <input id=x type=search></label>','textarea, label for':'<label for=x>Your comment</label><textarea id=x></textarea>'}
HINT=lambda t:'<style>.x p.is-empty::before{content:attr(data-placeholder);color:gray;float:left;height:0;pointer-events:none}</style><div class=x id=x contenteditable role=textbox aria-label="Prompt"><p data-placeholder="'+t+'" class=is-empty><br class=ProseMirror-trailingBreak></p></div><script>x.oninput=()=>[...x.children].forEach(p=>p.classList.toggle("is-empty",!p.innerText.trim()))</script>'
for t in ('How can I help you today?','Write a message...','Reply to Claude','Nhập tin nhắn','Aa'): BOX['chat hint '+t]=HINT(t)
BOX['chat hint, small Arial']='<style>#x{font:11px Arial!important}</style>'+HINT('Write a message to all')
REAL={'Arial 11px':'<style>#x{font:11px Arial!important}</style><div id=x contenteditable role=textbox aria-label=M></div>','input Arial 13px':'<style>#x{font:13px Arial!important}</style><input id=x>','letter spacing':'<style>#x{letter-spacing:3px}</style><div id=x contenteditable></div>','italic Georgia':'<style>#x{font:italic 15px Georgia!important}</style><div id=x contenteditable></div>','large':'<style>#x{font:60px Arial!important}</style><div id=x contenteditable></div>','textarea Segoe':'<style>#x{font:14px "Segoe UI"!important}</style><textarea id=x></textarea>','narrow, wraps':'<style>#x{width:90px!important}</style><div id=x contenteditable></div>','centered':'<style>#x{text-align:center}</style><div id=x contenteditable></div>'}
def empty():
    def f(b):
        if MODE=='real':
            for n,h in REAL.items():
                open(os.path.join(HERE,'web','empty.html'),'w',encoding='utf8').write('<!doctype html><meta charset=utf-8><style>'+CSS+'</style><body>'+h)
                rd=lambda:b.p.evaluate("x.value===undefined?x.innerText:x.value")
                for k,m,w in [('tooi ddi','f ','tôi đì'),('raast khos ru','awr ','rất khó rửa'),('tooi hoc','j ','tôi học'),('nhaf cuuar tooi','j ','nhà cửua tội'),('khoong vie','ets ','không viết'),('anh ti','nh ','anh tinh')]:
                    if 'cuuar' in k: continue
                    def r():
                        b.p.goto('http://127.0.0.1:8000/empty.html'); time.sleep(.3); b.cal(); b.p.evaluate('x.focus()'); typ(k); time.sleep(.2); tap(END); time.sleep(.2); typ(m); return ' '.join(b.read(rd).split())
                    judge(k+', End, '+m,'real '+n,r,w)
            return
        for n,h in BOX.items():
            open(os.path.join(HERE,'web','empty.html'),'w',encoding='utf8').write('<!doctype html><meta charset=utf-8><style>'+CSS+'</style><body>'+h)
            rd=lambda:b.p.evaluate("x.value===undefined?x.innerText:x.value")
            def go(): b.p.goto('http://127.0.0.1:8000/empty.html'); time.sleep(.4); b.cal()
            def clk():
                r=b.p.evaluate("()=>{let r=x.getBoundingClientRect();return[r.left+12,r.top+18]}"); click(b.o[0]+r[0],b.o[1]+r[1])
            def r1(): go(); clk(); typ('max nguoonf ddi hocj '); return b.read(rd)
            judge('click, type','empty '+n,r1,'mã nguồn đi học')
            def r2(): go(); clk(); typ('hocj '); tap(65,CTRL); tap(BACK); time.sleep(.3); clk(); typ('quas '); typ('ddi '); return b.read(rd)
            judge('type, delete all, click, type','empty '+n,r2,'quá đi')
    batch(1,'empty',f)
PROBE=r"""Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$A=[Windows.Automation.AutomationElement]; $TU=[Windows.Automation.Text.TextUnit]::Character
$e=$A::FocusedElement; $c=$e.Current; "EL name=[$($c.Name)] class=[$($c.ClassName)] type=$($c.ControlType.ProgrammaticName) id=[$($c.AutomationId)] frame=$($c.FrameworkId)"
$p=$null; if($e.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern,[ref]$p)){"VALUE [$($p.Current.Value)] ro=$($p.Current.IsReadOnly)"}
$t=$null; if($e.TryGetCurrentPattern([Windows.Automation.TextPattern]::Pattern,[ref]$t)){ "DOC [$($t.DocumentRange.GetText(300))]"
 foreach($s in $t.GetSelection()){ $q=$s.Clone(); [void]$q.MoveEndpointByUnit('Start',$TU,-1); "LAST [$($q.GetText(9))] rect=$($q.GetBoundingRectangles() -join ' ; ')"; "SELRECT $($s.GetBoundingRectangles() -join ' ; ')"; "SEL [$($s.GetText(100))]"; $r=$s.Clone(); [void]$r.MoveEndpointByUnit('Start',$TU,-64); "BEFORE [$($r.GetText(100))]"; $r=$s.Clone(); [void]$r.MoveEndpointByUnit('End',$TU,16); "AFTER [$($r.GetText(100))]"; "INDOC start=$($s.CompareEndpoints('Start',$t.DocumentRange,'Start')) end=$($s.CompareEndpoints('End',$t.DocumentRange,'End'))" } } else {"NO TEXT PATTERN"}
"""
def probe(n):
    f=os.path.join(HERE,'probe.ps1'); open(f,'w',encoding='utf-8-sig').write("[Console]::OutputEncoding=[Text.Encoding]::UTF8\n"+PROBE)
    r=S.run(['powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',f],stdout=S.PIPE,stderr=S.STDOUT,creationflags=0x08000000).stdout.decode('utf8','replace')
    for l in r.splitlines(): print('PROBE',n,'|',l,flush=True)

DUMP=dict(BOX); DUMP['tiptap']='<style>.x p.is-empty:first-child::before{content:attr(data-placeholder);color:gray;float:left;height:0;pointer-events:none}</style><div class=x id=x contenteditable role=textbox aria-label="Prompt"><p data-placeholder="How can I help you today?" class=is-empty><br class=ProseMirror-trailingBreak></p></div><script>x.oninput=()=>x.firstElementChild&&x.firstElementChild.classList.toggle("is-empty",!x.innerText.trim())</script>'
DUMP['real text, click at the start']='<div id=x contenteditable role=textbox aria-label="Message">Write a message</div>'
DUMP['real, end']='<div id=x contenteditable role=textbox aria-label="Message">Write a message</div>'; DUMP['real, two lines']='<div id=x contenteditable role=textbox aria-label="Message"><p>Write a message</p><p>second line ru</p></div>'; DUMP['real, wrapped']='<div id=x contenteditable role=textbox style="width:300px!important">Write a message that is long enough to wrap a few times ru</div>'; DUMP['real input, scrolled']='<input id=x value="Write a message that is long enough to scroll and more and more words until the end of the box ru">'; DUMP['real textarea']='<textarea id=x>first line\nsecond ru</textarea>'
DUMP['label over the box']='<div style="position:relative"><div style="position:absolute;pointer-events:none;color:gray">Write a message</div><div id=x contenteditable role=textbox aria-label="Message"><p><br></p></div></div>'
class GTI(C.Structure): _fields_=[('n',W.DWORD),('f',W.DWORD),('a',W.HWND),('focus',W.HWND),('c',W.HWND),('m',W.HWND),('s',W.HWND),('caret',W.HWND),('r',W.RECT)]
class VAR(C.Structure): _fields_=[('vt',C.c_ushort),('p',C.c_ushort*3),('v',C.c_longlong),('w',C.c_longlong)]
def caret(n):
    g=GTI(); g.n=C.sizeof(g); u.GetGUIThreadInfo(u.GetWindowThreadProcessId(C.c_void_p(u.GetForegroundWindow()),None),C.byref(g)); q=W.POINT(g.r.left,g.r.top); u.ClientToScreen(W.HWND(g.caret),C.byref(q)); print('PROBE',n,'| GUI caret',g.caret,q.x,q.y,g.r.bottom-g.r.top)
    o=C.WinDLL('oleacc'); C.WinDLL('ole32').CoInitialize(None); iid=(C.c_ubyte*16)(*bytes.fromhex('e0366161833ccf11810c00aa00389b71'))
    for name,h in (('focus',g.focus),('front',u.GetForegroundWindow())):
        a=C.c_void_p(); r=o.AccessibleObjectFromWindow(W.HWND(h),C.c_uint32(0xFFFFFFF8),iid,C.byref(a)); 
        if r==0 and a: 
            vt=C.cast(C.cast(a,C.POINTER(C.c_void_p))[0],C.POINTER(C.c_void_p)); f=C.WINFUNCTYPE(C.c_long,C.c_void_p,C.POINTER(C.c_long),C.POINTER(C.c_long),C.POINTER(C.c_long),C.POINTER(C.c_long),VAR)(vt[22]); x=[C.c_long() for _ in range(4)]; t=time.perf_counter(); r=f(a,*[C.byref(i) for i in x],VAR(3)); print('PROBE',n,'| MSAA caret',name,hex(r&0xffffffff),[i.value for i in x],'%.1f ms'%((time.perf_counter()-t)*1000))
        else: print('PROBE',n,'| MSAA none',name,hex(r&0xffffffff))
def dump():
    def f(b):
        for n,h in DUMP.items():
            if not ('editable' in n or n in ('tiptap','label over the box','input label and placeholder') or n.startswith('real')): continue
            open(os.path.join(HERE,'web','empty.html'),'w',encoding='utf8').write('<!doctype html><meta charset=utf-8><style>'+CSS+'</style><body>'+h)
            b.p.goto('http://127.0.0.1:8000/empty.html'); time.sleep(.4); b.cal(); r=b.p.evaluate("()=>{let r=x.getBoundingClientRect();return[r.left+3,r.top+14]}"); click(b.o[0]+r[0],b.o[1]+r[1]); time.sleep(.5); n.startswith('real') and 'start' not in n and (tap(END,CTRL),time.sleep(.5)); caret(n+' / empty'); probe(n+' / empty'); typ('xin '); time.sleep(.5); caret(n+' / typed'); probe(n+' / typed')
            print('GOT',n,repr(b.p.evaluate("x.value===undefined?x.innerText:x.value")),flush=True)
    batch(1,'dump',f)
def first():
    log=os.path.join(os.environ['TEMP'],'vilex-first.txt')
    for n in range(10):
        if os.path.exists(log): os.remove(log)
        def f(b):
            b.kind(KINDS[n%5])
            def one_():
                b.ready(); b.clear(); time.sleep(.1); steps(b,E[0][1]); return ' '.join(b.read().split())
            for i in range(3): g=one_(); R['ok' if g=='rửa' else 'wrong']+=1; print('FIRST',n,i,KINDS[n%5],repr(g),flush=True); open(log,'a').write('---- case %d done\n'%i)
        batch(n+1,'first',f)
        print('\n'.join('LOG '+l for l in open(log,encoding='utf8').read().splitlines()) if os.path.exists(log) else 'no log',flush=True)
def hintfirst():
    # an empty chat box is the first thing asked after the browser starts
    for n in range(8):
        def f(b):
            t=['Write a message...','How can I help you today?'][n%2]
            open(os.path.join(HERE,'web','empty.html'),'w',encoding='utf8').write('<!doctype html><meta charset=utf-8><style>'+CSS+'</style><body>'+HINT(t))
            for i in range(2):
                b.p.goto('http://127.0.0.1:8000/empty.html'); time.sleep(.5); b.cal(); r=b.p.evaluate("()=>{let r=x.getBoundingClientRect();return[r.left+12,r.top+18]}"); click(b.o[0]+r[0],b.o[1]+r[1]); typ('quas ddi '); g=norm(b.read(lambda:b.p.evaluate("x.innerText"))); R['ok' if g=='quá đi' else 'wrong']+=1; print('HINT',n,i,repr(g),flush=True)
        batch(n+1,'hint first',f)
{'first':first,'hintfirst':hintfirst,'edit':edit,'form':form,'empty':empty,'real':empty,'dump':dump}.get(MODE,words)()
print('TOTAL',B,MODE,R,flush=True)
