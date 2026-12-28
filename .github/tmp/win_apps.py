PF=os.environ['ProgramFiles']; PF86=os.environ['ProgramFiles(x86)']
def run_native(app,cmd,wait=1,read=None,clean=None,middle=True,pre=None,run=None):
    old=windows(); (run or pop)(cmd); h=front(old,40); time.sleep(wait)
    if pre: pre()
    tests(app,read or grab,clean or wipe,middle); close(h); return h
def ps(name,body):
    p=os.path.join(TMP,name+'.ps1'); open(p,'w',encoding='utf-8-sig').write(body); return ['powershell','-NoProfile','-STA','-ExecutionPolicy','Bypass','-File',p]
def txt(n):
    p=os.path.join(TMP,n); open(p,'w').close(); return p
def newcon(cmd):
    # a real console window of its own, in the classic console
    S.run('reg add "HKCU\\Console\\%%Startup" /f /v DelegationConsole /d {B23D10C0-E52E-411E-9D5B-C09FDF709C7D} & reg add "HKCU\\Console\\%%Startup" /f /v DelegationTerminal /d {B23D10C0-E52E-411E-9D5B-C09FDF709C7D}',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL)
    return S.Popen(cmd,creationflags=0x10)
def term(app,cmd,wait=2):
    f=os.path.join(TMP,app.split()[0]+'-term.txt')
    if os.path.exists(f): os.remove(f)
    def r(): keys('\n'); time.sleep(.7); return open(f,encoding='utf8').read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
    run_native(app,cmd(f),wait,r,lambda:None,False,run=newcon if 'conhost' in app else None)
LINE=RAW
def q(l): return ' '.join('"'+x+'"' for x in l)
def notepad(): run_native('Notepad',['notepad',txt('n.txt')])
def winforms(): run_native('WinForms TextBox',ps('wf','Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="wf";$t=New-Object Windows.Forms.TextBox;$t.Multiline=$true;$t.ShortcutsEnabled=$true;$t.Dock="Fill";$t.Add_KeyDown({if($_.Control -and $_.KeyCode -eq "A"){$t.SelectAll();$_.SuppressKeyPress=$true}});$f.Controls.Add($t);[void]$f.ShowDialog()'))
def richedit(): run_native('RichEdit (WinForms)',ps('rt','Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="rt";$t=New-Object Windows.Forms.RichTextBox;$t.Dock="Fill";$f.Controls.Add($t);[void]$f.ShowDialog()'))
def wpf(): run_native('WPF TextBox',ps('wpf','Add-Type -AssemblyName PresentationFramework;$w=New-Object Windows.Window;$w.Title="wpf";$w.Width=600;$w.Height=300;$t=New-Object Windows.Controls.TextBox;$t.AcceptsReturn=$true;$w.Content=$t;$w.Add_ContentRendered({$t.Focus()});[void]$w.ShowDialog()'))
def suggest():
    # a box that completes as you type, like the address box of many programs
    old=windows(); pop(ps('ac','Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="ac";$t=New-Object Windows.Forms.TextBox;$t.Dock="Top";$t.AutoCompleteMode="Append";$t.AutoCompleteSource="CustomSource";[void]$t.AutoCompleteCustomSource.AddRange(@("cong ty","phaam","quang","suw dung","cos mat"));$t.Add_KeyDown({if($_.Control -and $_.KeyCode -eq "A"){$t.SelectAll();$_.SuppressKeyPress=$true}});$f.Controls.Add($t);[void]$f.ShowDialog()')); h=front(old)
    for w in ['cos ','phaamr ','quas ','suwar ']: keys(w); time.sleep(.3); rep('Box with inline completion',w.strip(),grab(),want(w)); wipe()
    close(h)
def swing():
    p=os.path.join(TMP,'Sw.java'); open(p,'w').write('import javax.swing.*;public class Sw{public static void main(String[] a){SwingUtilities.invokeLater(()->{JFrame f=new JFrame("swing");f.add(new JScrollPane(new JTextArea(10,60)));f.pack();f.setDefaultCloseOperation(3);f.setVisible(true);});}}'); run_native('Java Swing',['java',p],2)
