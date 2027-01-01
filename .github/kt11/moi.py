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
    old=windows(); pop([r'C:\Windows\System32\notepad.exe']); h=front(old,40); time.sleep(3); keys('tooi '); combo('s'); time.sleep(3); combo('a'); setclip(d+'\\'); combo('v'); keys('cos phaamr quas.txt'); time.sleep(.8); shot('Save dialog'); keys('\n'); time.sleep(2); rep('Save dialog','file name',' '.join(sorted(os.listdir(d))),'có phẩm quas.txt tiếng việt phẩm.txt'); S.run('taskkill /f /im notepad.exe',shell=True,stdout=S.DEVNULL)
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

COMMON='them dung go cu la va co khong duoc nguoi trong cho nhung mot cac den voi hay thi ma'
VN='thêm dùng gõ cũ và là có không được người trong những một các đến với thì mà để về từ lên này đó khi bị tại sẽ đã đang rất nhiều cần làm việc xem hết trả lời mở đóng lưu tệp chạy lỗi sửa mới bạn tôi anh chị em nhà xe đường sách bàn ghế cơm nước mùa sông biển trời đất'.split()
def aw(x): return telex(unicodedata.normalize('NFC',x)).strip()
def compare(app,read,clean,rounds=2):
    # every word alone with Vilex, then the same characters without any Vilex: whose change is it
    res={}
    for who_ in ('Vilex','none'):
        if who_=='none': S.run('taskkill /f /im vilex.exe',shell=True,stdout=S.DEVNULL); time.sleep(1)
        bad={}
        for r in range(rounds):
            for i in range(0,len(VN),6):
                part=VN[i:i+6]; exp=' '.join(['nam']+part)+' '
                if who_=='Vilex': keys('nam '+' '.join(aw(x) for x in part)+' ',40); exp=want('nam '+' '.join(aw(x) for x in part)+' ')
                else:
                    for c in unicodedata.normalize('NFC',exp):
                        if c==' ' or ord(c)<128: key(c)
                        else: rawtext(c)
                        time.sleep(.04)
                time.sleep(.5); g=unicodedata.normalize('NFC',norm(read())).lower().split(); e=unicodedata.normalize('NFC',norm(exp)).lower().split()
                for a,x in zip(g,e):
                    if a!=x: bad[x+' -> '+a]=bad.get(x+' -> '+a,0)+1
                if len(g)!=len(e): bad['LEN '+' '.join(e)+' -> '+' '.join(g)]=1
                clean()
        res[who_]=bad; print(f'SUM {app} by {who_}, {rounds} times {len(VN)} words:',bad,flush=True)
def wordai():
    h=office('Word','WINWORD.EXE',['/q','/w']); keys(' ',300); time.sleep(3); wipe(); shot('Word before'); compare('Word',lambda:grab(),wipe); S.run('taskkill /f /im WINWORD.EXE',shell=True,stdout=S.DEVNULL)
def npai():
    old=windows(); pop(['notepad',txt('ai.txt')]); h=front(old,40); time.sleep(8); compare('Notepad 11',grab,wipe,2); shot('Notepad ai')
def np15():
    # is the garbled first sentence of the new Notepad from Vilex
    for r in range(4):
        old=windows(); pop(['notepad',txt('ng%d.txt'%r)]); h=front(old,40); time.sleep(2)
        for i in range(4):
            g0=[]; 
            for c in MAIN:
                key(c); time.sleep(.06)
                f=u.GetForegroundWindow()
                if f!=h: g0.append(c)
            time.sleep(.8); rep('Notepad 11',f'window {r} sentence {i} away {"".join(g0)}',grab(),WMAIN); wipe()
        S.run('taskkill /f /im Notepad.exe',shell=True,stdout=S.DEVNULL); time.sleep(2)
def shifts(app,cmd,wait):
    old=windows(); pop(cmd); h=front(old,40); time.sleep(wait); keys('! '); wipe(); n=0
    ws=['maf','laf','nhaf','baf','thaf','raf','caf','taf','haf','gaf','vaif','taif','saif','daif','ngaif','baif','maif','caif','haif','toif']
    for w in ws:
        keys('tooi '+w); time.sleep(.6); keys('\x03'); time.sleep(.8); n+=rep(app,'Shift once '+w,grab(),'tôi '+w); wipe()
    for i in range(10): keys('ddi hocj\x01\x01\x01\x02\x02\x02 baif '); time.sleep(.6); rep(app,'arrows there and back %d'%i,grab(),'đi học bài'); wipe()
    print('SUM shift',app,n,'of',len(ws),flush=True); close(h)
