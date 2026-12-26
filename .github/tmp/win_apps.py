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
    br('Firefox',PF+r'\Mozilla Firefox\firefox.exe',['--profile',p],'firefox.exe',8)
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
def admin():
    # Vilex without admin rights (medium integrity), the app with them
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); m=os.path.join(TMP,'vilex-m.exe'); shutil.copy(VX,m); print(S.run(['icacls',m,'/setintegritylevel','M'],stdout=S.PIPE).stdout.decode()[-70:]); S.Popen([m,'--an']); time.sleep(5)
    run_native('Notepad as administrator, Vilex not',['notepad',txt('ad.txt')],middle=False)
    run_native('Notepad++ style WinForms as administrator, Vilex not',ps('wf2','Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="wf2";$t=New-Object Windows.Forms.RichTextBox;$t.Dock="Fill";$f.Controls.Add($t);[void]$f.ShowDialog()'),middle=False)
def notepad_loop():
    # the new Notepad corrects spelling by itself
    old=windows(); pop(['notepad',txt('nl.txt')]); h=front(old,40); time.sleep(3)
    for i in range(4): keys(MAIN,90); time.sleep(.6); rep('Notepad','repeat %d'%i,grab(),WMAIN); wipe()
    shot('Notepad end'); close(h); print(S.run(['powershell','-NoProfile','(Get-AppxPackage *Notepad*).Version'],stdout=S.PIPE).stdout.decode())
def vimgit():
    def o(f): old=windows(); pop([PF+r'\Git\usr\bin\mintty.exe','-o','Locale=C','-o','Charset=UTF-8',PF+r'\Git\usr\bin\vim.exe','-N','-u','NONE','-S',os.path.expanduser('~/.vim/plugin/vilex.vim').replace('\\','/'),'-c','set enc=utf-8',f.replace('\\','/')]); return front(old,15)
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
APPS={n:f for n,f in list(globals().items()) if callable(f)}