def conhost(): term('conhost (cmd)',lambda f:LINE+[f])
def wt(): term('Windows Terminal',lambda f:'wt.exe -w new '+q(LINE+[f]),4)
def mintty(): term('mintty (Git Bash)',lambda f:[PF+r'\Git\usr\bin\mintty.exe','-o','Locale=C','-o','Charset=UTF-8',PF+r'\Git\usr\bin\sh.exe','-c',"exec /usr/bin/cat > '"+f.replace('\\','/')+"'"],2)
def psread():
    env_=1
    f=os.path.join(TMP,'psr.txt')
    def r(): keys('\n'); time.sleep(.8); return open(f,encoding='utf-8-sig').read().rstrip('\r\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
    b='Import-Module PSReadLine;while($true){$l=[Microsoft.PowerShell.PSConsoleReadLine]::ReadLine($Host.Runspace,$ExecutionContext);[IO.File]::AppendAllText("'+f+'",$l+"`n")}'
    run_native('PowerShell (PSReadLine)',ps('psr',b),3,r,lambda:None,False,run=newcon)
def code(): run_native('VS Code',[os.path.join(PF,'Microsoft VS Code','Code.exe'),'--skip-welcome','--disable-workspace-trust','--user-data-dir',os.path.join(TMP,'vsc'),txt('v.txt')],10)
def npp(): run_native('Notepad++',[os.path.join(PF,'Notepad++','notepad++.exe'),'-nosession','-multiInst',txt('np.txt')],2)
SO=os.path.join(PF,'LibreOffice','program','soffice.exe')
def writer(): run_native('LibreOffice Writer',[SO,'--norestore','--nologo','--writer'],12)
def calc():
    old=windows(); pop([SO,'--norestore','--nologo','--calc']); h=front(old,40); time.sleep(12)
    keys('phaamr chaats\ncos theer\nsuwar chuwax\n'); keys('phaamr \ncos \nsuwar \n'); time.sleep(.5); rep('LibreOffice Calc','six cells with completion',grab().replace('\t','').replace('\r',''),'phẩm chất\ncó thể\nsửa chữa\nphẩm \ncó \nsửa '); S.run('taskkill /f /im soffice.bin',shell=True,stdout=S.DEVNULL)
def run_box():
    for w in ['cos ','phaamr ','notepad ']:
        old=windows(); one(0x5B,0); key('r'); one(0x5B,1); time.sleep(1.5); wipe(); keys(w); time.sleep(.3); rep('Run box (Win+R)',w.strip(),grab(),want(w)); keys('!'); time.sleep(.5)
def br(name,path,args,exe,wait=6):
    if 'ARM' in (os.environ.get('PROCESSOR_ARCHITECTURE','')+os.environ.get('PROCESSOR_ARCHITEW6432','')+os.environ.get('RUNNER_ARCH','')): wait+=30
    st={}
    def o(url): st['old']=windows(); pop([path]+args+[url]); time.sleep(wait)
    def ready(): st['h']=front(st['old'],30)
    browser(name,o,ready); S.run('taskkill /f /im '+exe,shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL); time.sleep(1)
CH=lambda p:['--user-data-dir='+os.path.join(TMP,p),'--no-first-run','--no-default-browser-check']
def chrome(): br('Chrome',PF+r'\Google\Chrome\Application\chrome.exe',CH('cr'),'chrome.exe')
def edge(): br('Edge',PF86+r'\Microsoft\Edge\Application\msedge.exe',CH('ed'),'msedge.exe')
def brave(): br('Brave',PF+r'\BraveSoftware\Brave-Browser\Application\brave.exe',CH('br'),'brave.exe')
def firefox():
    p=os.path.join(TMP,'ff'); os.makedirs(p,exist_ok=True); open(p+'/user.js','w').write(''.join(f'user_pref("{a}",{b});\n' for a,b in [("browser.aboutwelcome.enabled","false"),("datareporting.policy.dataSubmissionEnabled","false"),("browser.shell.checkDefaultBrowser","false"),("browser.startup.homepage_override.mstone",'"ignore"'),("termsofuse.bypassNotification","true")]))
    d=PF+r'\Mozilla Firefox\distribution'; os.makedirs(d,exist_ok=True); open(d+r'\policies.json','w').write('{"policies":{"DisableAppUpdate":true}}')
    br('Firefox',PF+r'\Mozilla Firefox\firefox.exe',['--profile',p],'firefox.exe',8)
def firefoxup():
    # what the updater of Firefox does while Firefox is open
    import threading; d=PF+r'\Mozilla Firefox'; os.makedirs(d+r'\distribution',exist_ok=True); open(d+r'\distribution\policies.json','w').write('{"policies":{"DisableAppUpdate":true}}')
    def up():
        time.sleep(5); os.makedirs(d+r'\tobedeleted',exist_ok=True); t=d+r'\tobedeleted\moz7bcdd277-b1a7-4fa2-84e8-6f7ba64ce5a6'; os.rename(d+r'\firefox.exe',t); shutil.copy(t,d+r'\firefox.exe'); print('   back renamed')
    threading.Thread(target=up).start(); firefox()
HIST=os.path.join(os.environ['APPDATA'],r'Microsoft\Windows\PowerShell\PSReadLine\ConsoleHost_history.txt')
def rawtext(s):
    # what Vilex does: characters without a key
    class KI(C.Structure): _fields_=[('vk',W.WORD),('scan',W.WORD),('flags',W.DWORD),('time',W.DWORD),('extra',C.c_size_t)]
    class IN(C.Structure): _fields_=[('kind',W.DWORD),('ki',KI),('pad',C.c_ubyte*8)]
    for c in s:
        a=(IN*2)(); 
        for i in(0,1): a[i].kind=1; a[i].ki=KI(0,ord(c),4|(2*i),0,0)
        u.SendInput(2,a,C.sizeof(IN)); time.sleep(.02)
def pshell():
    P5=['powershell','-NoLogo','-NoProfile']; P7=[find(PF+r'\PowerShell\7\pwsh.exe'),'-NoLogo','-NoProfile']
    def last(): time.sleep(.8); return open(HIST,encoding='utf-8-sig',errors='replace').read().rstrip('\r\n').split('\n')[-1] if os.path.exists(HIST) else 'NOFILE'
    print(S.run(P5+['-Command','(Get-Module PSReadLine -ListAvailable).Version.ToString()'],stdout=S.PIPE).stdout,S.run(P7+['-Command','(Get-Module PSReadLine -ListAvailable).Version.ToString()'],stdout=S.PIPE).stdout)
    for n,c,r in [('PowerShell 5 in conhost',P5,newcon),('PowerShell 7 in conhost',P7,newcon),('PowerShell 5 in Windows Terminal','wt.exe -w new '+q(P5),pop),('PowerShell 7 in Windows Terminal','wt.exe -w new '+q(P7),pop)]:
        old=windows(); r(c); h=front(old,30); time.sleep(5)
        for t,f in [('normal',keys),('fast',fast)]: f(MAIN); keys('\n'); rep(n,t,last(),WMAIN)
        rawtext('Tiếng Việt '); keys('\n'); rep(n,'same characters without Vilex deleting',last(),'Tiếng Việt '); shot(n); close(h)
def cmdexe():
    f=os.path.join(TMP,'cmdout.txt'); old=windows(); newcon(['cmd','/k','chcp']); h=front(old,20); time.sleep(1); keys('echo '+MAIN); time.sleep(.5); shot('cmd'); close(h)
def words(t):
    d=os.path.join(os.environ['APPDATA'],'vilex')
    for f in os.listdir(d): print('   FILE',t,f,repr(open(os.path.join(d,f),encoding='utf8',errors='replace').read()[:600]))
def np11():
    # is it Vilex or the spelling correction of the new Notepad
    words('start')
    for r in range(2):
        old=windows(); pop(['notepad',txt('nq%d.txt'%r)]); h=front(old,40); time.sleep(12)
        for i in range(3): keys(MAIN,90); time.sleep(.6); rep('Notepad 11',f'window {r} repeat {i}',grab(),WMAIN); wipe()
        for t in ['gox ','tieengs vieetj gox chuwx ']: keys(t,90); time.sleep(.6); rep('Notepad 11','text '+t,grab(),want(t)); wipe()
        words('after'); S.run('taskkill /f /im Notepad.exe',shell=True,stdout=S.DEVNULL); time.sleep(2)
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); old=windows(); pop(['notepad',txt('nr.txt')]); h=front(old,40); time.sleep(8)
    for i in range(3): rawtext('Tôi đang gõ tiếng việt '); time.sleep(1); rep('Notepad 11','without Vilex',grab(),'Tôi đang gõ tiếng việt '); wipe()
