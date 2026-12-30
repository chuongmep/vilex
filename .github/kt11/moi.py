# New checks for Windows: overlapping keys, load, layouts, window switches, selections, Explorer, dialogs, installing
import random,statistics,unicodedata
CHUONG=['vaanx quas phuwcs tapj vaf deex bij nhaan voiws ','phaamr chaats ','vaf quas nhaan nguyeen nhaan ','ddax sai thif raats khos suwar ']
TEXT='''Hôm nay tôi đọc lại toàn bộ mã nguồn của dự án và sửa vài lỗi nhỏ
Máy chủ trả về kết quả chậm vì cơ sở dữ liệu thiếu chỉ mục
Chúng ta cần viết thêm bài kiểm thử trước khi phát hành phiên bản mới
Người dùng báo rằng cửa sổ cài đặt không mở được trên máy cũ
Nghiên cứu này so sánh nhiều mô hình ngôn ngữ trên tiếng Việt
Bạn hãy khởi động lại dịch vụ rồi xem nhật ký có gì lạ không
Tôi nghĩ phương pháp này phức tạp và dễ gây nhầm lẫn
Buổi họp chiều mai chuyển sang thứ sáu lúc mười giờ
Thuật toán sắp xếp chạy nhanh hơn khi dữ liệu đã gần đúng thứ tự
Đừng quên lưu lại trước khi tắt máy nhé
Cảm ơn mọi người đã giúp đỡ trong suốt thời gian qua
Nước mắm ngon nhất vẫn là loại được ủ đủ mười hai tháng
Trường đại học tổ chức hội thảo về an toàn thông tin
Khuyến nghị sử dụng mật khẩu dài và xác thực hai bước
Ứng dụng tự động đồng bộ mỗi khi có kết nối mạng
Những người thợ xây đang nghỉ trưa dưới bóng cây
Đường truyền không ổn định nên cuộc gọi bị ngắt quãng
Kết quả thí nghiệm khẳng định giả thuyết ban đầu
Chỉ cần nhấn nút là chương trình tự cập nhật
Quyển sách ấy kể chuyện một gia đình nghèo ở miền Trung'''.split('\n')
def telex(s):
    out=[]
    for w in s.split(' '):
        r='';tone=''
        for c in w:
            if c in 'đĐ': r+='dd' if c=='đ' else 'Dd'; continue
            d=unicodedata.normalize('NFD',c); r+=d[0]
            for m in d[1:]:
                if m in '\u0301\u0300\u0309\u0303\u0323': tone='sfrxj'['\u0301\u0300\u0309\u0303\u0323'.index(m)]
                else: r+={'\u0302':d[0].lower(),'\u0306':'w','\u031b':'w'}[m]
        out.append(r+tone)
    return ' '.join(out)+' '
def play(s,gap,hold):
    # key n+1 goes down before key n is up, as in fast typing
    ev=[]; down=[i*gap for i in range(len(s))]
    for i,c in enumerate(s):
        v=VK.get(c) or ord(c.upper()); e=down[i]+hold
        nx=next((down[j] for j in range(i+1,len(s)) if s[j]==c),None)
        if nx is not None: e=min(e,nx-4)
        ev+=[(down[i],1,v),(e,0,v)]
    ev.sort(); t0=time.perf_counter()
    for t,d,v in ev:
        w=t0+t/1000-time.perf_counter()
        if w>0: time.sleep(w)
        one(v,0 if d else 1)
SHAPES=[(150,130),(120,170),(90,130),(60,100),(35,60),(120,360)]
def rolls(app,read,clean,n=1):
    good=bad=0
    for g,h in SHAPES:
        for s in CHUONG*n:
            play(s,g,h); time.sleep(.5); got=read(); w=want(s)
            if norm(got)==norm(w): good+=1
            else: bad+=1; rep(app,f'overlap gap {g} hold {h}',got,w)
            clean()
    print(f'SUM overlap {app}: right {good}, wrong {bad}',flush=True)
