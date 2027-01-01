# Real key and mouse events of the operating system, so that they pass through Vilex
import ctypes as C,os,sys,time,subprocess as S
WIN=os.name=='nt'; MAC=sys.platform=='darwin'; HERE=os.path.dirname(os.path.abspath(__file__))
SH={'?':'/','!':'1',':':';','"':"'",'(':'9',')':'0','_':'-','#':'3','*':'8','{':'[','}':']'}
CMD='cmd' if MAC else 'ctrl'
if WIN:
    u=C.WinDLL('user32'); u.SetProcessDPIAware(); u.SystemParametersInfoW(0x2001,0,C.c_void_p(0),2); u.keybd_event.argtypes=[C.c_ubyte,C.c_ubyte,C.c_uint,C.c_size_t]
    VK={'\b':8,'\t':9,'\n':13,'esc':27,'End':35,'Home':36,'Left':37,'Right':39,'Up':38,'Down':40,'shift':0xA0,'ctrl':0xA2,'alt':0xA4,' ':32}; EXT={35,36,37,38,39,40}
    def ev(k,down):
        v=VK.get(k) or u.VkKeyScanW(ord(k))&255; u.keybd_event(v,u.MapVirtualKeyW(v,0)&255,(0 if down else 2)|(1 if v in EXT else 0),0)
    def move(x,y): u.SetCursorPos(int(x),int(y))
    def button(d): u.mouse_event(2 if d else 4,0,0,0,0)
elif MAC:
    P=S.Popen(['sudo',HERE+'/inj'],stdin=S.PIPE,text=True,bufsize=1)
    VK={'\b':51,'\t':48,'\n':36,'esc':53,'End':-124,'Home':-123,'Left':123,'Right':124,'Up':126,'Down':125,'shift':56,'cmd':55,'ctrl':59,'alt':58,' ':49,**{c:int(n) for c,n in zip("asdfhgzxcvbqwertyuiopljk nm1234567890=;.,/-][\\`'",'0 1 2 3 4 5 6 7 8 9 11 12 13 14 15 17 16 32 34 31 35 37 38 40 49 45 46 18 19 20 21 23 22 26 28 25 29 24 41 47 43 44 27 30 33 42 50 39'.split())}}
    M=set()
    def ev(k,down):
        c=VK[k]
        if k in('shift','cmd','ctrl','alt'): (M.add if down else M.discard)(k)
        f=''.join(m[0] if m!='cmd' else 'm' for m in M)
        if c<0: c=-c; f+='m'
        P.stdin.write(f"k {c} {int(down)} {f or '-'} {int(k in('shift','cmd','ctrl','alt'))}\n")
    def move(x,y): global XY; XY=(x,y); P.stdin.write(f'm {x} {y}\n')
    def button(d): P.stdin.write(f'b {XY[0]} {XY[1]} {int(d)}\n')
else:
    X=C.CDLL('libX11.so.6'); T=C.CDLL('libXtst.so.6'); X.XOpenDisplay.restype=C.c_void_p; D=X.XOpenDisplay(None); X.XStringToKeysym.restype=C.c_ulong; X.XKeysymToKeycode.argtypes=[C.c_void_p,C.c_ulong]; X.XFlush.argtypes=[C.c_void_p]; T.XTestFakeKeyEvent.argtypes=[C.c_void_p,C.c_uint,C.c_int,C.c_ulong]; T.XTestFakeMotionEvent.argtypes=[C.c_void_p,C.c_int,C.c_int,C.c_int,C.c_ulong]; T.XTestFakeButtonEvent.argtypes=[C.c_void_p,C.c_uint,C.c_int,C.c_ulong]
    N={'\b':'BackSpace','\t':'Tab','\n':'Return','esc':'Escape','shift':'Shift_L','ctrl':'Control_L','alt':'Alt_L',' ':'space','.':'period',',':'comma','/':'slash',"'":'apostrophe',';':'semicolon','-':'minus','[':'bracketleft',']':'bracketright'}; K={}
    def ev(k,down):
        if k not in K: K[k]=X.XKeysymToKeycode(D,X.XStringToKeysym(N.get(k,k).encode()))
        T.XTestFakeKeyEvent(D,K[k],int(down),0); X.XFlush(D)
    def move(x,y): T.XTestFakeMotionEvent(D,-1,int(x),int(y),0); X.XFlush(D)
    def button(d): T.XTestFakeButtonEvent(D,1,int(d),0); X.XFlush(D)
def nap(ms):
    t=time.perf_counter()+ms/1000
    if ms>3: time.sleep((ms-2)/1000)
    while time.perf_counter()<t: pass
def low(c): return '\b' if c=='<' else SH.get(c) or c.lower(), c in SH or c.isupper()
def tap(k,*mods,hold=8,after=60):
    for m in mods: ev(m,1); nap(15)
    ev(k,1); nap(hold); ev(k,0)
    for m in mods[::-1]: nap(15); ev(m,0)
    nap(after)
TONE=set('sfrxjaeowd123456789')
def typ(s,mode='steady'):
    """steady: one key after another. roll: a key goes down before the one before it is up. burst: as fast as the system takes them.
    late: the letter before a mark key stays down for 140 ms, also while the mark is pressed"""
    hold,gap={'steady':(8,10),'roll':(0,0),'burst':(1,2),'late':(0,0)}[mode]; gap=int(os.environ.get('GAP') or gap); prev=None
    for i,c in enumerate(s):
        k,sh=low(c)
        if mode in('roll','late'):
            if prev==k or sh:
                if prev: ev(prev,0); prev=None; nap(8)
            if sh: ev('shift',1); nap(8)
            ev(k,1)
            if prev: nap(16); ev(prev,0); prev=None
            if sh: nap(12); ev(k,0); nap(4); ev('shift',0); nap(8)
            else: prev=k; nap(140 if mode=='late' and k not in' \b\n' and i+1<len(s) and s[i+1].lower() in TONE and i>1 and s[i-1]!=' ' else 14)
        else:
            if sh: ev('shift',1); nap(max(hold,3))
            ev(k,1); nap(hold); ev(k,0)
            if sh: nap(3); ev('shift',0)
            nap(gap)
    if prev: nap(10); ev(prev,0)
def click(x,y,n=1):
    move(x,y); nap(40)
    for _ in range(n): button(1); nap(25); button(0); nap(40)
    nap(90)