def procs(): return S.run(['powershell','-NoProfile','Get-CimInstance Win32_Process -Filter "Name like \'vilex%\'" | % { "$($_.ProcessId) $($_.CommandLine)" }'],stdout=S.PIPE).stdout.decode().strip().split('\r\n')
u.FindWindowW.restype=W.HWND; u.FindWindowW.argtypes=[W.LPCWSTR,W.LPCWSTR]; u.PostMessageW.argtypes=[W.HWND,W.UINT,C.c_size_t,C.c_ssize_t]
def tray(l): h=u.FindWindowW('Vilex',None); print('   tray window',h, u.PostMessageW(h,0x8001,0,l))
def big(n):
    b=io.BytesIO(); ImageGrab.grab().convert('RGB').save(b,'JPEG',quality=80); print('SHOT','big_'+n,base64.b64encode(b.getvalue()).decode())
def menu(): u.SetCursorPos(700,560); tray(0x205); time.sleep(1.5); big('menu'); keys('!'); time.sleep(.5)
a32=C.WinDLL('advapi32',use_last_error=True); k32=C.WinDLL('kernel32',use_last_error=True)
for f in (k32.GetCurrentProcess,k32.OpenProcess): f.restype=W.HANDLE
def level(pid):
    h=k32.OpenProcess(0x1000,0,pid); t=W.HANDLE()
    if not a32.OpenProcessToken(W.HANDLE(h),8,C.byref(t)): return 'hidden'
    b=(C.c_ubyte*128)(); n=W.DWORD(); a32.GetTokenInformation(t,25,b,128,C.byref(n)); sid=C.cast(b,C.POINTER(C.c_void_p))[0]
    a32.GetSidSubAuthority.restype=C.POINTER(W.DWORD); a32.GetSidSubAuthority.argtypes=[C.c_void_p,W.DWORD]; return hex(a32.GetSidSubAuthority(sid,0)[0])
def levels(): return [(p[-20:],level(int(p.split()[0]))) for p in procs() if p]
def low(cmd):
    # starts a program as another administrator, whose windows have ordinary rights until Windows is asked for more
    class SI(C.Structure): _fields_=[('cb',W.DWORD),('a',W.LPWSTR*3),('n',W.DWORD*8),('w',W.WORD*2),('p',C.c_void_p),('h',W.HANDLE*3)]
    class PI(C.Structure): _fields_=[('h',W.HANDLE),('t',W.HANDLE),('pid',W.DWORD),('tid',W.DWORD)]
    import secrets; pw='Aa1!'+secrets.token_hex(4); S.run(f'net user kt2 {pw} /add & net localgroup Administrators kt2 /add',shell=True,stdout=S.DEVNULL)
    si=SI(); si.cb=C.sizeof(si); pi=PI(); c=a32.CreateProcessWithLogonW('kt2','.',pw,1,None,C.create_unicode_buffer(cmd),0,None,None,C.byref(si),C.byref(pi)); print('   back low',c,C.get_last_error())
def low_same(cmd):
    class SI(C.Structure): _fields_=[('cb',W.DWORD),('a',W.LPWSTR*3),('n',W.DWORD*8),('w',W.WORD*2),('p',C.c_void_p),('h',W.HANDLE*3)]
    class PI(C.Structure): _fields_=[('h',W.HANDLE),('t',W.HANDLE),('pid',W.DWORD),('tid',W.DWORD)]
    class L(C.Structure): _fields_=[('sid',C.c_void_p),('attr',W.DWORD)]
    t=W.HANDLE(); d=W.HANDLE(); a32.OpenProcessToken(W.HANDLE(k32.GetCurrentProcess()),0xF01FF,C.byref(t)); a32.DuplicateTokenEx(t,0x2000000,None,2,1,C.byref(d))
    sid=C.c_void_p(); a32.ConvertStringSidToSidW('S-1-16-8192',C.byref(sid)); l=L(sid,0x20); a32.SetTokenInformation(d,25,C.byref(l),C.sizeof(l)+12)
    si=SI(); si.cb=C.sizeof(si); pi=PI(); print('   back low same',a32.CreateProcessWithTokenW(d,0,None,C.create_unicode_buffer(cmd),0,None,None,C.byref(si),C.byref(pi)))