def shsub(): shifts('Sublime Text',[find(PF+r'\Sublime Text*\sublime_text.exe'),txt('ss.txt')],4)
def shnp(): shifts('Notepad',[r'C:\Windows\System32\notepad.exe',txt('sn.txt')],3)
def shrich(): h=rich('Sh'); close(h); shifts('RichEdit',ps('Sh2','Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="Sh2";$t=New-Object Windows.Forms.RichTextBox;$t.Dock="Fill";$f.Controls.Add($t);[void]$f.ShowDialog()'),2)
def doi2():
    # the window changes with a click, no Alt that would open a menu
    a=rich('A'); u.SetWindowPos(W.HWND(a),None,0,0,480,350,4); b=rich('B'); u.SetWindowPos(W.HWND(b),None,500,0,480,350,4); time.sleep(1)
    ga=lambda:click(a,400,250); gb=lambda:click(b,400,250)
    for w1,w2 in [('vie','etj '),('tie','engs '),('phaa','mr '),('ddu','wowcj ')]:
        gb(); wipe(); keys('abc '); ga(); wipe(); keys(w1); gb(); keys(w2); time.sleep(.4); g=grab(); ga(); x=grab(); ok=norm(g).startswith('abc ') and len(norm(g))>4; print('OK    |' if ok else 'WRONG |','RichEdit | window changes by a click inside',w1,'|',repr(x),repr(g),flush=True)
    close(a); close(b)
def tep2():
    d=os.path.join(TMP,'thu muc 2'); shutil.rmtree(d,ignore_errors=True); os.makedirs(d); open(d+'\\zz.txt','w').close()
    old=windows(); pop('explorer "'+d+'"'); h=front(old,40); time.sleep(12); r=W.RECT(); u.GetWindowRect(W.HWND(h),C.byref(r)); shot('Explorer open')
    for n,exp in [('tieengs vieetj phaamr','tiếng việt phẩm.txt'),('quas suwar looxi','quá sửa lỗi.txt')]:
        one(0x24,0); one(0x24,1); time.sleep(.3); key(' '); time.sleep(.3); one(0x71,0); one(0x71,1); time.sleep(.8); keys(n+'.' if 0 else n); time.sleep(.4); shot('Explorer rename'); keys('\n'); time.sleep(1.5); rep('Explorer','rename a file',' '.join(os.listdir(d)),exp)
    close(h)
def ime():
    # the Japanese and Chinese input methods of Windows
    c='$l=New-WinUserLanguageList en-US; $l.Add("ja-JP"); $l.Add("zh-Hans-CN"); $l.Add("ko-KR"); Set-WinUserLanguageList $l -Force; foreach($x in "ja-JP","zh-CN","ko-KR"){ (Add-WindowsCapability -Online -Name "Language.Basic~~~$x~0.0.1.0").RestartNeeded }; Get-WinUserLanguageList | % { $_.LanguageTag + " " + ($_.InputMethodTips -join ",") }'
    print(S.run(['powershell','-NoProfile',c],stdout=S.PIPE,stderr=S.STDOUT,timeout=900).stdout.decode('utf8','replace')[-700:]); time.sleep(5)
    h=rich('Ime'); th=u.GetWindowThreadProcessId(W.HWND(h),None)
    for i in range(5):
        now=(u.GetKeyboardLayout(th) or 0)&0xffffffff; keys('tooi ddi hocj '); time.sleep(.6); shot('IME %x %d'%(now,i)); print('   back layout %x'%now,repr(grab()) ); keys('!'); keys('!'); wipe()
        one(0x5B,0); key(' '); one(0x5B,1); time.sleep(2)
    close(h)
def suaweb():
    h=page('ce'); 
    for w,m,e in [('ru','awr ','rửa'),('tie','engs ','tiếng')]:
        keys(w); click(h,700,300); keys(m); time.sleep(.6); rep('Chrome ce','fix: click after '+w+', then '+m,settled(),e); wipe()

