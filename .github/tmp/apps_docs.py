def rd(f):
    try: return open(f).read()
    except FileNotFoundError: return 'NOFILE'
def ed(app,cmd,save,wait=5,insert='i',normal=True):
    f=f'/tmp/kt/ed-{app.split()[0]}.txt'
    open(f,'w').write('mot\nhai\nba\n'); p=start(cmd+' '+f,wait)
    def nav(x): sh('ibus engine xkb:us::eng'); time.sleep(.3); keys(x); time.sleep(.3); sh('ibus engine vilex'); time.sleep(.3)
    if insert: keys('O') if False else sh('xdotool key Shift+o'); time.sleep(.3)
    keys(MAIN); time.sleep(.5); fast(MAIN); time.sleep(.5); save(); time.sleep(.6); g=rd(f).split('\n')
    rep(app,'chen chu',g[0] if insert else rd(f)[:len(want(MAIN))*2],want(MAIN)*2)
    sh(f'import -window root /tmp/kt/{app.split()[0]}-end.png')
    if normal:
        keys('jdd'); time.sleep(.5); sh(f'import -window root /tmp/kt/{app.split()[0]}-normal.png'); save(); time.sleep(.5); g=rd(f).split('\n'); print(('OK   ' if 'mot' not in g else 'WRONG')+f' | {app} | che do lenh jdd xoa dong | {g}',flush=True)
    stop(p)
def vsave(): sh('xdotool key Escape; sleep .3; xdotool key colon'); sh('ibus engine xkb:us::eng; sleep .2; xdotool key w Return; sleep .3; ibus engine vilex')
def esave(): sh('xdotool key ctrl+x ctrl+s')
def tmux():
    term('tmux trong xterm','xterm -e tmux -L t%s new'%D[1:],4)
def jup():
    env['HOME_J']='1'; S.run('mkdir -p /tmp/kt/nb',shell=True); open('/tmp/kt/nb/a.ipynb','w').write(json.dumps({'cells':[{'cell_type':'markdown','id':'a1','metadata':{},'source':''}],'metadata':{},'nbformat':4,'nbformat_minor':5}))
    j=start(f'jupyter lab --allow-root --no-browser --ip=127.0.0.1 --port=88{D[1:]} --IdentityProvider.token= --notebook-dir=/tmp/kt/nb',8)
    p=start(f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}ej --disable-gpu --password-store=basic "http://127.0.0.1:88{D[1:]}/lab/tree/a.ipynb"',18)
    keys('\n'); time.sleep(.5); keys(MAIN); fast(MAIN); time.sleep(.5); sh('import -window root /tmp/kt/jup-end.png'); combo('ctrl+a'); combo('ctrl+c'); rep('JupyterLab','o ghi chu',clip(),want(MAIN)*2); stop(p); stop(j)
def swing():
    open('/tmp/kt/Sw.java','w').write('import javax.swing.*;public class Sw{public static void main(String[] a){SwingUtilities.invokeLater(()->{JFrame f=new JFrame("swing");f.add(new JScrollPane(new JTextArea(10,60)));f.pack();f.setDefaultCloseOperation(3);f.setVisible(true);});}}')
    native('Java-Swing (nen tang JetBrains)','java /tmp/kt/Sw.java',6)
def codeterm():
    open('/tmp/kt/ct.sh','w').write('#!/bin/sh\nexec cat > /tmp/kt/ct.txt\n'); os.chmod('/tmp/kt/ct.sh',0o755)
    os.makedirs(P+'ct/User',exist_ok=True); open(P+'ct/User/settings.json','w').write(json.dumps({'terminal.integrated.profiles.linux':{'c':{'path':'/tmp/kt/ct.sh'}},'terminal.integrated.defaultProfile.linux':'c'}))
    p=start(f'code --no-sandbox --user-data-dir {P}ct --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/k.txt',14)
    sh('xdotool key ctrl+grave'); time.sleep(4); sh('import -window root /tmp/kt/codeterm.png')
    for n,f in [('thuong',keys),('nhanh 8ms',fast)]: f(MAIN); keys('\n'); time.sleep(.8); rep('VS Code terminal',n,rd('/tmp/kt/ct.txt').rstrip('\n').split('\n')[-1],want(MAIN))
    stop(p)
P=f'/tmp/kt/prof{D[1:]}'
def vimcmd(app,cmd):
    f='/tmp/kt/vc.txt'
    for c,exp in [('dd','hai ba\nbon\n'),('x','ot nam\nhai ba\nbon\n'),('dw','nam\nhai ba\nbon\n'),('jdd','mot nam\nbon\n'),('ofoo','mot nam\nfoo\nhai ba\nbon\n'),('iddi ','đi mot nam\nhai ba\nbon\n'),('atooi ','mtôi ot nam\nhai ba\nbon\n'),('otooi ','mot nam\ntôi \nhai ba\nbon\n'),('cwtooi ','tôi  nam\nhai ba\nbon\n')]:
        open(f,'w').write('mot nam\nhai ba\nbon\n'); p=start(cmd+' '+f,3); keys(c,150); time.sleep(.5)
        if c in('dd','x'): sh(f'import -window root /tmp/kt/vc-{c}.png')
        sh('xdotool key Escape; sleep .3'); sh('ibus engine xkb:us::eng; sleep .3; xdotool key colon w q Return; sleep .4; ibus engine vilex; sleep .3'); g=rd(f); print('OK   ' if g==exp else 'WRONG','|',app,'|',c,'|',repr(g),flush=True); stop(p)