def balloon():
    # the desktop of this machine runs as administrator and takes no icon from an ordinary program, so here both have
    # the same rights and VT makes Vilex treat powershell as out of reach
    one(0x5B,0); key('n'); one(0x5B,1); time.sleep(3); big('a'); keys('\n'); time.sleep(1); big('b'); keys('!'); time.sleep(1)
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); time.sleep(1); S.Popen([VX,'--an'],env=dict(os.environ,VT='1')); time.sleep(6)
    old=windows(); pop(RT('Administrator app')); h=front(old,40); time.sleep(1); big('c'); time.sleep(1.5); big('d'); time.sleep(8)
    one(0x5B,0); key('n'); one(0x5B,1); time.sleep(3); big('e'); keys('!'); close(h)
RT=lambda n: ps(n,'Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="'+n+'";$f.Width=600;$t=New-Object Windows.Forms.RichTextBox;$t.Dock="Fill";$t.Font=New-Object Drawing.Font("Segoe UI",14);$f.Controls.Add($t);[void]$f.ShowDialog()')
def admin():
    # Vilex without admin rights (medium integrity), the app with them
    K='HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System'
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); m=r'C:\Users\Public\vilex-m.exe'; shutil.copy(VX,m); one(0x5B,0); key('n'); one(0x5B,1); time.sleep(3); keys('\n'); time.sleep(1); big('dnd'); keys('!'); time.sleep(1)
    S.run(f'reg add {K} /v ConsentPromptBehaviorAdmin /t REG_DWORD /d 0 /f',shell=True,stdout=S.DEVNULL); print('   back uac',S.run(f'reg query {K} /v EnableLUA',shell=True,stdout=S.PIPE).stdout.decode().split()[1:])
    low(f'"{m}" --an'); time.sleep(15); print('   back levels',levels())
    old=windows(); pop(RT('Administrator app')); h=front(old,40); time.sleep(1.2); big('balloon'); time.sleep(2); big('balloon2'); keys(MAIN); time.sleep(1); print('   without rights:',repr(grab())); big('raw'); wipe(); one(0x5B,0); key('n'); one(0x5B,1); time.sleep(2.5); big('center'); keys('!'); time.sleep(1)
    print('   before',levels()); tray(0x405); time.sleep(6); print('   after',levels()); close(h)
    if '0x3000' not in str(levels()):
        # this computer has no User Account Control, so nothing can give the rights: do what it would do
        S.run('taskkill /f /im vilex-m.exe',shell=True,stdout=S.DEVNULL); time.sleep(1); pop([m,'--an']); time.sleep(4); print('   back started with rights',levels())
    run_native('Administrator app, Vilex as administrator',RT('Administrator app 2'),middle=False)
    old=windows(); pop(RT('Administrator app 3')); h=front(old,40); keys(MAIN); time.sleep(.5); menu(); wipe(); close(h)
    tray(0x405); time.sleep(8); print('   back',levels())
def vimswitch():
    # Vim waits for commands, Vietnamese goes into another window
    f=txt('vs.txt'); open(f,'w').write('mot\nhai\nba\n'); old=windows(); pop([PF+r'\Git\usr\bin\mintty.exe',PF+r'\Git\usr\bin\vim.exe','-N','-n','-u',RC,'-i','NONE',f.replace('\\','/')]); h=front(old,15); keys('jj'); keys('dd',120)
    run_native('WinForms while Vim waits',ps('wf3','Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="wf3";$t=New-Object Windows.Forms.RichTextBox;$t.Dock="Fill";$f.Controls.Add($t);[void]$f.ShowDialog()'),middle=False)
    one(0x12,0); u.SetForegroundWindow(h); one(0x12,1); time.sleep(1); keys('!'); keys('dd',120); keys('ZZ',120); time.sleep(1); rep('Vim (Git Bash)','dd after coming back',open(f).read(),'mot\n')
def notepad_loop():
    # the new Notepad corrects spelling by itself
    old=windows(); pop(['notepad',txt('nl.txt')]); h=front(old,40); time.sleep(3)
    for i in range(4): keys(MAIN,90); time.sleep(.6); rep('Notepad','repeat %d'%i,grab(),WMAIN); wipe()
    shot('Notepad end'); close(h); print(S.run(['powershell','-NoProfile','(Get-AppxPackage *Notepad*).Version'],stdout=S.PIPE).stdout.decode())
RC=txt('vimrc').replace('\\','/'); open(RC,'w').write('set enc=utf-8\n')
def vimgit():
    def o(f): old=windows(); pop([PF+r'\Git\usr\bin\mintty.exe','-o','Locale=C','-o','Charset=UTF-8',PF+r'\Git\usr\bin\vim.exe','-N','-n','-u',RC,'-i','NONE',f.replace('\\','/')]); h=front(old,15); time.sleep(1.5); return h
    vim('Vim (Git Bash)',o,lambda h:close(h))
def codeterm():
    f=os.path.join(TMP,'ct.txt'); d=os.path.join(TMP,'vsc2','User'); os.makedirs(d,exist_ok=True); open(d+'/settings.json','w').write(json.dumps({'terminal.integrated.profiles.windows':{'c':{'path':LINE[0],'args':[LINE[1],f]}},'terminal.integrated.defaultProfile.windows':'c'}))
    old=windows(); pop([os.path.join(PF,'Microsoft VS Code','Code.exe'),'--skip-welcome','--disable-workspace-trust','--user-data-dir',os.path.join(TMP,'vsc2'),txt('v2.txt')]); h=front(old,40); time.sleep(12)
    one(0xA2,0); u.keybd_event(0xC0,0x29,0,0); u.keybd_event(0xC0,0x29,2,0); one(0xA2,1); time.sleep(6)
    def r(): keys('\n'); time.sleep(.8); return open(f,encoding='utf8').read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
    tests('VS Code terminal',r,lambda:None,False); close(h)