def bam(app,h,read,clean,at,line=True):
    # a click or End in a finished word, then more of it; and plain typing after a click must stay right
    U.update(slow=0)
    clk=lambda:click(h,*at)
    end=lambda:(one(0x23,0),one(0x23,1),time.sleep(.2))
    def t(name,f,exp):
        f(); time.sleep(.6); ok=rep(app,'fix: '+name,read(),exp); clean(); return ok
    n=0
    for w,m,e in [('ru','awr ','rửa'),('raast khos ru','awr ','rất khó rửa'),('tooi hoc','j ','tôi học'),('tieeng','s ','tiếng'),('dduong','f ','đường')]:
        n+=t('End after '+w,lambda:(keys(w),end(),keys(m)),e)
        if at: n+=t('click after '+w,lambda:(keys(w),clk(),keys(m)),e)
    if at:
        n+=t('click, then a new sentence',lambda:(keys('tooi '),clk(),keys(MAIN)),'tôi '+WMAIN)
        n+=t('click, then a new sentence, fast',lambda:(keys('tooi '),clk(),fast(MAIN)),'tôi '+WMAIN)
        n+=t('click, Backspace over the space, mark',lambda:(keys('tooi hoc '),clk(),keys('<j ')),'tôi học')
    n+=t('Home, then a new word',lambda:(keys('hocj '),keys('['),keys('tooi ')),'tôi học')
    n+=t('select all, type over',lambda:(keys('tooi ddi hocj '),combo('a'),keys('vaf ')),'và')
    def sel(): keys('tooi hocj'); one(0xA0,0); [(one(0x25,0),one(0x25,1),time.sleep(.03)) for _ in range(3)]; one(0xA0,1); time.sleep(.5); keys('ddi ')
    n+=t('type over a selected word',sel,'tôi đi')
    # how long the hook holds the first letter
    v=[]
    for i in range(8):
        keys('tooi '); (clk if at else end)(); s=time.perf_counter(); u.keybd_event(ord('D'),u.MapVirtualKeyW(ord('D'),0)&255,0,0); v.append((time.perf_counter()-s)*1000); u.keybd_event(ord('D'),0,2,0); time.sleep(.2); clean()
    print(f'SUM fix {app}: {n} right; first letter after a click held {sorted(v)[4]:.0f} ms, longest {max(v):.0f} ms',flush=True)
U={}
def accept():
    # the privacy page of a new Windows 11 lies over everything
    for i in range(3):
        u.SetCursorPos(int(u.GetSystemMetrics(0)*.846),int(u.GetSystemMetrics(1)*.8555)); time.sleep(.3); u.mouse_event(2,0,0,0,0); u.mouse_event(4,0,0,0,0); time.sleep(12)
    shot('after accept')
def alive(n): print('SUM alive after',n,S.run('tasklist',shell=True,stdout=S.PIPE).stdout.count(b'vilex.exe'),flush=True)
def bamrich():
    h=rich('Bam'); 
    keys('raast khos ru'); click(h,800,120); keys('awr '); time.sleep(.5); shot('SNAP'); wipe()
    bam('RichEdit',h,grab,wipe,(800,120)); close(h)
def bamweb(ff=False):
    for k in ('input','ce','pm','lexical','quill','slate'):
        h=page(k,ff); a=(200,60) if not ff else (200,110); bam(('Firefox ' if ff else 'Chrome ')+k,h,settled,wipe,a); shot('web '+k); S.run('taskkill /f /im '+('firefox.exe' if ff else 'chrome.exe'),shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL); time.sleep(2)