def esc(app,cmd,wait=4):
    # insert mode, type a word, leave at once
    f='/tmp/kt/esc%s.txt'%D[1:]
    for c,exp in [('hocj',' học'),('hocj baif',' học bài'),('data','data'),('foo','foo'),('git','git')]:
        for ms in (60,8):
            open(f,'w').write(''); p=start(cmd+' '+f,wait); sh('xdotool key i'); time.sleep(.3)
            if exp[0]==' ': sh('xdotool key space'); time.sleep(.3)
            if ms==60: keys(c)
            else: fast(c)
            time.sleep(.3); sh('xdotool key Escape; sleep .4'); sh('ibus engine xkb:us::eng; sleep .3; xdotool key colon w q Return; sleep .4; ibus engine vilex; sleep .3'); g=rd(f).rstrip('\n'); print('OK   ' if g==exp else 'WRONG','|',app,'| i',c,ms,'Esc |',repr(g),'want',repr(exp),flush=True); stop(p)
def tsx():
    f='/tmp/kt/scr.txt'
    for app,cmd in [('alacritty','alacritty -e'),('konsole','konsole -e'),('xterm','xterm -e')]:
        for c in ['i','i d','data','hocj']:
            if os.path.exists(f): os.remove(f)
            p=start(cmd+' script -q -c "sh -c \'stty raw -echo; cat -v > /tmp/kt/raw%s.txt\'" /dev/null'%D[1:],3)
            for ch in c: keys(ch,250)
            a=rd('/tmp/kt/raw%s.txt'%D[1:]); keys(' '); time.sleep(.4); print('   ',app,'|',repr(c),'| truoc dau cach',repr(a),'| sau',repr(rd('/tmp/kt/raw%s.txt'%D[1:])),flush=True); stop(p)
def late(app,cmd,wait):
    p=start(cmd,wait); keys(MAIN); time.sleep(.5); keys(']'); combo('ctrl+a'); combo('ctrl+c'); rep(app,f'cho {wait}s',clip(),want(MAIN)); stop(p)
def web2(app,cmd,wait):
    U=f'http://127.0.0.1:80{D[1:]}/index.html?k='; p=start(f'{cmd} "{U}input"',wait)
    keys(MAIN); rep(app,'lan mo dau',state().get('text',''),want(MAIN)); sh(f'import -window root /tmp/kt/web2-{app.split()[0]}.png')
    for k in ['trim','ce','pm','quill','cm','input']:
        combo('ctrl+l'); fastraw(U+k); keys('\n'); time.sleep(3); keys(MAIN); d=state(); rep(app,k+' ?'+str(d.get('kind')),d.get('text',''),want(MAIN))
    stop(p)
