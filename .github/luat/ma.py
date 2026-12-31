# writing code in VS Code: brackets, suggestions, terminal, find box, two cursors, switch key. usage: code.py x 0 1
import re,sys,runpy,os
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'run.py'),encoding='utf8').read(); src=src[:src.rindex('\nmain()')]; exec(compile(src,'run.py','exec'))
import uiautomation as A
SH.update({'@':'2','$':'4','>':'.'}); os.environ['GAP']=(os.environ.get('PKG','')+'_18').split('_')[1]
from playwright.sync_api import sync_playwright
T=os.path.join(TMP,'term.txt')
def ui():
    try: return A.GetFocusedControl().ClassName
    except Exception as e: return repr(e)[:60]
def slow(s,g=110):
    for c in s: typ(c); nap(g)
G="[...document.querySelectorAll('.part.editor .view-lines .view-line')].sort((a,b)=>parseFloat(a.style.top)-parseFloat(b.style.top)).map(e=>e.textContent).join('\\n')"
C=[ # name, steps: text, ('k',key,mods..), ('w',ms), ('s',slow text)
('ngoac',['foo(']),('ngoac cham',[('s','foo(')]),('ngoac chu',['foo("xin chaof ban']),('ngoac roi go',['foo(ddi']),('dong ngoac',['foo(a)']),('dong ngoac cham',[('s','foo(a)')]),('mang',['[1,2']),('khoi',['if (a) {',('k','\n'),'b']),
('nhay don',["let x = 'xin chaof"]),('nhay don cham',[('s',"let x = 'xin")]),('ghi chu',['// tieengs vieetj, ddepj.']),('ham co dau',['hafm.map(x']),('dia chi',['tooi@gmail.com ']),('duong dan',['src/cos/quas.ts ']),
('goi y enter',['cons',('w',1500),('k','\n')]),('goi y cham enter',[('s','cons'),('w',900),('k','\n')]),('goi y document',['docum',('w',1500),('k','\n')]),('goi y document cham',[('s','docum'),('w',900),('k','\n')]),('hai tu khac nhau',['mot',('k','\n'),'hais',('w',400),('k','Up','ctrl','alt'),('w',300),'x',('w',400)]),('hai tu khac nhau 2',['tieng',('k','\n'),'foo bar',('w',400),('k','Up','ctrl','alt'),('w',300),('k','End'),'z',('w',400),'t']),('cuoi ngoac',['f((a))']),('mau',['`${ddi']),('mang ham',['tooi.phaan(1).ddi ']),('goi y tab',['consol',('w',1500),('k','\t')]),('goi y sau cham',['console.',('w',1500),'lo',('w',1200),('k','\n')]),('goi y nhanh',['console.lo',('w',1500),('k','\n')]),('goi y ngoac',['console.lo',('w',1500),'(1']),('goi y mui ten',['console.',('w',1500),('k','Down'),('k','\n')]),
('boc nhay',['quas',('w',300),('k','Home','shift'),'"']),('boc ngoac',['quas',('w',300),('k','Home','shift'),'(']),('hai con tro',['a',('k','\n'),'b',('w',300),('k','Up','ctrl','alt'),('w',300),'phaan']),('hai con tro chuot',['tieng',('k','\n'),'bar',('w',400),('k','Up','ctrl','alt'),('w',300),('k','esc'),('w',200),'phaan ']),('doi roi cham',['hoaf.',('w',300),'x']),('nhieu dau',['a.b.c(d[0]).ee("ddi")']),('mui ten',['x => vaf ']),('hai con tro 2',['a',('k','\n'),'b',('w',300),('k','Up','ctrl','alt'),('w',300),('s','phaan')]),
('doi tu',['quas',('k','shift'),('w',300)]),('doi tu sau cach',['quas ',('k','shift'),('w',300)]),('doi tu cham',['quas',('w',500),('k','shift'),('w',300)]),('doi hai lan',['quas',('w',300),('k','shift'),('w',400),('k','shift'),('w',300)]),
('tieng anh',[('x','toggle'),'vaf quas',('x','toggle')]),('viet lai',['vaf ']),('hoan tac',['mootj hai ba',('w',400),('k','z','ctrl'),('w',300)]),('xoa',['quas<<<ef ']),('xoa cham',[('s','quas<<<ef ')]),('xoa tu',['mootj hai',('k','\b','ctrl'),'ba']),
('sua tu cu',['tieng viet',('w',400),('k','Home'),('k','Right'),('k','Right'),('k','Right'),('k','Right'),('k','Right'),'s ']),('quay lai',['phan ',('w',400),('k','Left'),'a ']),('hai dong',['tooi',('k','\n'),'laf',('k','\n'),'ai']),('go nhanh',['anh aays laf nguwowif Vieejt, ddang hocj laapj trinhf. ']),
]
def do(st):
    for x in st:
        if isinstance(x,str): typ(x)
        elif x[0]=='s': slow(x[1])
        elif x[0]=='w': nap(x[1])
        elif x[0]=='x': tap('ctrl','shift') if 0 else (ev('ctrl',1),nap(30),ev('shift',1),nap(30),ev('shift',0),nap(30),ev('ctrl',0),nap(500))
        elif x[0]=='k': tap(x[1],*x[2:],hold=30,after=90)