def lower(s): return s[0].lower()+s[1:]
SENTS=[telex(unicodedata.normalize('NFC',x).lower()) for x in TEXT]
def many(app,read,clean,ms=30,rounds=1,quiet=False):
    good=bad=core=0; vals=[]
    for s in SENTS*rounds:
        keys(s,ms); time.sleep(.5); got=read(); w=want(s); 
        if norm(got).lower()==norm(w).lower(): good+=1
        else:
            bad+=1
            if bad<9: rep(app,f'sentence {ms} ms',got,w)
        clean()
    print(f'SUM sentences {app} {ms} ms: right {good}, wrong {bad}',flush=True); return bad
def rich(title='Moi'):
    old=windows(); pop(ps(title,'Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="'+title+'";$f.Width=900;$t=New-Object Windows.Forms.RichTextBox;$t.Dock="Fill";$t.Font=New-Object Drawing.Font("Segoe UI",14);$f.Controls.Add($t);[void]$f.ShowDialog()')); return front(old,40)
def page(kind,ff=False):
    old=windows(); url='http://127.0.0.1:8000/index.html?k='+kind
    if ff:
        p=os.path.join(TMP,'ff2'); os.makedirs(p,exist_ok=True); open(p+'/user.js','w').write('user_pref("browser.aboutwelcome.enabled",false);user_pref("datareporting.policy.dataSubmissionEnabled",false);user_pref("browser.shell.checkDefaultBrowser",false);user_pref("browser.startup.homepage_override.mstone","ignore");user_pref("termsofuse.bypassNotification",true);')
        pop([PF+r'\Mozilla Firefox\firefox.exe','--profile',p,url])
    else: pop([PF+r'\Google\Chrome\Application\chrome.exe']+CH('mo')+['--app='+url])
    h=front(old,40); time.sleep(12 if ff else 8); print('   page',STATE.get('kind')); return h
def to(h):
    for i in range(8):
        if u.GetForegroundWindow()==h: return True
        one(0x12,0); u.SetForegroundWindow(h); one(0x12,1); time.sleep(.3)
    print('   NOT IN FRONT'); return False
def loi():
    for o,s in zip(TEXT,SENTS):
        a=unicodedata.normalize('NFC',o).lower().split(); b=want(s).split(); d=[(x,y) for x,y in zip(a,b) if x!=y]; print('CORE',d if d else 'same',flush=True)
def goi():
    h=rich(); rolls('RichEdit',grab,wipe,2); many('RichEdit',grab,wipe,30); many('RichEdit',grab,wipe,8); close(h)