def bamff(): bamweb(True)
def bamnative():
    for n,c,w in [('WinForms TextBox',ps('b1','Add-Type -AssemblyName System.Windows.Forms;$f=New-Object Windows.Forms.Form;$f.Text="b1";$f.Width=900;$t=New-Object Windows.Forms.TextBox;$t.Multiline=$true;$t.Dock="Fill";$t.Add_KeyDown({if($_.Control -and $_.KeyCode -eq "A"){$t.SelectAll();$_.SuppressKeyPress=$true}});$f.Controls.Add($t);[void]$f.ShowDialog()'),1),('WPF TextBox',ps('b2','Add-Type -AssemblyName PresentationFramework;$w=New-Object Windows.Window;$w.Title="b2";$w.Width=900;$w.Height=300;$t=New-Object Windows.Controls.TextBox;$t.AcceptsReturn=$true;$w.Content=$t;$w.Add_ContentRendered({$t.Focus()});[void]$w.ShowDialog()'),1),('Notepad',['notepad',txt('b3.txt')],8)]:
        old=windows(); pop(c); h=front(old,40); time.sleep(w); bam(n,h,grab,wipe,(500,170)); shot('end '+n); close(h); S.run('taskkill /f /im notepad.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL)
def wpf():
    # the first corrections in a WPF window that just opened
    log=os.path.join(TMP,'vilex-first.txt'); U.update(slow=0); n=[0]*4
    for i in range(12):
        if os.path.exists(log): os.remove(log)
        old=windows(); pop(ps('b2','Add-Type -AssemblyName PresentationFramework;$w=New-Object Windows.Window;$w.Title="b2";$w.Width=900;$w.Height=300;$t=New-Object Windows.Controls.TextBox;$t.AcceptsReturn=$true;$w.Content=$t;$w.Add_ContentRendered({$t.Focus()});[void]$w.ShowDialog()')); h=front(old,40); time.sleep(1)
        for k in range(4):
            keys('ru'); (click(h,500,170) if k%2 else (one(0x23,0),one(0x23,1),time.sleep(.2))); keys('awr '); time.sleep(.6); g=norm(grab()); n[k]+=g=='rửa'; print('WPF',i,k,repr(g),flush=True); wipe()
        close(h); print('\\n'.join('LOG '+l for l in open(log,encoding='utf8').read().splitlines()[:26]) if os.path.exists(log) else 'no log',flush=True)
    print('SUM wpf right by place',n,'of 12',flush=True)
def bamcode():
    old=windows(); pop([PF+r'\Microsoft VS Code\Code.exe','--skip-welcome','--disable-workspace-trust','--user-data-dir',os.path.join(TMP,'vsb'),txt('b.txt')]); h=front(old,40); time.sleep(12); bam('VS Code',h,grab,wipe,None); S.run('taskkill /f /im Code.exe',shell=True,stdout=S.DEVNULL,stderr=S.DEVNULL)
    old=windows(); pop([PF+r'\Notepad++\notepad++.exe','-nosession','-multiInst',txt('b4.txt')]); h=front(old,40); time.sleep(3); bam('Notepad++',h,grab,wipe,(600,250)); close(h)
def bamword():
    h=office('Word','WINWORD.EXE',['/q','/w']); keys(' ',300); time.sleep(3); wipe(); L=lambda:(grab() or '').lower(); g=globals(); w0=g['WMAIN']; g['WMAIN']=w0.lower(); bam('Word',h,L,wipe,(720,360)); g['WMAIN']=w0; shot('Word end'); S.run('taskkill /f /im WINWORD.EXE',shell=True,stdout=S.DEVNULL)
def bamterm():
    # old text above, then End and Up in a console
    f=os.path.join(TMP,'bt.txt'); old=windows(); newcon(RAW+[f]); h=front(old,30); time.sleep(2)
    def r(): keys('\n'); time.sleep(.6); return open(f,encoding='utf8').read().rstrip('\n').split('\n')[-1] if os.path.exists(f) else 'NOFILE'
    keys('tooi hoc'); one(0x23,0); one(0x23,1); time.sleep(.2); keys('j '); rep('Console window','fix: End, then a mark',r(),'tôi học')
    for i in range(3): keys('tooi '); click(h,400,300); keys(MAIN); g=r(); print('   back console after a click',repr(g))
    close(h)
def luu():
    # Save dialog: a pasted folder, then a file name. Typed twice, then a click after the folder, then a name alone
    d=os.path.join(TMP,'thu muc'); shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
    old=windows(); pop(ps('Luu','Add-Type -AssemblyName System.Windows.Forms;$d=New-Object Windows.Forms.SaveFileDialog;$d.Title="Luu";if($d.ShowDialog() -eq "OK"){[IO.File]::WriteAllText($d.FileName,"x")}')); h=front(old,40); time.sleep(4); to(h); shot('Save dialog open')
    def r(): return grab()
    b=C.create_unicode_buffer(60); u.GetClassNameW(W.HWND(u.GetForegroundWindow()),b,60); print('   class',b.value,flush=True)
    for n,e in [('cos phaamr quas ','có phẩm quá'),('tieengs vieetj ','tiếng việt'),('config test ','config test')]:
        for how in ('paste','End'):
            combo('a'); setclip(d+'\\'); combo('v')
            if how=='End': one(0x23,0); one(0x23,1); time.sleep(.2)
            keys(n); time.sleep(.4); rep('Save dialog',how+', then '+n.strip(),r(),d+'\\'+e)
    combo('a'); keys('cos phaamr '); rep('Save dialog','name alone',r(),'có phẩm')
    combo('a'); keys('cos pha'); one(0x23,0); one(0x23,1); time.sleep(.2); keys('amr '); rep('Save dialog','End inside a word',r(),'có phẩm')
    shot('Save dialog end'); combo('a'); setclip(d+'\\'); combo('v'); keys('cos phaamr tieengs '); keys('<\n'); time.sleep(3); rep('Save dialog','saved file',' '.join(os.listdir(d)),'có phẩm tiếng'); S.run('taskkill /f /im notepad.exe',shell=True,stdout=S.DEVNULL)
PROBE=r"""Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$A=[Windows.Automation.AutomationElement]; $TU=[Windows.Automation.Text.TextUnit]::Character
$e=$A::FocusedElement; $c=$e.Current; "EL name=[$($c.Name)] class=[$($c.ClassName)] type=$($c.ControlType.ProgrammaticName) id=[$($c.AutomationId)] frame=$($c.FrameworkId)"
$p=$null; if($e.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern,[ref]$p)){"VALUE [$($p.Current.Value)] ro=$($p.Current.IsReadOnly)"}
$t=$null; if($e.TryGetCurrentPattern([Windows.Automation.TextPattern]::Pattern,[ref]$t)){ "DOC [$($t.DocumentRange.GetText(300))]"
 foreach($s in $t.GetSelection()){ "SEL [$($s.GetText(100))]"; $r=$s.Clone(); [void]$r.MoveEndpointByUnit('Start',$TU,-64); "BEFORE [$($r.GetText(100))]"; $r=$s.Clone(); [void]$r.MoveEndpointByUnit('End',$TU,16); "AFTER [$($r.GetText(100))]"; "INDOC start=$($s.CompareEndpoints('Start',$t.DocumentRange,'Start')) end=$($s.CompareEndpoints('End',$t.DocumentRange,'End'))" } } else {"NO TEXT PATTERN"}
"""
def probe(n):
    f=os.path.join(TMP,'probe.ps1'); open(f,'w',encoding='utf-8-sig').write("[Console]::OutputEncoding=[Text.Encoding]::UTF8\n"+PROBE)
    r=S.run(['powershell','-NoProfile','-ExecutionPolicy','Bypass','-File',f],stdout=S.PIPE,stderr=S.STDOUT,creationflags=0x08000000).stdout.decode('utf8','replace')
    for l in r.splitlines(): print('PROBE',n,'|',l,flush=True)
def dump():
    old=windows(); pop([PF+r'\Microsoft VS Code\Code.exe','--skip-welcome','--disable-workspace-trust','--user-data-dir',os.path.join(TMP,'vsd'),txt('d.txt')]); h=front(old,40); time.sleep(12); probe('empty')
    keys('tooi gaf'); time.sleep(.6); probe('typed'); keys(' hocj baif\n'); keys('dongf hai'); time.sleep(.5); probe('two lines'); one(0x26,0); one(0x26,1); time.sleep(.4); probe('Up'); combo('a'); time.sleep(.3); probe('select all'); one(0x24,0); one(0x24,1); time.sleep(.3); probe('Home'); combo('f'); time.sleep(1); probe('find box'); keys('hocj'); time.sleep(.4); probe('find typed'); keys('!'); shot('dump')
    for w in ('tooi gaf','tooi maax'):
        wipe(); keys(w+' '); time.sleep(.5); print('AFTER WIPE',w,repr(grab()),flush=True)
APPS.update({n:f for n,f in list(globals().items()) if callable(f)})