with sync_playwright() as pw:
    vilex(); quiet('taskkill /f /im vilex.exe'); D=os.path.join(os.environ['APPDATA'],'vilex','chan-doan.txt'); open(D,'w').close(); S.Popen([VX,'--an']); time.sleep(2.5); b=Code(pw); p=b.p; b.kind(0)
    # a JavaScript file, so that there are brackets and suggestions
    tap('k','ctrl'); tap('m'); nap(900); typ('javascript'); nap(900); tap('\n'); nap(2500); shot(); b.kind(0); print('UI',ui(),hex(u.GetKeyboardLayout(0)&0xffffffff))
    for n,st in C:
        try:
            b.ready(); b.clear(); nap(150); do(st); nap(500); g=p.evaluate(G); print('CODE',json.dumps([n,g.replace('\xa0',' ')],ensure_ascii=False)); tap('esc'); tap('esc'); 0
        except Exception as e: print('ERR',n,repr(e)[:200])
    b.clear(); tap('f','ctrl'); nap(900); print('UI find',ui()); typ('tieengs vieetj '); nap(600); print('CODE',json.dumps(['o tim',p.evaluate("(document.activeElement.value||document.activeElement.textContent||'')")],ensure_ascii=False)); shot(); tap('esc'); nap(300)
    tap('p','ctrl','shift'); nap(900); print('UI lenh',ui()); typ('tieengs vieetj '); nap(600); print('CODE',json.dumps(['bang lenh',p.evaluate("(document.activeElement.value||'')")],ensure_ascii=False)); tap('esc'); nap(300)
    ev('ctrl',1); nap(20); ev('`',1); nap(20); ev('`',0); ev('ctrl',0); nap(9000); print('UI terminal',ui()); shot()
    for i,(n,t,w) in enumerate([('nhanh','tieengs vieetj quas',0),('cham','tieengs vieetj quas',1)]):
        f=os.path.join(TMP,f't{i}.txt'); typ("echo '"); (slow(t,150) if w else typ(t)); nap(400); typ(f"' > $env:TEMP/t{i}.txt"); nap(300); shot() if i==0 else 0; tap('\n'); nap(2500); g=open(f,'rb').read() if os.path.exists(f) else b''; print('CODE',json.dumps(['dong lenh '+n,g.decode('utf-16' if g[:2]==b'\xff\xfe' else 'utf-8-sig','replace').strip()],ensure_ascii=False))
    shot(); os.path.exists(os.path.join(TMP,'t0.txt')); typ('cafs '); tap('1','ctrl'); nap(30); typ('vieetj quas '); nap(600); print('CODE',json.dumps(['ve o soan ngay',p.evaluate(G)],ensure_ascii=False)); print('UI cuoi',ui())
    print('DIAG','service',open(D).read().count('service types')); print('vilex',alive()); os._exit(0)