def goiweb():
    for k in ('ce','lexical'):
        h=page(k); rolls('Chrome '+k,settled,wipe); many('Chrome '+k,settled,wipe,30); S.run('taskkill /f /im chrome.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL); time.sleep(2)
def goiff():
    h=page('ce',True); rolls('Firefox ce',settled,wipe); many('Firefox ce',settled,wipe,30); S.run('taskkill /f /im firefox.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL)
def goicode():
    old=windows(); pop([PF+r'\Microsoft VS Code\Code.exe','--skip-welcome','--disable-workspace-trust','--user-data-dir',os.path.join(TMP,'vsm'),txt('m.txt')]); h=front(old,40); time.sleep(12); shot('Code start')
    rolls('VS Code',grab,wipe); many('VS Code',grab,wipe,30); S.run('taskkill /f /im Code.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL)
def goiterm():
    f=os.path.join(TMP,'gt.txt'); old=windows(); newcon(RAW+[f]); h=front(old,30); time.sleep(2)
    def r(): keys('\n'); time.sleep(.6); return open(f,encoding='utf8').read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
    rolls('Console window',r,lambda:None); many('Console window',r,lambda:None,30); close(h)
def click(h,x,y):
    r=W.RECT(); u.GetWindowRect(W.HWND(h),C.byref(r)); u.SetCursorPos(r.left+x,r.top+y); time.sleep(.15); u.mouse_event(2,0,0,0,0); time.sleep(.03); u.mouse_event(4,0,0,0,0); time.sleep(.4)
def sua():
    # going back to a word that is already on screen
    h=rich('Sua'); far=880
    def t(name,f,exp): f(); time.sleep(.5); rep('RichEdit','fix: '+name,grab(),exp); wipe()
    t('click at the end of the word, then its marks',lambda:(keys('ru'),click(h,far-60,120),keys('awr ')),'rửa')
    t('click after a finished word, Backspace, mark',lambda:(keys('tooi hoc '),click(h,far-60,120),keys('<j ')),'tôi học')
    t('left arrow over the space, then a mark',lambda:(keys('tooi hoc '),keys('\x01'),keys('j')),'tôi học ')
    t('Backspace over the space, then a mark',lambda:(keys('tooi hoc '),keys('<j ')),'tôi học')
    t('Home then a new word',lambda:(keys('hocj '),keys('['),keys('tooi ')),'tôi học ')
    t('Ctrl+Left then a new word',lambda:(keys('ddi hocj '),one(0xA2,0),one(0x25,0),one(0x25,1),one(0xA2,1),time.sleep(.2),keys('hocj ')),'đi học học ')
    t('Ctrl+Backspace then the word again',lambda:(keys('ddi hoac'),one(0xA2,0),one(8,0),one(8,1),one(0xA2,1),time.sleep(.2),keys('hocj ')),'đi học ')
    def sel(): keys('tooi hocj'); one(0xA0,0); [ (one(0x25,0),one(0x25,1),time.sleep(.03)) for _ in range(3)]; one(0xA0,1); time.sleep(.5); keys('ddi ')
    t('type over a selected word',sel,'tôi đi ')
    def selall(): keys('tooi ddi hocj '); combo('a'); keys('vaf ')
    t('type over everything',selall,'và ')
    def undo(): keys('tieengs '); combo('z'); time.sleep(.3); wipe(); keys('vieetj ')
    t('type after undo',undo,'việt ')
    def paste(): setclip('mot hai '); keys('tooi '); combo('v'); keys('ddi '); 
    t('paste between two words',paste,'tôi mot hai đi ')
    def hold():
        keys('tieengs vieetj')
        for i in range(6): one(8,0); time.sleep(.033)
        one(8,1); keys('ddi ')
    t('Backspace held down',hold,'tiếngđi ')
    close(h)
def doi():
    # another window comes to the front in the middle of a word
    a=rich('A'); b=rich('B'); bad=0
    for w1,w2 in [('vie','etj '),('tie','engs '),('phaa','mr '),('ddu','wowcj ')]:
        to(b); wipe(); keys('abc '); to(a); wipe(); keys(w1); to(b); keys(w2); time.sleep(.4); g=grab(); ok=norm(g).startswith('abc ') and len(norm(g))>4; bad+=not ok
        to(a); ga=grab(); print('OK    |' if ok else 'WRONG |','RichEdit | window changes inside',w1,'|',repr(ga),repr(g),flush=True)
    for i in range(10):
        to(a); wipe(); keys(MAIN,15); to(b); wipe(); keys(MAIN,15); time.sleep(.3); rep('RichEdit','switching B %d'%i,grab(),WMAIN) if norm(grab())!=norm(WMAIN) else None; to(a); g=grab(); rep('RichEdit','switching A %d'%i,g,WMAIN) if norm(g)!=norm(WMAIN) else None
    print('   switching done'); close(a); close(b)
u.LoadKeyboardLayoutW.restype=C.c_void_p; u.GetKeyboardLayout.restype=C.c_void_p
def bocuc():
    # other keyboard layouts and input methods of Windows
    for n,i in [('US','00000409'),('Vietnamese','0000042A'),('UK','00000809'),('French AZERTY','0000040C'),('German','00000407'),('US International','00020409'),('Dvorak','00010409'),('Japanese IME','00000411'),('Chinese Pinyin','00000804'),('Korean','00000412')]:
        l=u.LoadKeyboardLayoutW(i,1); h=rich('L'+i); th=u.GetWindowThreadProcessId(W.HWND(h),None); u.PostMessageW(W.HWND(h),0x50,0,C.c_void_p(l)); time.sleep(1.5); now=u.GetKeyboardLayout(th) or 0
        ok=(now&0xffff)==int(i[4:],16); print('   layout',n,hex(l or 0),'now',hex(now),'' if ok else 'NOT ACTIVE')
        if ok:
            keys(MAIN); time.sleep(.6); g=grab(); (print('   back',n,repr(g)) if 'IME' in n or n in('Korean','Chinese Pinyin') else rep('Layout',n,g,WMAIN)); wipe()
            if n=='Vietnamese': keys('To6i d9i ho5c '); time.sleep(.5); print('   back Vietnamese layout with VNI keys',repr(grab())); wipe()
            shot('Layout '+n) if 'IME' in n else None
        close(h)
    l=u.LoadKeyboardLayoutW('00000409',1); u.PostMessageW(W.HWND(0xffff),0x50,0,C.c_void_p(l))
def tai():
    # the processor is busy; the same text without Vilex tells what the computer itself loses
    n=os.cpu_count(); h=rich('Tai'); many('RichEdit, idle',grab,wipe,30)
    ps_=[S.Popen([sys.executable,'-c','while 1: pass'],creationflags=0x08000000) for _ in range(n*3)]; time.sleep(2)
    try:
        many(f'RichEdit, {n*3} busy programs on {n} processors',grab,wipe,30); many('RichEdit, busy',grab,wipe,60,2); lat('busy')
    finally: [p.kill() for p in ps_]
    time.sleep(1); lat('idle'); close(h)
def lat(label):
    v=[]
    for s in SENTS[:10]:
        for c in s:
            q=ord(c.upper()) if c!=' ' else 32; t=time.perf_counter(); u.keybd_event(q,u.MapVirtualKeyW(q,0)&255,0,0); v.append((time.perf_counter()-t)*1000); u.keybd_event(q,0,2,0); time.sleep(.02)
    v.sort(); print(f'SUM time inside the hook, {label}: middle {v[len(v)//2]:.2f} ms, 99% {v[int(len(v)*.99)]:.2f} ms, longest {v[-1]:.2f} ms',flush=True); wipe()
def lau():
    # long use: memory, handles
    def m(): return S.run(['powershell','-NoProfile','Get-Process vilex | % { "$($_.Id) private $([int]($_.PrivateMemorySize64/1KB)) KB, working $([int]($_.WorkingSet64/1KB)) KB, handles $($_.HandleCount), threads $($_.Threads.Count), cpu $($_.CPU)" }'],stdout=S.PIPE).stdout.decode().strip()
    h=rich('Lau'); print('SUM before',m()); t=time.time()
    for r in range(3): many('RichEdit, long use %d'%r,grab,wipe,12,2)
    print('SUM after %d s'%(time.time()-t),m(),flush=True); close(h)
def tep():
    d=os.path.join(TMP,'thu muc'); shutil.rmtree(d,ignore_errors=True); os.makedirs(d); open(d+'\\zz.txt','w').close()
    old=windows(); pop('explorer /select,"'+d+'\\zz.txt"'); h=front(old,40); time.sleep(3)
    one(0x71,0); one(0x71,1); time.sleep(.8); keys('tieengs vieetj phaamr '.strip()); time.sleep(.4); shot('Explorer rename'); keys('\n'); time.sleep(1.5); rep('Explorer','rename a file',' '.join(os.listdir(d)),'tiếng việt phẩm.txt')
    combo('l'); time.sleep(.5); keys('phaamr quas '); time.sleep(.5); rep('Explorer','address box',grab(),'phẩm quá'); keys('!'); keys('!'); close(h)
    old=windows(); pop([r'C:\Windows\System32\notepad.exe']); h=front(old,40); time.sleep(3); keys('tooi '); combo('s'); time.sleep(3); combo('a'); setclip(d+'\\'); combo('v'); keys('cos phaamr quas.txt'); time.sleep(.8); shot('Save dialog'); keys('\n'); time.sleep(2); rep('Save dialog','file name',' '.join(sorted(os.listdir(d))),'có phẩm quá.txt tiếng việt phẩm.txt'); S.run('taskkill /f /im notepad.exe',shell=True,stdout=S.DEVNULL)
def tim():
    for w in ['phaamr quas ','tieengs vieetj ']:
        one(0x5B,0); one(0x5B,1); time.sleep(3); keys(w); time.sleep(1.5); shot('Start search'); rep('Start menu search',w.strip(),grab(),want(w)); keys('!'); keys('!'); time.sleep(1)
def cai():
    # install with the script of the README, then put this version over it, as an update does
    S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); time.sleep(1); s=os.path.abspath(os.path.join(HERE,'..','..','cai.ps1')); run=lambda e={}: S.run('type "'+s+'" | powershell -NoProfile -Command -',shell=True,env=dict(os.environ,**e),stdout=S.PIPE,stderr=S.STDOUT,timeout=120).stdout.decode('utf8','replace')
    exe=os.path.join(os.environ['LOCALAPPDATA'],r'Programs\Vilex\vilex.exe'); ver=lambda: S.run([exe,'--phien-ban'],stdout=S.PIPE).stdout.decode().strip()
    ls=lambda: S.run(['powershell','-NoProfile','(Get-Process vilex).Path; "run key: "+(Get-ItemProperty HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run).Vilex'],stdout=S.PIPE).stdout.decode().split('\r\n')
    print('   install',run()[-200:]); time.sleep(5); print('SUM installed',ver(),ls()); shot('Installed')
    import hashlib; d=os.path.join(TMP,'src'); os.makedirs(d,exist_ok=True); shutil.copy(VX,d+'/vilex-windows-x64.exe'); open(d+'/SHA256SUMS.txt','w',newline='\n').write(hashlib.sha256(open(VX,'rb').read()).hexdigest()+'  vilex-windows-x64.exe\n')
    srv=S.Popen([sys.executable,'-m','http.server','8123','--bind','127.0.0.1','-d',d],stdout=S.DEVNULL,stderr=S.DEVNULL); time.sleep(2); print('   update',run({'VILEX_NGUON':'http://127.0.0.1:8123'})[-200:]); time.sleep(5); print('SUM updated',ver(),ls()); keys('!'); h=rich('Cai'); keys(MAIN); time.sleep(.5); rep('After installing','typing',grab(),WMAIN); close(h)
    bad=open(d+'/SHA256SUMS.txt').read(); open(d+'/SHA256SUMS.txt','w').write('0'*64+bad[64:]); print('   damaged file',run({'VILEX_NGUON':'http://127.0.0.1:8123'})[-300:]); print('SUM after a damaged file',ver(),ls()); srv.kill()
    # the copy in another folder takes over
    m=os.path.join(TMP,'vilex-khac.exe'); shutil.copy(VX,m); S.Popen([m,'--an']); time.sleep(5); print('SUM another copy',S.run(['powershell','-NoProfile','(Get-CimInstance Win32_Process | ? Name -like "vilex*").ExecutablePath'],stdout=S.PIPE).stdout.decode().split())
def goiword():
    h=office('Word','WINWORD.EXE',['/q','/w']); L=lambda:(grab() or '').lower()
    rolls('Word',L,wipe); many('Word',L,wipe,30); S.run('taskkill /f /im WINWORD.EXE',shell=True,stdout=S.DEVNULL)
APPS.update({n:f for n,f in list(globals().items()) if callable(f)})