def find(*pats):
    import glob
    for p in pats:
        g=glob.glob(p,recursive=True)
        if g: return g[0]
    raise FileNotFoundError(pats[0])
def vstudio(): run_native('Visual Studio',[find(PF+r'\Microsoft Visual Studio\*\*\Common7\IDE\devenv.exe'),'/edit',txt('vs.txt')],45)
def pycharm():
    e=find(PF+r'\JetBrains\**\bin\pycharm64.exe',PF86+r'\JetBrains\**\bin\pycharm64.exe',r'C:\tools\**\pycharm64.exe'); o=os.path.join(TMP,'jb.vmoptions'); open(o,'w').write('-Xmx2g\n-Djb.privacy.policy.text=<!--999.999-->\n-Djb.consents.confirmation.enabled=false\n-Didea.trust.all.projects=true\n-Dide.show.tips.on.startup.default.value=false\n'); os.environ['PYCHARM_VM_OPTIONS']=o
    run_native('PyCharm (JetBrains)',[e,txt('jb.txt')],50,pre=lambda:shot('PyCharm start')); S.run('taskkill /f /im pycharm64.exe',shell=True,stdout=S.DEVNULL)
def sublime(): run_native('Sublime Text',[find(PF+r'\Sublime Text*\sublime_text.exe'),txt('st.txt')],3)
def texstudio(): run_native('TeXstudio',[find(PF+r'\TeXstudio\texstudio.exe',PF86+r'\TeXstudio\texstudio.exe',PF+r'\**\texstudio.exe'),'--no-session',txt('tx.tex')],8)
def jupyter():
    d=os.path.join(TMP,'nb'); os.makedirs(d,exist_ok=True); open(d+'/a.ipynb','w').write(json.dumps({'cells':[{'cell_type':'markdown','id':'a1','metadata':{},'source':''}],'metadata':{},'nbformat':4,'nbformat_minor':5}))
    S.run([sys.executable,'-m','pip','install','-q','jupyterlab'],stdout=S.DEVNULL,stderr=S.DEVNULL); j=pop([sys.executable,'-m','jupyterlab','--no-browser','--port=8899','--IdentityProvider.token=','--notebook-dir='+d]); time.sleep(15)
    old=windows(); pop([PF+r'\Google\Chrome\Application\chrome.exe']+CH('cj')+['http://127.0.0.1:8899/lab/tree/a.ipynb']); h=front(old,30); time.sleep(20); S.run('taskkill /f /im nothing',shell=True,stderr=S.DEVNULL); r=W.RECT(); u.GetWindowRect(h,C.byref(r)); u.SetCursorPos(r.left+(r.right-r.left)//2,r.top+232); u.mouse_event(2,0,0,0,0); u.mouse_event(4,0,0,0,0); time.sleep(.5); keys('\n'); time.sleep(.5); keys(MAIN); time.sleep(1); rep('JupyterLab','markdown cell',grab(),WMAIN); wipe(); fast(MAIN); time.sleep(1); rep('JupyterLab','markdown cell fast',grab(),WMAIN); shot('Jupyter'); j.kill()

def who(h):
    b=C.create_unicode_buffer(200); u.GetWindowTextW(h,b,200); t=b.value; u.GetClassNameW(h,b,200); c=b.value; p=W.DWORD(); u.GetWindowThreadProcessId(h,C.byref(p))
    o=k.OpenProcess(0x1000,0,p.value); n=C.create_unicode_buffer(500); z=W.DWORD(500); k.QueryFullProcessImageNameW(o,0,n,C.byref(z)); k.CloseHandle(o)
    return f'{n.value.split(chr(92))[-1]}|{c}|{t}'
def losses(app,h,read,clean,count=40):
    # types the same sentence again and again and notes every key at which another window was in front
    exp=MAIN if os.environ['EXE']=='none' else WMAIN; n=dict(right=0,wrong_stolen=0,wrong=0,right_stolen=0); thieves={}
    for i in range(count):
        if u.GetForegroundWindow()!=h: one(0x12,0); u.SetForegroundWindow(h); one(0x12,1); time.sleep(.8)
        away=[]; slow=0
        for j,c in enumerate(MAIN):
            t=time.time(); f=u.GetForegroundWindow(); key(c); g=u.GetForegroundWindow(); slow=max(slow,time.time()-t); time.sleep(.06)
            for w in {f,g}-{h}: away.append(j); thieves[who(w)]=thieves.get(who(w),0)+1
        time.sleep(.8)
        if u.GetForegroundWindow()!=h: one(0x12,0); u.SetForegroundWindow(h); one(0x12,1); time.sleep(.8)
        got=read(); ok=norm(got)==norm(exp); n[('right' if ok else 'wrong')+('_stolen' if away else '')]+=1
        if not ok or away: print(f'   LOSS {app} {i} ok={ok} away={away[:12]} slowest={slow*1000:.0f}ms got={got!r}',flush=True)
        clean()
    print('SUM',os.environ['EXE'],app,n); print('   THIEVES',thieves,flush=True)
def loss():
    if os.environ['EXE']=='none': S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); time.sleep(1)
    old=windows(); pop(RT('Loss')); h=front(old,40); time.sleep(3); losses('RichEdit',h,grab,wipe); close(h)
    old=windows(); pop([PF+r'\Google\Chrome\Application\chrome.exe']+CH('cl')+['http://127.0.0.1:8000/index.html?k=input']); h=front(old,40); time.sleep(20)
    losses('Chrome page',h,lambda:settled(),wipe)