APPS={
'ep2':lambda:web2('GNOME Web','epiphany',10),
'tsx':tsx,'tx1':lambda:(late('TeXstudio','texstudio --no-session /tmp/kt/t.tex',8),late('TeXstudio','texstudio --no-session /tmp/kt/t.tex',20)),
'gv':lambda:vimcmd('gvim','gvim -f -u NONE'),
'vk':lambda:vimcmd('vim konsole','konsole -e vim -u NONE'),
'esc1':lambda:esc('vim xterm','xterm -e vim -u NONE',2),'esc2':lambda:esc('vim konsole','konsole -e vim -u NONE'),'esc3':lambda:esc('vim alacritty','alacritty -e vim -u NONE',3),'esc4':lambda:esc('vim xfce4-terminal','xfce4-terminal --disable-server -x vim -u NONE',3),'esc5':lambda:esc('gvim','gvim -f -u NONE',3),
'vimcmd':lambda:vimcmd('vim trong xterm','xterm -e vim -u NONE'),
'vim':lambda:ed('vim-xterm','xterm -e vim -u NONE',vsave),
'nvim':lambda:ed('nvim-konsole','konsole -e nvim -u NONE',vsave),
'gvim':lambda:ed('gvim','gvim -f -u NONE',vsave),
'emacs':lambda:ed('emacs-GUI','emacs -Q',esave,7,None,False),
'emacsnw':lambda:ed('emacs-xterm','xterm -e emacs -nw -Q',esave,6,None,False),
'tmux':tmux,'jup':jup,'swing':swing,'codeterm':codeterm,
'kitty':lambda:term('kitty','GLFW_IM_MODULE=ibus kitty',6),
'kitty0':lambda:term('kitty-macdinh (khong dat bien)','kitty',6),
'alacritty':lambda:term('alacritty','alacritty -e',6),
'texstudio':lambda:native('TeXstudio','texstudio --no-session /tmp/kt/t.tex',8),
'mousepad':lambda:native('mousepad (GTK3)','mousepad',3),
'gedit':lambda:native('gedit (GTK3)','gedit',4),
'gte':lambda:native('gnome-text-editor (GTK4)','gnome-text-editor',4),
'kate':lambda:native('kate (Qt5)','kate -n -b /tmp/kt/k.txt',6),
'featherpad':lambda:native('featherpad (Qt6)','featherpad',4),
'geany':lambda:native('geany (Scintilla)','geany -i',4),
'writer':lambda:native('LibreOffice Writer','soffice --norestore --nologo --writer',16),
'gvimold':lambda:native('gvim','gvim -c "startinsert"',4,read=lambda:(sh('xdotool key Escape; sleep .2; xdotool type ":w! /tmp/kt/gv.txt"; xdotool key Return; sleep .4; xdotool key g g d G i'),open('/tmp/kt/gv.txt').read())[1],clear=None),
'code':lambda:native('VS Code (Electron)',f'code --no-sandbox --user-data-dir {P}code --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/note{D[1:]}.txt',14),
'xterm':lambda:term('xterm (XIM)','xterm -e'),
'konsole':lambda:term('konsole (Qt5)','konsole -e',5),
'gterm':lambda:term('xfce4-terminal (VTE)','xfce4-terminal --disable-server -x',5),
'chromium':lambda:browser('Chromium',f'/opt/pw-browsers/chromium --no-sandbox --no-first-run --user-data-dir={P}cr --disable-gpu --password-store=basic',6),
'chrome':lambda:browser('Chrome',f'google-chrome --no-first-run --no-default-browser-check --user-data-dir={P}gc --disable-gpu --password-store=basic',9),
'edge':lambda:browser('Edge',f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}ed --disable-gpu --password-store=basic',8),
'firefox':lambda:(os.makedirs(P+'ff',exist_ok=True),open(P+'ff/user.js','w').write('user_pref("browser.aboutwelcome.enabled",false);user_pref("datareporting.policy.dataSubmissionEnabled",false);user_pref("browser.shell.checkDefaultBrowser",false);user_pref("termsofuse.bypassNotification",true);user_pref("browser.startup.homepage_override.mstone","ignore");'),browser('Firefox',('/opt/fx/bin/FirefoxApp/firefox' if os.path.exists('/opt/fx') else 'firefox')+f' --profile {P}ff',9)),
'epiphany':lambda:browser('GNOME Web (WebKitGTK)','epiphany',7),
'falkon':lambda:browser('Falkon (QtWebEngine)','falkon --no-sandbox',7),
'qtest':lambda:qtest(),
'fx0':lambda:fx0(),
}
def qtest():
    p=start(f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}eq --disable-gpu --password-store=basic "http://127.0.0.1:80{D[1:]}/index.html?k=input"',8)
    for k in ['quill','slate','cm']:
        combo('ctrl+l'); fastraw(f'http://127.0.0.1:80{D[1:]}/index.html?k={k}'); keys('\n'); time.sleep(2)
        keys('ddi hocj '); time.sleep(1.5); a=state(); print(k,'A |',repr(a['text']),a['log'][-14:],flush=True)
        keys('tieengs '); time.sleep(1.5); a=state(); print(k,'B |',repr(a['text']),flush=True)
        keys('vieet'); time.sleep(1.5); a=state(); print(k,'C |',repr(a['text']),flush=True)
        sh(f'import -window root /tmp/kt/q-{k}.png')
    stop(p)
def fx0():
    p=start(f'/opt/fx/bin/FirefoxApp/firefox --no-remote --profile {P}f0 "http://127.0.0.1:80{D[1:]}/index.html?k=input"',14); sh('import -window root /tmp/kt/fx0.png'); print('w |',wins()); stop(p)

def docurl(): return open(os.path.join(os.environ['RUNNER_TEMP'],'link.txt')).read().strip()
def gdoc(app,cmd,wait=25):
    native(app,cmd,wait,pre=lambda:(combo('ctrl+a'),combo('BackSpace')))
if which[0]=='gchrome': gdoc('Chrome Google Docs',f"google-chrome --user-data-dir=/tmp/kt/gc --no-first-run --no-default-browser-check --password-store=basic --app='{docurl()}'")
if 'gfirefox' in which:
    os.makedirs('/tmp/kt/gf',exist_ok=True); open('/tmp/kt/gf/user.js','w').write('user_pref("browser.aboutwelcome.enabled",false);user_pref("datareporting.policy.dataSubmissionEnabled",false);user_pref("browser.shell.checkDefaultBrowser",false);user_pref("termsofuse.bypassNotification",true);')
    gdoc('Firefox Google Docs',f"firefox --profile /tmp/kt/gf '{docurl()}'",30)
