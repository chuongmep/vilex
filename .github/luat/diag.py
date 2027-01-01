import re,sys,os,ctypes as C,glob
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'run.py'),encoding='utf8').read(); src=src[:src.rindex('\nmain()')]; exec(compile(src,'run.py','exec'))
from playwright.sync_api import sync_playwright
U32=C.WinDLL('user32'); U32.FindWindowExW.restype=C.c_void_p; U32.FindWindowExW.argtypes=[C.c_void_p,C.c_void_p,C.c_wchar_p,C.c_wchar_p]
def look(t):
    h=None; n=[]
    while True:
        h=U32.FindWindowExW(C.c_void_p(-3),h,'VilexTsf1',None)
        if not h: break
        p=C.c_ulong(); th=U32.GetWindowThreadProcessId(C.c_void_p(h),C.byref(p)); n.append((p.value,th))
    f=U32.GetForegroundWindow(); p=C.c_ulong(); th=U32.GetWindowThreadProcessId(f,C.byref(p))
    print('DIAG',t,'windows',n,'front',p.value,th); print('DIAG',quiet('tasklist /m vilex-tsf.dll').replace('\r','').strip())
def act(t):
    d=C.WinDLL(glob.glob(r'C:\Program Files\Vilex\*\vilex-tsf.dll')[0]); d.VilexActivate.restype=C.c_long; print('DIAG',t,'activate',hex(d.VilexActivate(1)&0xffffffff))
def go(p,b,t):
    b.ready(); b.clear(); typ('tieng viet'); nap(500); b.at(5); typ('s'); nap(600); print('DIAG',t,repr(b.text()))
with sync_playwright() as pw:
    vilex(); quiet('taskkill /f /im vilex.exe'); D=os.path.join(os.environ['APPDATA'],'vilex','chan-doan.txt'); open(D,'w').close(); S.Popen([VX,'--an']); time.sleep(2.5); look('start'); print('DIAG',open(D).read()); b=Code(pw); b.kind(0); nap(500); look('code'); go(b.p,b,'first'); look('typed')
    act('python'); nap(1500); look('after act'); b.kind(0); go(b.p,b,'second'); look('end'); print('DIAG',open(D).read())
    os._exit(0)