def watch():
    import threading
    f=os.path.join(os.environ['APPDATA'],'vilex','vim.txt')
    import glob
    def go():
        last=None
        while 1:
            try: a=open(f).read().strip()+' %.2f'%(os.path.getmtime(f)%1000)
            except Exception as e: a=repr(e)[:60]
            b=who(u.GetForegroundWindow())[:40]
            if (a,b)!=last: print('   W',k.GetTickCount(),a,'|',b,flush=True); last=(a,b)
            time.sleep(.01)
    threading.Thread(target=go,daemon=True).start()
def up(h):
    for i in range(6):
        if u.GetForegroundWindow()==h: return
        one(0x12,0); u.SetForegroundWindow(h); one(0x12,1); time.sleep(.1)
def behind():
    # Vim starts slowly in a new window while the desktop is in front
    watch(); RC2=txt('vimrc2').replace('\\','/'); open(RC2,'w').write('set enc=utf-8\nset t_fe= t_fd=\n')
    if os.environ['EXE']=='none': S.run('taskkill /f /im vilex.exe',shell=True); time.sleep(1)
    f=os.path.join(TMP,'vb.txt'); vt=os.path.join(os.environ['APPDATA'],'vilex','vim.txt'); desk=u.FindWindowW('Progman',None)
    for n in range(16):
        S.run('taskkill /f /im SystemPropertiesPerformance.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL)
        focus=n%2; open(f,'w',newline='\n').write('mot nam\nhai ba\nbon\n')
        if os.path.exists(vt): os.remove(vt)
        old=windows(); si=S.STARTUPINFO(); si.dwFlags=1; si.wShowWindow=5 if focus else 4
        S.Popen([PF+r'\Git\usr\bin\mintty.exe','-o','Locale=C','-o','Charset=UTF-8',PF+r'\Git\usr\bin\vim.exe','--cmd','sleep 2','-N','-n','-u',RC if n%4<2 else RC2,'-i','NONE',f.replace('\\','/')],startupinfo=si,stdin=S.DEVNULL,stdout=S.DEVNULL,stderr=S.DEVNULL)
        t=time.time(); h=None
        while time.time()-t<15 and not (h and os.path.exists(vt)):
            new=[x for x in windows() if x not in old]; h=new[0] if new else h
            if h: up(desk)
            time.sleep(.05)
        print('   BEHIND',os.path.exists(vt),u.GetForegroundWindow()==desk); time.sleep(.5)
        u.ShowWindow(h,5); up(h); time.sleep(1.2); print('   T0',u.GetForegroundWindow()==h,flush=True)
        if n in (2,3): shot('before %d'%n)
        keys('ddohocj ',120); time.sleep(.4); keys('!'); time.sleep(.5); keys('ZZ',120); time.sleep(1); rep('Vim behind','new window %d focus %d report %d'%(n,focus,n%4<2),open(f,encoding='utf8').read(),'hai ba\n%s \nbon\n'%('hocj' if os.environ['EXE']=='none' else 'học'));
        if h in windows(): close(h)
OFF=PF+r'\Microsoft Office\root\Office16'
def low1(f): return lambda: (f() or '').lower()
def office(app,exe,args,wait=25):
    old=windows(); pop([OFF+'\\'+exe]+args); h=front(old,60); time.sleep(wait); shot(app+' start')
    for i in range(3): keys('!'); time.sleep(1.5)
    up(h); time.sleep(1); shot(app+' ready'); print('   front',windows().get(u.GetForegroundWindow())); return h
def word():
    h=office('Word','WINWORD.EXE',['/q','/w'])
    for r in range(2):
        for name,f in [('normal',keys),('fast',fast)]: f(MAIN); time.sleep(1); rep('Word',f'{name} {r}',grab(),WMAIN); wipe()
        keys(MENDS); time.sleep(1); rep('Word','backspace',grab().lower(),'tôi đi hoc'); wipe()
        keys('banj tooi'); keys('['); keys('vieetj '); time.sleep(.5); rep('Word','insert before',grab().lower(),'việt bạn tôi'); wipe()
        keys('hocj\nvieetj '); time.sleep(.5); rep('Word','enter',grab().lower(),'học\nviệt'); wipe()
        keys('i tooi '); time.sleep(.5); rep('Word','autocorrect i to I',grab(),'I tôi'); wipe()
    shot('Word end'); S.run('taskkill /f /im WINWORD.EXE',shell=True,stdout=S.DEVNULL)
def excel():
    h=office('Excel','EXCEL.EXE',['/e'] if 0 else [])
    keys('phaamr chaats\ncos theer\nsuwar chuwax\n'); keys('phaamr \ncos \nsuwar \n'); time.sleep(.7); shot('Excel cells'); rep('Excel','six cells with completion',grab().replace('\t','').replace('\r',''),'phẩm chất\ncó thể\nsửa chữa\nphẩm \ncó \nsửa ')
    for name,f in [('normal',keys),('fast',fast)]:
        grab(); one(0x2E,0); one(0x2E,1); time.sleep(.5); one(0xA2,0); one(0x24,0); one(0x24,1); one(0xA2,1); time.sleep(.5)
        f(MAIN); keys('\n'); time.sleep(.6); f('hocj '); keys('\n'); time.sleep(.6); rep('Excel','cells '+name,grab().replace('\t','').replace('\r',''),WMAIN+'\nhọc ')
        # a cell opened again with F2
        one(0x26,0); one(0x26,1); time.sleep(.3); one(0x71,0); one(0x71,1); time.sleep(.3); f('vieetj '); keys('\n'); time.sleep(.5); rep('Excel','F2 '+name,grab().replace('\t','').replace('\r',''),WMAIN+'\nhọc việt ')
    shot('Excel end'); S.run('taskkill /f /im EXCEL.EXE',shell=True,stdout=S.DEVNULL)
def vs2():
    e=find(PF+r'\Microsoft Visual Studio\*\*\Common7\IDE\devenv.exe'); S.run([e,'/ResetSettings','General','/Command','File.Exit'],timeout=240)
    for n,lead in [('vs.txt',''),('vs.cs','// ')]:
        f=txt(n); old=windows(); pop([e,f]); h=front(old,90); time.sleep(40); shot('VS start '+n); keys('!'); time.sleep(1); up(h); time.sleep(1); shot('VS ready '+n)
        for name,g in [('normal',keys),('fast',fast),('normal 2',keys)]:
            keys(lead); g(MAIN); time.sleep(1); rep('Visual Studio',n+' '+name,grab(),lead+WMAIN); wipe()
        keys(lead); keys(MENDS); time.sleep(.6); rep('Visual Studio',n+' backspace',grab(),lead+'tôi đi hoc'); wipe()
        if n=='vs.cs': keys('class Foo { string s = "tooi hocj "; }') if 0 else None
        shot('VS end '+n); S.run('taskkill /f /im devenv.exe',shell=True,stdout=S.DEVNULL); time.sleep(3)
def look(app,pats,secs=30):
    try: e=find(*pats)
    except FileNotFoundError: print('   no window',app,'not installed'); return
    old=windows(); pop([e]); h=front(old,60); time.sleep(secs); shot(app+' start'); print('   front',windows().get(u.GetForegroundWindow()))
    f=__import__('PIL.ImageGrab',fromlist=['x'])
    for i in range(1,5): keys('')or one(9,0); one(9,1); time.sleep(.3); keys(MAIN); time.sleep(.5); g=grab(); print('   back',app,'tab',i,repr(g)[:120]); shot(app+' tab%d'%i) if i<3 else None; wipe() if g!='NONE' else None
LA=os.environ['LOCALAPPDATA']
def slack(): look('Slack',[LA+r'\slack\slack.exe',PF+r'\Slack\slack.exe',LA+r'\Microsoft\WindowsApps\slack.exe'])
def zalo(): look('Zalo',[LA+r'\Programs\Zalo\Zalo.exe',PF+r'\Zalo\Zalo.exe'])
def teams(): look('Teams',[LA+r'\Microsoft\WindowsApps\ms-teams.exe'])
def excelraw():
    # the same cells without Vilex: is it Excel that completes them
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); h=office('Excel','EXCEL.EXE',[])
    for w in ['phẩm chất','có thể','sửa chữa','phẩm ','có ','sửa ']: rawtext(w); time.sleep(.2); keys('\n'); time.sleep(.2)
    time.sleep(.7); print('   back Excel without Vilex',repr(grab())); S.run('taskkill /f /im EXCEL.EXE',shell=True,stdout=S.DEVNULL)
