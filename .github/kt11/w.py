import ctypes as C,ctypes.wintypes as W,time,subprocess as S,os,io,base64,pyperclip
from PIL import ImageGrab
u=C.windll.user32; u.SetProcessDPIAware(); u.GetForegroundWindow.restype=C.c_void_p
VX=os.path.abspath('desktop/target/release/vilex.exe'); T=os.environ['RUNNER_TEMP']; conf=os.environ['APPDATA']+r'\vilex'
def ev(vk,up=0): u.keybd_event(vk,u.MapVirtualKeyW(vk,0),2*up,0); time.sleep(.015)
def combo(*k):
    for v in k: ev(v)
    for v in k[::-1]: ev(v,1)
    time.sleep(.3)
def keys(s):
    for c in s:
        if c=='^': time.sleep(.35); ev(0xA0); time.sleep(.05); ev(0xA0,1); time.sleep(.3); continue
        r=u.VkKeyScanW(ord(c)); sh=r>>8&1; ev(0xA0) if sh else 0; ev(r&255); ev(r&255,1); ev(0xA0,1) if sh else 0; time.sleep(.05)
CT,SH,AL,Z=0xA2,0xA0,0xA4,0x5A
def grab(): pyperclip.copy(''); combo(CT,0x41); combo(CT,0x43); time.sleep(.2); return pyperclip.paste()
def clear(): combo(CT,0x41); combo(8)
def rep(n,g,w): print('OK   ' if g.rstrip()==w.rstrip() else 'WRONG',n,repr(g),'' if g.rstrip()==w.rstrip() else 'want '+repr(w),flush=True)
def shot(n,h=None):
    r=W.RECT(); box=None
    if h: u.GetWindowRect(C.c_void_p(h),C.byref(r)); box=(r.left,r.top,r.right,r.bottom)
    b=io.BytesIO(); ImageGrab.grab(box).save(b,'PNG'); print('SHOT',n,base64.b64encode(b.getvalue()).decode(),flush=True)
def click(h,x,y):
    r=W.RECT(); u.GetWindowRect(C.c_void_p(h),C.byref(r)); u.SetCursorPos(r.left+x,r.top+y); time.sleep(.1); u.mouse_event(2,0,0,0,0); u.mouse_event(4,0,0,0,0); time.sleep(.7)
def title():
    b=C.create_unicode_buffer(99); h=u.GetForegroundWindow(); u.GetWindowTextW(C.c_void_p(h),b,99); return b.value
def files():
    for f in ['go-tat.txt','cai-dat.txt']:
        p=os.path.join(conf,f); print(f,repr(open(p,encoding='utf8').read()) if os.path.exists(p) else None)
S.Popen([VX,'--an']); time.sleep(4); S.Popen([VX,'--cai-dat']); time.sleep(9)
r=W.RECT()
for _ in range(60):  # the start picture is smaller: wait for the real window
    h=u.GetForegroundWindow(); u.GetWindowRect(C.c_void_p(h),C.byref(r))
    if title()=='Vilex' and r.right-r.left>=450: break
    time.sleep(1)
time.sleep(3); print('window',title(),r.right-r.left,r.bottom-r.top)
click(h,150,355); time.sleep(5); shot('win-mo',h); click(h,121,142); shot('win-the',h); click(h,70,190); keys('vn\tVieetj Nam\n'); time.sleep(.6); keys('ko\tkhoong\n'); time.sleep(.6); keys('mail\tchuong@example.com\n'); time.sleep(.8); keys('vn\tViet Nam!\n'); time.sleep(.6); keys('vn\tVieetj Nam\n'); time.sleep(1); shot('win-gotat',h); files()
click(h,49,142); click(h,417,361); time.sleep(.5); shot('win-nhan',h); combo(CT,0x43); time.sleep(.6); shot('win-tuchoi',h); combo(AL,Z); time.sleep(1); shot('win-phim',h); files(); u.PostMessageW(C.c_void_p(h),0x10,0,0); time.sleep(1)
q=os.path.join(conf,'go-tat.txt')
if not os.path.exists(q) or 'vn' not in open(q,encoding='utf8').read(): print('FALLBACK list'); open(q,'w',encoding='utf8',newline='\n').write('vn\tViệt Nam\nko\tkhông\nmail\tchuong@example.com\n')
c=open(conf+r'\cai-dat.txt',encoding='utf8').read(); open(conf+r'\cai-dat.txt','w',encoding='utf8',newline='\n').write(c.replace('tam-dung=1','tam-dung=0')); time.sleep(1)
p=os.path.join(T,'f.ps1'); open(p,'w',encoding='utf-8-sig').write('Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="Thu go";$f.Width=560;$f.Height=220;$t=New-Object Windows.Forms.TextBox;$t.Multiline=$true;$t.Font=New-Object Drawing.Font("Segoe UI",14);$t.Dock="Fill";$t.Add_KeyDown({if($_.Control -and $_.KeyCode -eq "A"){$t.SelectAll();$_.SuppressKeyPress=$true}});$m=New-Object Windows.Forms.MenuStrip;[void]$m.Items.Add("&Kfile");$i=New-Object Windows.Forms.ToolStripMenuItem("&Tep");[void]$i.DropDownItems.Add("&Mo");[void]$m.Items.Add($i);$f.Controls.Add($t);$f.Controls.Add($m);$f.MainMenuStrip=$m;$f.Add_Shown({$f.Activate();$t.Focus()});[void]$f.ShowDialog()')
S.Popen(['powershell','-NoProfile','-STA','-ExecutionPolicy','Bypass','-File',p],creationflags=0x08000000)
for _ in range(40):
    time.sleep(.5); h=u.FindWindowW(None,'Thu go')
    if h: break
time.sleep(1); u.SetForegroundWindow(h); click(h,200,120); print('front',title())
for k,w in [('vn ','Việt Nam '),('tooi ko bieets vn. ','tôi không biết Việt Nam. '),('Ko ddi ','Không đi '),('ko ^dc ','ko dc '),('(vn) mail ','(Việt Nam) chuong@example.com ')]: clear(); keys(k); rep('WinForms '+k,grab(),w)
clear(); keys('tooi '); combo(AL,Z); keys('ko tooi '); combo(CT,SH); keys('ko '); ev(AL); [(ev(Z),time.sleep(.03)) for _ in range(20)]; ev(Z,1); ev(AL,1); time.sleep(.4); keys('ko '); shot('win-form',h); rep('WinForms alt+z',grab(),'tôi ko tooi ko không ')