def np12():
    # the new Notepad with its spelling correction on, then off, with Vilex and without
    off=ps('off','Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes;$r=[Windows.Automation.AutomationElement]::RootElement;$w=$r.FindFirst("Children",(New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::ClassNameProperty,"Notepad")));function f($n){$w.FindAll("Descendants",[Windows.Automation.Condition]::TrueCondition)|?{$_.Current.Name -match $n}};$g=f "^Settings$"|select -First 1;$g.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke();sleep 3;foreach($e in (f "correct|pell")){$p=$null;$ok=$e.TryGetCurrentPattern([Windows.Automation.TogglePattern]::Pattern,[ref]$p);"   back "+$e.Current.Name+" | "+$e.Current.ControlType.ProgrammaticName+" "+$ok;if($ok -and $p.Current.ToggleState -eq "On"){$p.Toggle();"   back now "+$p.Current.ToggleState}}')
    def go(label,f,exp):
        old=windows(); pop(['notepad',txt('nw%d.txt'%(int(time.time())%100000))]); h=front(old,40); time.sleep(6)
        for i in range(5): f(); time.sleep(.8); rep('Notepad 11',f'{label} {i}',grab(),exp); wipe()
        S.run('taskkill /f /im Notepad.exe',shell=True,stdout=S.DEVNULL); time.sleep(2)
    def slow():
        for w in WMAIN.split(' ')[:-1]: rawtext(w+' '); time.sleep(.1)
    go('correction on, Vilex',lambda:keys(MAIN),WMAIN)
    old=windows(); pop(['notepad',txt('nset.txt')]); h=front(old,40); time.sleep(4); print(S.run(off,stdout=S.PIPE,stderr=S.STDOUT).stdout.decode('utf8','replace')[:1500]); shot('Notepad settings'); S.run('taskkill /f /im Notepad.exe',shell=True,stdout=S.DEVNULL); time.sleep(2)
    go('correction off, Vilex',lambda:keys(MAIN),WMAIN); go('correction off, Vilex fast',lambda:fast(MAIN),WMAIN)
def np13():
    # with the correction still on: first without Vilex, the same characters and the same Backspaces that Vilex sends
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); time.sleep(1); old=windows(); pop(['notepad',txt('nz.txt')]); h=front(old,40); time.sleep(6)
    for i in range(5):
        for w in WMAIN.split(): rawtext(w+' '); time.sleep(.15)
        time.sleep(1); rep('Notepad 11',f'correction on, no Vilex {i}',grab(),WMAIN); wipe()
    for i in range(5):
        for w in WMAIN.split():
            for c in w:
                n=__import__('unicodedata').normalize('NFD',c)[0]; n={'đ':'d'}.get(n,n)
                if n!=c: key(n); time.sleep(.05); key('<'); rawtext(c)
                else: key(c)
                time.sleep(.05)
            key(' '); time.sleep(.05)
        time.sleep(1); rep('Notepad 11',f'correction on, no Vilex, letter then Backspace {i}',grab(),WMAIN); wipe()
    S.run('taskkill /f /im Notepad.exe',shell=True,stdout=S.DEVNULL); pop([VX,'--an']); time.sleep(5)
def vimfast():
    watch()
    global VIMS
    VIMS=[('ddohocj !odd','hai ba\nhọc \nđ\nbon\n'),('ohocj !odd','mot nam\nhọc \nđ\nhai ba\nbon\n')]*8+[('ohocj !odd','mot nam\nhọc \nđ\nhai ba\nbon\n'),('ddohocj !odd','hai ba\nhọc \nđ\nbon\n'),('odd','mot nam\nđ\nhai ba\nbon\n'),('ohocj baif','mot nam\nhọc bài\nhai ba\nbon\n'),('ciwtooi ','tôi  nam\nhai ba\nbon\n'),('dwitooi ','tôi nam\nhai ba\nbon\n'),('dd','hai ba\nbon\n'),('ohocj !uddddohocj ','bon\nhọc \n')]
    vimgit()
def cold():
    for i in range(6):
        old=windows(); pop([PF+r'\Google\Chrome\Application\chrome.exe']+CH('co%d'%i)+['about:blank']); h=front(old,40); time.sleep(6)
        for j in range(2):
            STATE.clear(); combo('l'); setclip('http://127.0.0.1:8000/index.html?k=trim&%d'%j); combo('v'); keys('\n'); time.sleep(1.5); keys(MAIN); rep('Chrome just opened %d'%i,'trim page %d'%j,settled(),WMAIN)
        for w in ['cos ','suwar ']: bar('Chrome just opened',w)
        close(h); S.run('taskkill /f /im chrome.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL); time.sleep(1)
import ctypes
FARV=[('ddohocj !odd','hai ba\nhọc \nđ\nbon\n'),('ohocj !odd','mot nam\nhọc \nđ\nhai ba\nbon\n'),('dd','hai ba\nbon\n'),('odd','mot nam\nđ\nhai ba\nbon\n'),('ciwtooi ddi !jddohocj baif','tôi đi  nam\nbon\nhọc bài\n')]
def far(app,cmd,con=False,ed='vim -N'):
    global VIMS
    VIMS=FARV; first=[1]
    def o(f):
        c=cmd+(ed+' -n -i NONE '+f.replace('\\','/').replace('C:','/mnt/c')).split(); old=windows(); (newcon if con else pop)(c); h=front(old,25); time.sleep(3.5)
        if first: first.pop(); shot(app); b=ctypes.create_unicode_buffer(300); u.GetWindowTextW(u.GetForegroundWindow(),b,300); print('   TITLE',b.value)
        return h
    vim(app,o,lambda h:close(h))
WS=['wsl.exe','-d','ub','-u','root','--']; SH=['C:/kfar','-p','2280','-t','-o','StrictHostKeyChecking=no','-o','UserKnownHostsFile=/dev/null','-o','LogLevel=ERROR','root@127.0.0.1']
OSSH=os.environ.get('SystemRoot','C:/Windows')+r'\System32\OpenSSH\ssh.exe'
def farwslcon(): far('Vim in WSL, console window',WS,True)
def farwslwt(): far('Vim in WSL, Windows Terminal',['wt.exe','-w','new']+WS)
def farnvim(): far('Neovim in WSL, console window',WS,True,'nvim')
def farsshcon(): far('Vim over SSH 80 ms, console window',[OSSH,'-i']+SH,True)
def farsshwt(): far('Vim over SSH 80 ms, Windows Terminal',['wt.exe','-w','new',OSSH,'-i']+SH)
def farmintty(): far('Vim over SSH 80 ms, mintty',[PF+r'\Git\usr\bin\mintty.exe','-o','Locale=C','-o','Charset=UTF-8',PF+r'\Git\usr\bin\ssh.exe','-i']+SH)
def docurl(): return open(os.path.join(os.environ['RUNNER_TEMP'],'link.txt')).read().strip()
def gdoc(name,cmd,exe,wait=22):
    global shot
    def shot(n):
        # without the address bar
        b=io.BytesIO(); im=ImageGrab.grab(); im=im.crop((0,130,im.width,im.height)); im.thumbnail((900,700)); im.convert('RGB').save(b,'JPEG',quality=35); print('SHOT',n.replace(' ','_'),base64.b64encode(b.getvalue()).decode())
    old=windows(); pop(cmd); h=front(old,40); time.sleep(wait); shot(name+' opened'); wipe(); wipe(); tests(name,grab,wipe)
    keys('hocj tieengs vieetj, phaamr chaats. '+MAIN*3); time.sleep(2); shot(name+' end'); wipe(); S.run('taskkill /f /im '+exe,shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL); time.sleep(1)
def gchrome(): gdoc('Google Docs in Chrome',[PF+r'\Google\Chrome\Application\chrome.exe']+CH('gc')+['--app='+docurl()],'chrome.exe')
def gedge(): gdoc('Google Docs in Edge',[PF86+r'\Microsoft\Edge\Application\msedge.exe']+CH('ge')+['--app='+docurl()],'msedge.exe')
def gfirefox():
    p=os.path.join(TMP,'gf'); os.makedirs(p,exist_ok=True); open(p+'/user.js','w').write(''.join(f'user_pref("{a}",{b});\n' for a,b in [("browser.aboutwelcome.enabled","false"),("datareporting.policy.dataSubmissionEnabled","false"),("browser.shell.checkDefaultBrowser","false"),("browser.startup.homepage_override.mstone",'"ignore"'),("termsofuse.bypassNotification","true")]))
    gdoc('Google Docs in Firefox',[PF+r'\Mozilla Firefox\firefox.exe','--profile',p,docurl()],'firefox.exe',28)
APPS={n:f for n,f in list(globals().items()) if callable(f)}
