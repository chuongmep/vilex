VMAIN='To6i d9ang go4 tie6ng1 vie6t5 pha6m3 qua1 su7a3 lo6i4 va2 d9i ho5c '
SY={'\x01':'Left','\x02':'Right','"':'quotedbl','#':'numbersign','(':'parenleft',')':'parenright','=':'equal',"'":'apostrophe',':':'colon','{':'braceleft','}':'braceright','.':'period',';':'semicolon','_':'underscore'}
def k2(s,ms=60):
    for c in s:
        if c in SY: sh('xdotool key '+SY[c]); time.sleep(ms/1000)
        else: keys(c,ms)
def flat(s): return ''.join((s or '').split())
def lib(app,cmd,wait,code=None):
    p=start(cmd,wait); sh(f'import -window root /tmp/kt/L-{app.split()[0]}{D[1:]}.png')
    def r(): combo('ctrl+a'); combo('ctrl+c'); return clip()
    def w(): combo('ctrl+a'); combo('BackSpace')
    keys(MAIN); time.sleep(.6); rep(app,'telex',r(),want(MAIN)); w()
    keys(VMAIN); time.sleep(.6); rep(app,'vni',r(),want(VMAIN)); w()
    fast(VMAIN); time.sleep(.8); rep(app,'vni fast',r(),want(VMAIN)); w()
    k2('va\x01\x02f '); time.sleep(.5); rep(app,'arrow keys inside a word, then its mark',r(),'và'); w()
    keys('tooi choi'); time.sleep(.7); sh('xdotool key Shift_L; sleep .15; xdotool key Shift_L'); time.sleep(.7); keys(' '); rep(app,'Shift twice after a word',r(),'tôi choi'); w()
    sh('xdotool key Caps_Lock; sleep .2; xdotool key --delay 60 v i e e t j space n a m space; xdotool key Caps_Lock'); time.sleep(.5); rep(app,'Caps Lock',r(),'VIỆT NAM'); w()
    if code:
        L=['# ddaay laf ghi chus','title = "tieengs vieetj"','print(title)',"name = {'teen': 'Vieetj Nam'}"]
        for l in L: k2(l+'\n'); time.sleep(.3)
        g=r(); rep(app,'python code with auto close',flat(g),flat(''.join(want(l) for l in L))); w()
        # suggestions while typing, and Tab
        k2('title_long_name = 1\n'); k2('titl'); time.sleep(1.5); sh(f'import -window root /tmp/kt/sug-{app.split()[0]}{D[1:]}.png'); keys('\n'); time.sleep(.5); rep(app,'Enter takes a suggestion',flat(r()),'title_long_name=1title_long_name'); w()
    stop(p)
def tui():
    import pyte
    sg=pyte.Screen.select_graphic_rendition; pyte.Screen.select_graphic_rendition=lambda s,*a,**k: sg(s,*a)
    for n in ['claude','codex','gemini','opencode','python','node','bash','zsh']:
        for f in ('/tmp/rec.out','/tmp/rec.in'):
            if os.path.exists(f): os.remove(f)
        p=start('xterm -fa Mono -geometry 130x45 -e python3 /tmp/w/kt/rec.py '+n,12 if n in('claude','codex','gemini','opencode') else 3)
        def screen(): c,l=json.load(open('/tmp/rec.size')); s=pyte.Screen(c,l); pyte.ByteStream(s).feed(open('/tmp/rec.out','rb').read()); return '\n'.join(x.rstrip() for x in s.display)
        if 'trust this' in screen(): sh('xdotool key Down Return'); time.sleep(4)
        for s,f in [(MAIN,keys),(MAIN,fast),(VMAIN,keys)]: f(s); time.sleep(1)
        g=screen(); c=flat(g).count(flat(want(MAIN))); print(('OK   ' if c>=3 else 'WRONG')+' | '+n+' in xterm | telex, fast, vni | '+('' if c>=3 else repr([l for l in g.split('\n') if l.strip()][-9:])),flush=True)
        sh(f'import -window root /tmp/kt/tui-{n}.png'); stop(p); sh('pkill -9 -f rec.py')
def sug():
    # is the list of suggestions there while a word is being typed, with and without Vilex
    for app,cmd,wait in [('VS Code',f'code --no-sandbox --user-data-dir {P}l --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/l{D[1:]}.py',12),('Kate','kate -n -b /tmp/kt/lk.py',6)]:
        p=start(cmd,wait)
        for e in ['vilex','xkb:us::eng']:
            sh('ibus engine '+e); time.sleep(.5); k2('title_long_name = 1\n'); k2('titl'); time.sleep(2); sh(f'import -window root /tmp/kt/sug-{app[:2]}-{e[:3]}.png'); keys('\n'); time.sleep(.5); combo('ctrl+a'); combo('ctrl+c'); print('OK    |',app,'|',e,'|',repr(clip()),flush=True); combo('BackSpace')
        stop(p)
APPS.update({'sug':sug});APPS.update({'l_code':lambda:lib('VS Code',f'code --no-sandbox --user-data-dir {P}l --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/l{D[1:]}.py',12,1),'l_kate':lambda:lib('Kate','kate -n -b /tmp/kt/lk.py',6,1),'l_mouse':lambda:lib('Mousepad','mousepad',3),'l_geany':lambda:lib('Geany','geany -i /tmp/kt/lg.py',4,1),'tui':tui})
def one():
    # programs in the terminal that act on a single key
    os.system('seq 1 500 > /tmp/kt/seq.txt')
    T={'less':('less /tmp/kt/seq.txt','q'),'top':('top','q'),'man':('man bash','q'),'git add -p style [y/n] one key':('bash -c "read -n1 x; echo done"','y'),'fzf':(None,None)}
    for n,(c,k) in list(T.items())[:4]:
        for e in ['vilex','xkb:us::eng']:
            sh('ibus engine '+e); p=start(f'xterm -e {c}',2.5); keys(k); time.sleep(1.5); left='xterm' in sh("xdotool search --onlyvisible --class xterm && echo xterm"); print(('WRONG' if left else 'OK   ')+f' | {n} | press {k} with {e} | '+('still open' if left else 'acted at once'),flush=True); stop(p)
    sh('ibus engine vilex')
def one2():
    os.system('seq 1 500 > /tmp/kt/seq.txt')
    for app,cmd in [('konsole','konsole -e'),('kitty','GLFW_IM_MODULE=ibus kitty'),('alacritty','alacritty -e'),('xfce4-terminal','xfce4-terminal --disable-server -x')]:
        for n,c,k in [('less','less /tmp/kt/seq.txt','q'),('top','top','q'),('read -n1','bash -c "read -n1 x"','y')]:
            p=start(cmd+' '+c,4); keys(k); time.sleep(1.5); left=p.poll() is None; print(('WRONG' if left else 'OK   ')+f' | {app} | {n} | {k}',flush=True); stop(p)
APPS['one2']=one2
APPS['one']=one
def rapid():
    # 40 words at full speed, 5 times, to see whether a letter is ever lost
    p=start('mousepad',3); n=0
    for i in range(5):
        fast(MAIN*4); time.sleep(1); combo('ctrl+a'); combo('ctrl+c'); n+=clip().rstrip()==want(MAIN*4).rstrip(); combo('BackSpace')
    print(('OK   ' if n==5 else 'WRONG'),'| Mousepad | 44 words in a burst |',n,'of 5',flush=True); stop(p)
def focus():
    # the word still being written when the window changes
    f='/tmp/kt/f.txt'
    for app,cmd,w in [('Mousepad','mousepad',3),('VS Code',f'code --no-sandbox --user-data-dir {P}f --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/f{D[1:]}.py',12),('Kate','kate -n -b /tmp/kt/fk.py',6),('Chromium','/opt/pw-browsers/chromium --no-sandbox --no-first-run --user-data-dir='+P+'fc --disable-gpu --password-store=basic "http://127.0.0.1:80%s/index.html?k=input"'%D[1:],7)]:
        p=start(cmd,w); a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); x=start('xterm',2); sh('xdotool windowactivate '+a); time.sleep(1); g=None
        combo('ctrl+a'); combo('ctrl+c'); g=clip(); rep(app,'word left behind when another window opens',g,'tôi học'); stop(x); stop(p)
def undo():
    for app,cmd,w in [('Mousepad','mousepad',3),('Kate','kate -n -b /tmp/kt/fk2.py',6)]:
        p=start(cmd,w); keys('tooi hocj baif '); combo('ctrl+z'); combo('ctrl+z'); combo('ctrl+z'); combo('ctrl+a'); combo('ctrl+c'); print('INFO  |',app,'| after Ctrl+Z x3 |',repr(clip()),flush=True); stop(p)
APPS.update(rapid=rapid,focus=focus,undo=undo)
def focus2():
    f='/tmp/kt/fk.py'
    for e in ['vilex','Unikey']:
        for i in range(2):
            open(f,'w').close(); p=start('kate -n -b '+f,6); a=sh('xdotool getactivewindow').strip(); sh('ibus engine '+e); keys('tooi hocj'); sh(f'import -window root /tmp/kt/fo-{e}-1.png'); x=start('xterm',2); sh('xdotool windowactivate '+a); time.sleep(1); sh(f'import -window root /tmp/kt/fo-{e}-2.png'); sh('xdotool key ctrl+s'); time.sleep(1); print('INFO  | Kate |',e,'|',repr(open(f).read()),flush=True); stop(x); stop(p)
def focus3():
    p=start(f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}e3 --disable-gpu --password-store=basic "http://127.0.0.1:80{D[1:]}/index.html?k=input"',9)
    for e in ['vilex','Unikey']:
        for k in ['input','pm','quill']:
            combo('ctrl+l'); fastraw(f'http://127.0.0.1:80{D[1:]}/index.html?k={k}'); keys('\n'); time.sleep(2); sh('ibus engine '+e); a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); x=start('xterm',2); sh('xdotool windowactivate '+a); time.sleep(.5); print('INFO  | Edge |',e,k,'|',repr(state().get('text')),flush=True); stop(x)
    stop(p)
APPS.update(focus2=focus2,focus3=focus3)
def click():
    # a click in the same box while a word is being written, then what is left
    L=[('Kate','kate -n -b /tmp/kt/ck.py',6),('Mousepad','mousepad',3),('Geany','geany -i /tmp/kt/cg.py',4),('VS Code',f'code --no-sandbox --user-data-dir {P}c --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/cc{D[1:]}.py',12)]
    for app,cmd,w in L:
        for e in ['vilex','Unikey']:
            open('/tmp/kt/ck.py','w').close(); p=start(cmd,w); sh('ibus engine '+e); keys('mot hai\nba bon\ntooi hocj'); time.sleep(.4)
            g=sh('xdotool getactivewindow getwindowgeometry --shell'); v=dict(l.split('=') for l in g.split() if '=' in l); x=int(v['X'])+int(v['WIDTH'])//2; y=int(v['Y'])+int(v['HEIGHT'])//2
            sh(f'xdotool mousemove {x} {y} click 1'); time.sleep(.8); combo('ctrl+a'); combo('ctrl+c'); print('INFO  |',app,'|',e,'|',repr(clip()),flush=True); combo('BackSpace'); stop(p)
def click2():
    p=start(f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}e4 --disable-gpu --password-store=basic "http://127.0.0.1:80{D[1:]}/index.html?k=input"',9)
    for e in ['vilex','Unikey']:
        for k in ['input','ce','pm','lexical','quill','slate','cm']:
            combo('ctrl+l'); fastraw(f'http://127.0.0.1:80{D[1:]}/index.html?k={k}'); keys('\n'); time.sleep(2); sh('ibus engine '+e); a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); time.sleep(.3); sh('xdotool mousemove 640 800 click 1'); time.sleep(.6); t1=state().get('text')
            print('INFO  | Edge click outside |',e,k,'|',repr(t1),flush=True)
    stop(p)
def konsole():
    # leaving a Qt terminal while a word is being written
    for e in ['vilex','Unikey']:
        f='/tmp/kt/ko.txt'; open('/tmp/kt/cat.sh','w').write('#!/bin/sh\nexec cat > "$1"\n'); p=start('konsole -e sh /tmp/kt/cat.sh '+f,5); sh('ibus engine '+e); a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); x=start('xterm',2); sh('xdotool windowactivate '+a); time.sleep(.6); sh('ibus engine '+e); keys('\n'); time.sleep(.5); print('INFO  | Konsole |',e,'|',repr(open(f).read()),flush=True); stop(x); stop(p)
APPS.update(click=click,click2=click2,konsole=konsole)
def qt6():
    for e in ['vilex','Unikey']:
        for act in ['switch','click']:
            p=start('featherpad',4); sh('ibus engine '+e); a=sh('xdotool getactivewindow').strip(); keys('tooi hocj')
            if act=='switch': x=start('xterm',2); sh('xdotool windowactivate '+a); time.sleep(.6); stop(x)
            else:
                v=dict(l.split('=') for l in sh('xdotool getactivewindow getwindowgeometry --shell').split() if '=' in l); sh(f"xdotool mousemove {int(v['X'])+int(v['WIDTH'])//2} {int(v['Y'])+int(v['HEIGHT'])//2} click 1"); time.sleep(.6)
            combo('ctrl+a'); combo('ctrl+c'); print('INFO  | FeatherPad Qt6 |',e,act,'|',repr(clip()),flush=True); stop(p)
def pmsw():
    p=start(f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}e5 --disable-gpu --password-store=basic "http://127.0.0.1:80{D[1:]}/index.html?k=input"',9)
    for e in ['vilex','Unikey']*2:
        for k in ['pm','ce','lexical','slate']:
            combo('ctrl+l'); fastraw(f'http://127.0.0.1:80{D[1:]}/index.html?k={k}'); keys('\n'); time.sleep(2); sh('ibus engine '+e); a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); x=start('xterm',1.5); t0=state().get('text'); sh('xdotool windowactivate '+a); time.sleep(.5); print('INFO  | Edge switch |',e,k,'|',repr(t0),repr(state().get('text')),flush=True); stop(x)
    stop(p)
APPS.update(qt6=qt6,pmsw=pmsw)
def fixtry():
    for app,cmd,w in [('Kate','kate -n -b /tmp/kt/ck2.py',6),('Mousepad','mousepad',3),('FeatherPad','featherpad',4)]:
        for act in ['switch','click']:
            open('/tmp/kt/ck2.py','w').close(); p=start(cmd,w); sh('ibus engine vilex'); a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); time.sleep(.3)
            if act=='switch': x=start('xterm',2); sh('xdotool windowactivate '+a); time.sleep(.6); stop(x)
            else:
                v=dict(l.split('=') for l in sh('xdotool getactivewindow getwindowgeometry --shell').split() if '=' in l); sh(f"xdotool mousemove {int(v['X'])+int(v['WIDTH'])//2} {int(v['Y'])+int(v['HEIGHT'])//2} click 1"); time.sleep(.6)
            combo('ctrl+a'); combo('ctrl+c'); print('INFO  | thu sua |',app,act,'|',repr(clip()),flush=True); combo('BackSpace'); stop(p)
APPS['fixtry']=fixtry

def nv():
    # everything about one native app: typing, arrows, click, switching windows
    L={'Mousepad':('mousepad',3),'Geany':('geany -i /tmp/kt/nv%s.py'%D[1:],4),'Kate':('kate -n -b /tmp/kt/nv%s.py'%D[1:],6),'FeatherPad':('featherpad',4),'Text Editor':('gnome-text-editor /tmp/kt/nv%s.py'%D[1:],5),'TeXstudio':('texstudio --no-session /tmp/kt/nv%s.tex'%D[1:],20)}
    for app in os.environ.get('NV','').split(','):
        cmd,w=L[app]; open('/tmp/kt/nv%s.py'%D[1:],'w').close(); open('/tmp/kt/nv%s.tex'%D[1:],'w').close(); p=start(cmd,w)
        def r(): time.sleep(.3); combo('ctrl+a'); combo('ctrl+c'); return clip()
        def wipe(): combo('ctrl+a'); combo('BackSpace')
        for n,s,f in [('telex',MAIN,keys),('nhanh',MAIN*3,fast),('vni nhanh',VMAIN*2,fast)]: f(s); time.sleep(.6); rep(app,n,r(),want(s)); wipe()
        keys('tooi ddif<<ddi hocj<<oc '); rep(app,'xoa lui',r(),'tôi đi hoc'); wipe()
        fast('tooi ddif<<ddi hocj<<oc ho <<c '); time.sleep(.4); rep(app,'xoa lui nhanh',r(),'tôi đi hoc hc'); wipe()
        k2('va\x01\x02f '); rep(app,'phim mui ten',r(),'và'); wipe()
        k2('hocj baif\x01\x01\x01\x01\x01f '); rep(app,'sua tu cu',r(),r()); wipe()
        a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); x=start('xterm',2); stop(x); sh('xdotool windowactivate '+a); time.sleep(.6); rep(app,'chuyen cua so',r(),'tôi học'); wipe()
        keys('mot hai\nba bon\ntooi hocj'); v=dict(l.split('=') for l in sh('xdotool getactivewindow getwindowgeometry --shell').split() if '=' in l); time.sleep(.8)
        sh(f"xdotool mousemove {int(v['X'])+int(v['WIDTH'])//2} {int(v['Y'])+int(v['HEIGHT'])//2} click 1"); time.sleep(.6); rep(app,'bam chuot',r(),'mot hai\nba bon\ntôi học'); wipe()
        keys('mot va\nba'); time.sleep(.8); sh('xdotool key Up End'); time.sleep(.3); keys('f '); rep(app,'len dong tren sua tu',r(),'mot và \nba'); wipe()
        keys('tooi choi'); time.sleep(.7); sh('xdotool key Shift_L'); time.sleep(.7); keys(' '); rep(app,'cham Shift mot lan',r(),'tôi chơi'); wipe()
        fast('print(vieetj, namw) '); time.sleep(.5); print('INFO  |',app,'| ma nhanh |',repr(r()),flush=True); wipe()
        stop(p)
APPS['nv']=nv
def tt():
    term('xterm','xterm -e'); term('konsole','konsole -e',5); term('alacritty','alacritty -e',6); term('kitty','GLFW_IM_MODULE=ibus kitty',6); term('xfce4-terminal','xfce4-terminal --disable-server -x',5)
APPS['tt']=tt
def xt():
    for ms in (12,20,30):
        for app,cmd in [('xterm','xterm -e'),('alacritty','alacritty -e')]:
            f='/tmp/kt/xt%s.txt'%D[1:]; open('/tmp/kt/cat.sh','w').write('#!/bin/sh\nexec cat > "$1"\n'); p=start(cmd+f' sh /tmp/kt/cat.sh {f}',5); n=0
            for i in range(6):
                names={' ':'space'}; sh(f'xdotool key --delay {ms} '+' '.join(names.get(c,c) for c in MAIN),40); time.sleep(.3); keys('\n'); time.sleep(.3); n+=open(f).read().rstrip('\n').split('\n')[-1]==want(MAIN)
            print('INFO  |',app,'| delay',ms,'ms |',n,'of 6',flush=True); stop(p)
APPS['xt']=xt

SY.update({',':'comma'})
def vs():
    # programs that wait for one key, then the list of suggestions, in apps with temporary text
    one()
    p=start(f'code --no-sandbox --user-data-dir {P}vs --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/vs{D[1:]}.py',12)
    k2('title_long_name = 1\n'); k2('titl'); time.sleep(2); sh(f'import -window root /tmp/kt/vs{D[1:]}-sug.png'); keys('\n'); time.sleep(.5); combo('ctrl+a'); combo('ctrl+c'); print('INFO  | VS Code | suggestion |',repr(clip()),flush=True); combo('BackSpace')
    for n,s,f in [('telex',MAIN,keys),('nhanh',MAIN*3,fast),('vni nhanh',VMAIN*2,fast)]: f(s); time.sleep(.6); combo('ctrl+a'); combo('ctrl+c'); rep('VS Code',n,clip(),want(s)); combo('BackSpace')
    a=sh('xdotool getactivewindow').strip(); keys('tooi hocj'); x=start('xterm',2); stop(x); sh('xdotool windowactivate '+a); time.sleep(.6); combo('ctrl+a'); combo('ctrl+c'); rep('VS Code','chuyen cua so',clip(),'tôi học'); stop(p)
APPS['vs']=vs
def xk():
    term('xterm','xterm -e'); term('alacritty','alacritty -e',6)
APPS['xk']=xk
def mn():
    for app,cmd,w in [('Geany','geany -i /tmp/kt/mn%s.py'%D[1:],4),('Kate','kate -n -b /tmp/kt/mn%s.py'%D[1:],6),('Text Editor','gnome-text-editor /tmp/kt/mn%s.py'%D[1:],5),('TeXstudio','texstudio --no-session /tmp/kt/mn%s.tex'%D[1:],20)]:
        for f in ('py','tex'): open('/tmp/kt/mn%s.%s'%(D[1:],f),'w').close()
        p=start(cmd,w)
        def fast2(s):
            nm=dict(SY); nm.update({' ':'space','\n':'Return'}); sh('xdotool key --delay 8 '+' '.join(nm.get(c,c) for c in s),40)
        def r(): time.sleep(.5); combo('ctrl+a'); combo('ctrl+c'); g=clip(); combo('BackSpace'); return g
        fast2('mot(vieetj, namw) hai.ddi (choi) '); print('INFO  |',app,'| ma nhanh  |',repr(r()),flush=True)
        k2('mot(vieetj, namw) hai.ddi (choi) '); print('INFO  |',app,'| ma cham   |',repr(r()),flush=True)
        keys('mot hai\nba bon\ntooi hocj'); time.sleep(.8); print('INFO  |',app,'| ba dong |',repr(r()),flush=True)
        stop(p)
APPS['mn']=mn
def tex():
    for sw in (0,1):
        open('/tmp/kt/tx%s.tex'%D[1:],'w').close(); p=start('texstudio --no-session /tmp/kt/tx%s.tex'%D[1:],20)
        def r(): time.sleep(.3); combo('ctrl+a'); combo('ctrl+c'); return clip()
        a=sh('xdotool getactivewindow').strip(); keys('tooi hocj')
        if sw: x=start('xterm',2); stop(x); sh('xdotool windowactivate '+a); time.sleep(.6)
        print('A',sw,'|',repr(r())); combo('ctrl+a'); combo('BackSpace'); print('B |',repr(r())); 
        for s in ('mot','\n','ba bon','\n','tooi ho','cj'):
            keys(s); time.sleep(.5); sh('import -window root /tmp/kt/tex%d-%s.png'%(sw,s.strip() or 'nl')); 
        print('C |',repr(r()),flush=True); stop(p)
APPS['tex']=tex
def jb():
    # a window that says it is a JetBrains app: Shift twice belongs to it
    for name,cls in [('jetbrains','jetbrains-pycharm'),('thuong','XTerm')]:
        f='/tmp/kt/jb%s.txt'%D[1:]; open('/tmp/kt/cat.sh','w').write('#!/bin/sh\nexec cat > "$1"\n'); p=start(f'xterm -class {cls} -e sh /tmp/kt/cat.sh {f}',4)
        def r(): keys('\n'); time.sleep(.4); return open(f).read().rstrip('\n').split('\n')[-1]
        keys('tooi maf'); time.sleep(.7); sh('xdotool key --delay 60 Shift_L Shift_L'); time.sleep(.8); keys(' '); rep(name,'Shift hai lan',r(),'tôi mà ')
        keys('tooi laf'); time.sleep(.7); sh('xdotool key Shift_L'); time.sleep(.8); keys(' '); rep(name,'Shift mot lan',r(),'tôi laf ')
        keys('tooi nhaf'); time.sleep(.7); sh('xdotool key Shift_L'); keys(' ddi '); rep(name,'Shift mot lan, go tiep ngay',r(),'tôi nhaf đi ')
        stop(p)
APPS['jb']=jb
def pic():
    t=os.environ['TAG']
    def shot(n):
        g=dict(l.split('=') for l in sh('xdotool getactivewindow getwindowgeometry --shell').split() if '=' in l)
        time.sleep(.3); sh(f"import -window root -crop {g['WIDTH']}x{g['HEIGHT']}+{g['X']}+{g['Y']} +repage /tmp/kt/pic-{n}-{t}.png")
    def size(w,h): sh(f'xdotool getactivewindow windowsize --sync {w} {h}'); time.sleep(.8)
    open('/tmp/kt/ghi-chu.txt','w').close(); p=start('kate -n -b /tmp/kt/ghi-chu.txt',6); size(760,420)
    a=sh('xdotool getactivewindow').strip(); keys('Tooi ddang gox tieengs vieetj'); time.sleep(.5); x=start('xterm',2); stop(x); sh('xdotool windowactivate '+a); time.sleep(1); shot('kate'); stop(p)
    if os.environ.get('ONE'): return
    open('/tmp/kt/vi-du.py','w').close(); p=start(f'code --no-sandbox --user-data-dir {P}vs --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/vi-du.py',12); size(900,480); combo('ctrl+alt+b') 
    k2('title_long_name = 1\n'); k2('titl'); time.sleep(2.5); shot('code'); stop(p)
    p=start('xterm -fa Monospace -fs 12 -geometry 60x14',2.5); sh("xdotool type --delay 40 'less /tmp/kt/seq.txt'"); keys('\n'); time.sleep(1); keys('q'); time.sleep(1.5); shot('less'); stop(p)
    open('/tmp/kt/mui-ten.txt','w').close(); p=start('mousepad /tmp/kt/mui-ten.txt',3); size(600,260); keys('Tooi '); k2('va\x01\x02f '); keys('banj '); time.sleep(.5); shot('arrow'); stop(p)
APPS['pic']=pic
def raf():
    f='/tmp/kt/rf%s.txt'%D[1:]; p=start(f'xterm -e sh /tmp/kt/cat.sh {f}',4)
    for w in 'gaf haf taf caf raf thaf'.split():
        keys('tooi '+w); time.sleep(.7); sh('xdotool key Shift_L'); time.sleep(.6); keys(' \n'); time.sleep(.4); print('INFO |',w,open(f).read().rstrip('\n').split('\n')[-1])
    stop(p)
APPS['raf']=raf
def mt():
    # arrow keys inside a word in apps that get temporary text
    F='/tmp/kt/mt%s.txt'%D[1:]; open('/tmp/kt/re%s.sh'%D[1:],'w').write('while IFS= read -r -e x; do printf "%%s\\n" "$x" >> %s; done\n'%F)
    U="http://127.0.0.1:80%s/index.html?k=%%s"%D[1:]
    B=lambda b,k:f'{b} --no-sandbox --no-first-run --user-data-dir={P}mt{b[-4:]} --disable-gpu --password-store=basic "{U%k}"'
    L={'code':(f'code --no-sandbox --user-data-dir {P}mt --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/mt{D[1:]}.md',12),'chrome':(B('google-chrome','input'),9),'edge':(B('microsoft-edge','input'),9),'chromepm':(B('google-chrome','pm'),9),'edgequill':(B('microsoft-edge','quill'),9),
       'firefox':(f'mkdir -p {P}ff; /tmp/ff/bin/FirefoxApp/firefox --no-remote --profile {P}ff "{U%"input"}"',15),
       'xterm':(f'xterm -e bash /tmp/kt/re{D[1:]}.sh',3),'alacritty':(f'alacritty -e bash /tmp/kt/re{D[1:]}.sh',6)}
    T=[('va\x01\x02f ','và'),('vieet\x01\x01\x02\x02j nam ','việt nam'),('va\x01\x02nf ddi ','vàn đi'),('va\x01\x02<af ','và'),('toi ban\x01m ','toi bam n'),('thuowng\x01\x01\x01\x02\x02\x02f hocj ','thường học'),('va\x01\x02\x02f ',None),('vi\x01\x01\x01f ',None),('tooi ddi hocj ','tôi đi học')]
    if os.environ.get('FEW'): T=T[:1]
    n=int(os.environ.get('REP','3'))
    for app in os.environ.get('NV','').split(','):
        cmd,w=L[app]; term=app in('xterm','alacritty'); open('/tmp/kt/mt%s.md'%D[1:],'w').close(); p=start(cmd,w); sh('ibus engine vilex')
        def r():
            time.sleep(.4)
            if term: open(F,'w').close(); keys('\n'); time.sleep(.4); return open(F).read().rstrip('\n')
            combo('ctrl+a'); combo('ctrl+c'); g=clip(); combo('BackSpace'); return g
        def quick(s): sh('xdotool key --delay 12 '+' '.join({' ':'space','<':'BackSpace'}.get(c,SY.get(c,c)) for c in s),40)
        r()
        for how,f in (('60 ms',k2),('12 ms',quick)):
            for s,e in T:
                got=[]
                for i in range(n): f(s); got.append(r().replace('\xa0',' ').rstrip())
                ok=sum(g==e for g in got); q=s.replace('\x01','[L]').replace('\x02','[R]')
                print(('INFO ' if e is None else 'OK   ' if ok==n else 'WRONG'),'|',app,'|',how,'|',q,'|',ok,'/',n,'' if ok==n else got,flush=True)
        if term: stop(p); continue
        stop(p)
APPS['mt']=mt
def ffx():
    U="http://127.0.0.1:80%s/index.html?k=%s"%(D[1:],os.environ.get('K','input'))
    p=start(f'/tmp/ff/bin/FirefoxApp/firefox --no-remote --profile {P}ff "{U}"',15); sh('ibus engine vilex')
    def r(): time.sleep(.5); combo('ctrl+a'); combo('ctrl+c'); g=clip(); combo('BackSpace'); return g
    r()
    for how,f in (('60 ms',keys),('8 ms',fast)):
        for s in [MAIN,'giaf quas gif quyeets nghieeng gias quys hoangf thuyeenr ',VMAIN]:
            f(s); rep('Firefox',how+' '+s[:12],r(),want(s))
    k2('va\x01\x02f ',60); rep('Firefox','vaf',r(),'và')
    keys('mot va'); time.sleep(.6); v=dict(l.split('=') for l in sh('xdotool getactivewindow getwindowgeometry --shell').split() if '=' in l); sh(f"xdotool mousemove {int(v['X'])+int(v['WIDTH'])-60} {int(v['Y'])+160} click 1"); time.sleep(.6); keys('f '); print('INFO  | Firefox | bam chuot |',repr(r()),flush=True)
    stop(p)
APPS['ffx']=ffx
def gia():
    F='/tmp/kt/gia%s.txt'%D[1:]; open('/tmp/kt/cat.sh','w').write('#!/bin/sh\nexec cat > "$1"\n'); U="http://127.0.0.1:80%s/index.html?k=%%s"%D[1:]
    ed=lambda k:f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}gia --disable-gpu --password-store=basic "{U%k}"'
    fx=lambda k:f'/tmp/ff/bin/FirefoxApp/firefox --no-remote --profile {P}ff "{U%k}"'
    L={'xterm':(f'xterm -e sh /tmp/kt/cat.sh {F}',3),'alacritty':(f'alacritty -e sh /tmp/kt/cat.sh {F}',6),'code':(f'code --no-sandbox --user-data-dir {P}gia --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/gia{D[1:]}.md',12),'writer':('soffice --norestore --nologo --writer',18),'swing':('java -cp /tmp/kt/sw Sw',4),'emacs':('emacs -Q --eval "(cua-mode 1)"',5)}
    for k in 'input ce pm lexical quill slate cm'.split(): L['edge-'+k]=(ed(k),9); L['ff-'+k]=(fx(k),14)
    for app in os.environ.get('NV','').split(','):
        cmd,w=L[app]; open('/tmp/kt/gia%s.md'%D[1:],'w').close(); p=start(cmd,w); sh('ibus engine vilex'); term=app in('xterm','alacritty')
        def r():
            time.sleep(.6)
            if term: keys('\n'); time.sleep(.3); return open(F).read().rstrip('\n').split('\n')[-1]
            if app[2:3]=='-' or app[4:5]=='-': g=state().get('text')
            else: combo('ctrl+a'); combo('ctrl+c'); g=clip()
            combo('ctrl+a'); combo('BackSpace'); return g
        keys('x '); r()
        for how,f in (('60 ms',keys),('8 ms',fast)):
            for s in [MAIN,'giaf quas gif quyeets nghieeng gias quys hoangf thuyeenr ']: f(s); rep(app,how+' '+s[:9],r() or '',want(s))
        if not term:
            s='giaf va\x01\x02f ddi '; k2(s); rep(app,'mui ten',r() or '','già và đi')
        stop(p)
APPS['gia']=gia
def cham():
    # slow arrow keys: longer than the app may be late
    for app,cmd,w in [('Mousepad','mousepad',3),('Geany','geany -i /tmp/kt/cham%s.py'%D[1:],4),('Kate','kate -n -b /tmp/kt/cham%s.py'%D[1:],6)]:
        p=start(cmd,w); sh('ibus engine vilex')
        for ms in (60,300,900):
            keys('va'); time.sleep(ms/1000); k2('\x01\x02',ms); keys('f ');  time.sleep(.3); combo('ctrl+a'); combo('ctrl+c'); rep(app,f'arrows every {ms} ms',clip(),'và'); combo('BackSpace')
        stop(p)
APPS['cham']=cham
def dt():
    U="http://127.0.0.1:80%s/index.html?k=input"%D[1:]
    L={'firefox':(f'/tmp/ff/bin/FirefoxApp/firefox --no-remote --profile {P}ff "{U}"',14),'edge':(f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}dt --disable-gpu --password-store=basic "{U}"',9),'code':(f'code --no-sandbox --user-data-dir {P}mt --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/dt{D[1:]}.md',12),'xterm':('xterm -e sh /tmp/kt/cat.sh /tmp/kt/dt%s.txt'%D[1:],3)}
    for app in os.environ.get('NV','').split(','):
        cmd,w=L[app]; open('/tmp/kt/dt%s.md'%D[1:],'w').close(); p=start(cmd,w); sh('ibus engine vilex')
        def r():
            time.sleep(.5); combo('ctrl+a'); combo('ctrl+c'); g=clip(); combo('BackSpace'); return g
        if app=='xterm':
            keys(MAIN+'\n'); k2('mot va\x01\x02'); sh('xdotool key Shift_L'); time.sleep(.3); keys(' x\n'); time.sleep(.3); print('INFO  | xterm |',open('/tmp/kt/dt%s.txt'%D[1:]).read().split('\n')); stop(p); continue
        r()
        keys(MAIN); rep(app,'cau thuong',r(),want(MAIN))
        k2('mot va\x01\x02'); time.sleep(.3); q=start('mousepad',3); sh('ibus engine vilex'); keys('chaof '); combo('ctrl+a'); combo('ctrl+c'); print('INFO  |',app,'| cua so khac |',clip()); stop(q); time.sleep(1); keys('f '); print('INFO  |',app,'| doi cua so |',r(),flush=True)
        k2('toi van\x01\x02'); time.sleep(.2); sh('xdotool key Shift_L'); time.sleep(.3); keys('f '); print('INFO  |',app,'| cham Shift |',r(),flush=True)
        if app!='code':
            combo('ctrl+l'); time.sleep(.4); k2('va\x01\x02f nam'); time.sleep(.4); combo('ctrl+a'); combo('ctrl+c'); print('INFO  |',app,'| thanh dia chi |',clip()); combo('Escape'); combo('Escape')
            keys('\t') if 0 else None
        sh(f'import -window root /tmp/kt/dt-{app}.png'); stop(p)
APPS['dt']=dt
def bam():
    U="http://127.0.0.1:80%s/index.html?k=input"%D[1:]
    for app,cmd,w in [('firefox',f'/tmp/ff/bin/FirefoxApp/firefox --no-remote --profile {P}ff "{U}"',14)]:
        p=start(cmd,w); sh('ibus engine vilex'); combo('ctrl+a'); combo('BackSpace')
        k2('ma\x01\x02'); time.sleep(.3); sh('import -window root /tmp/kt/bam.png')
        for x in [int(v) for v in os.environ.get('CX','').split(',') if v]:
            combo('ctrl+a'); combo('BackSpace'); k2('mot hai ba va\x01\x02'); time.sleep(.3); sh(f"xdotool mousemove {x} {os.environ['CY']} click 1"); time.sleep(.1); keys('f '); time.sleep(.4); combo('ctrl+a'); combo('ctrl+c'); print('INFO  |',app,'| bam x',x,'|',clip(),flush=True)
        stop(p)
APPS['bam']=bam
import subprocess
def ten():
    q=subprocess.Popen("dbus-monitor --address $(ibus address) \"member='CreateInputContext'\" > /tmp/kt/ten.txt 2>&1",shell=True)
    time.sleep(1); U="http://127.0.0.1:80%s/index.html?k=input"%D[1:]
    for cmd,w in [(f'microsoft-edge --no-sandbox --no-first-run --user-data-dir={P}dt --disable-gpu --password-store=basic "{U}"',7),(f'google-chrome --no-sandbox --no-first-run --user-data-dir={P}dtc --disable-gpu --password-store=basic "{U}"',7),(f'/tmp/ff/bin/FirefoxApp/firefox --no-remote --profile {P}ff "{U}"',9)]:
        p=start(cmd,w); stop(p)
    q.terminate(); print('INFO |',sh("grep string /tmp/kt/ten.txt | sort | uniq -c"))
APPS['ten']=ten
def xt():
    F='/tmp/kt/xt%s.txt'%D[1:]; open('/tmp/kt/xt%s.sh'%D[1:],'w').write('while IFS= read -r -e x; do printf "%%s\\n" "$x" >> %s; done\n'%F); open(F,'w').close()
    for app,cmd,w in [(os.environ.get('T','xterm'),os.environ.get('T','xterm')+f' -e bash /tmp/kt/xt{D[1:]}.sh',3)]:
        p=start(cmd,w); sh('ibus engine vilex'); n=int(os.environ['REP'])
        for ms in (60,30):
            bad=[]; open(F,'w').close()
            for i in range(n): k2('thuowng\x01\x01\x01\x02\x02\x02f hocj ',ms); time.sleep(.35); keys('\n'); time.sleep(.2)
            g=[l.strip() for l in open(F).read().split('\n') if l.strip()]; bad=[l for l in g if l!='thường học']; print('INFO  |',app,ms,'ms | dung',len(g)-len(bad),'/',n,bad,flush=True)
        stop(p)
APPS['xt']=xt
def moi():
    F='/tmp/kt/moi%s.txt'%D[1:]; n=8; got=[]
    for i in range(n):
        open(F,'w').close(); p=start(f'xterm -e sh /tmp/kt/cat.sh {F}',2); sh('ibus engine vilex')
        if os.environ.get('XOA'): keys('\n')
        # what readline would see: count bytes after the arrows
        k2('va\x01\x02f ',60); time.sleep(.3); keys('\n'); time.sleep(.2); got.append(open(F).read().strip('\n')); stop(p)
    print('INFO  | xterm moi mo |',got,flush=True)
APPS['moi']=moi
def ngoac():
    L={'kate':('kate -n -b /tmp/kt/ng%s.py'%D[1:],6),'code':(f'code --no-sandbox --user-data-dir {P}mt --disable-gpu --skip-welcome --disable-workspace-trust --wait /tmp/kt/ng{D[1:]}.py',12),'gte':('gnome-text-editor /tmp/kt/ng%s.py'%D[1:],5),'tex':('texstudio --no-session /tmp/kt/ng%s.tex'%D[1:],20),'geany':('geany -i /tmp/kt/ng%s.py'%D[1:],4)}
    for app in os.environ.get('NV','kate').split(','):
        cmd,w=L[app]; open('/tmp/kt/ng%s.tex'%D[1:],'w').close()
        open('/tmp/kt/ng%s.py'%D[1:],'w').close(); p=start(cmd,w); sh('ibus engine '+os.environ.get('E','vilex'))
        def r(): time.sleep(.5); combo('ctrl+a'); combo('ctrl+c'); g=clip(); combo('BackSpace'); return g
        for s in ['(choi) ','(vieetj) ','in(choi) xong ','[choi] ','"choi" ','(tooi choi) ','f(choi, hocj) ']:
            k2(s); print('INFO  |',app,'|',s,'|',repr(r()),flush=True)
        stop(p)
APPS['ngoac']=ngoac

def vimp():
    n=D[1:]; R='set nocompatible | syntax off'
    L={'xterm vim':f"xterm -e vim -u /dev/null --cmd 'set nocp' -S /tmp/kt/home{n}/.vim/plugin/vilex.vim",'konsole vim':f"konsole -e vim -u /dev/null --cmd 'set nocp' -S /tmp/kt/home{n}/.vim/plugin/vilex.vim",'gvim':f"gvim -f -u /dev/null --cmd 'set nocp' -S /tmp/kt/home{n}/.vim/plugin/vilex.vim"}
    f='/tmp/kt/vp%s.txt'%n
    for app in os.environ.get('NV','').split(','):
        for ms in (100,30):
            for c,exp in [('dd','hai ba\nbon\n'),('dw','nam\nhai ba\nbon\n'),('jdd','mot nam\nbon\n'),('ofoo','mot nam\nfoo\nhai ba\nbon\n'),('atooi ','mtôi ot nam\nhai ba\nbon\n'),('otooi ','mot nam\ntôi \nhai ba\nbon\n'),('cwtooi ','tôi  nam\nhai ba\nbon\n'),('otooi hocj\x05dd','mot nam\nhai ba\nbon\n')]:
                open(f,'w').write('mot nam\nhai ba\nbon\n'); p=start(L[app]+' '+f,2.5); sh('ibus engine vilex'); sh('xdotool key --delay %d '%ms+' '.join({' ':'space','\x05':'Escape'}.get(x,x) for x in c)); time.sleep(.5)
                sh('xdotool key Escape; sleep .3'); sh('ibus engine xkb:us::eng; sleep .3; xdotool key colon w q Return; sleep .4'); g=open(f).read(); print('OK   ' if g==exp else 'WRONG','|',app,ms,'|',repr(c),'|',repr(g),flush=True); stop(p)
APPS['vimp']=vimp
def vimsw():
    n=D[1:]; f='/tmp/kt/vs%s.txt'%n
    for app,c0 in (('xterm','xterm -e vim'),('konsole','konsole -e vim'),('gvim','gvim -f')):
        for how in ('khong doi','doi bo go','doi cua so'):
            open(f,'w').write('mot nam\nhai ba\nbon\nnam\n'); p=start(f"{c0} -u /dev/null --cmd 'set nocp' -S /tmp/kt/home{n}/.vim/plugin/vilex.vim {f}",3); a=sh('xdotool getactivewindow').strip()
            if how=='doi bo go': sh('ibus engine xkb:us::eng; sleep .8; ibus engine vilex; sleep .8')
            if how=='doi cua so': x=start('mousepad',2); stop(x); sh('xdotool windowactivate '+a); time.sleep(.8)
            keys('jdd',100); time.sleep(.5); keys('jdd',100); time.sleep(.4); sh('xdotool key Escape; sleep .3'); sh('ibus engine xkb:us::eng; sleep .3; xdotool key colon w q Return; sleep .4; ibus engine vilex; sleep .5'); g=open(f).read(); print('OK   ' if g=='mot nam\nbon\n' else 'WRONG','|',app,'|',how,'|',repr(g),flush=True); stop(p)
APPS['vimsw']=vimsw
def shot(n): print('SHOT',n,sh(f'import -window root -resize 60% jpg:- | base64 -w0'),flush=True)
def chrome():
    browser('Google Chrome','google-chrome-stable --no-first-run --user-data-dir=/tmp/kt/pch --password-store=basic',12); shot('chrome')
def pyc():
    f='/tmp/kt/pj/j.txt'; os.makedirs('/tmp/kt/pj',exist_ok=True); open(f,'w').write('')
    p=start(f'/tmp/pycharm/bin/pycharm.sh {f}',75); shot('pycharm-start'); sh('ibus engine vilex')
    print('class',sh('xprop -id $(xdotool getactivewindow) WM_CLASS'),sh('xdotool getactivewindow getwindowname'),flush=True)
    keys('\n'); time.sleep(1)
    def r(): time.sleep(.6); combo('ctrl+a'); combo('ctrl+c'); g=clip(); combo('BackSpace'); return g
    r(); keys('thuwr '); shot('pycharm-text'); print('INFO | first',repr(r()),flush=True)
    for n,s,h in [('telex',MAIN,keys),('telex nhanh',MAIN,fast),('vni',VMAIN,keys),('vni nhanh',VMAIN,fast),('giaf quas','giaf quas gif quyeets ',keys)]: h(s); rep('PyCharm',n,r(),want(s))
    k2('va\x01\x02f ddi '); print('INFO  | PyCharm | va trai phai f |',repr(r()),flush=True)
    k2('(choi) "choi" print(vieetj) '); print('INFO  | PyCharm | ngoac |',repr(r()),flush=True)
    keys('tooi choi'); time.sleep(.7); sh('xdotool key --delay 80 Shift_L Shift_L'); time.sleep(1.5); shot('pycharm-shift2'); sh('xdotool key Escape'); time.sleep(.5); print('INFO  | PyCharm | Shift hai lan |',repr(r()),flush=True)
    for ms in (60,8):
        bad=[]
        for i in range(25):
            (keys if ms==60 else fast)(MAIN); g=r().rstrip()
            if g!=want(MAIN).rstrip(): bad.append(g)
        print('INFO  | PyCharm |',ms,'ms | sai',len(bad),'/ 25',bad[:6],flush=True)
    stop(p)
APPS.update(chrome=chrome,pyc=pyc)
def chr2():
    U="http://127.0.0.1:80%s/index.html?k=%%s"%D[1:]
    q=S.Popen("dbus-monitor --address $(ibus address) \"member='CreateInputContext'\" > /tmp/kt/ten.txt 2>&1",shell=True); time.sleep(1)
    for k in ('input','pm'):
        p=start(f'google-chrome-stable --no-first-run --user-data-dir=/tmp/kt/pc2 --password-store=basic "{U%k}"',12); sh('ibus engine vilex')
        def r(): time.sleep(.6); combo('ctrl+a'); combo('ctrl+c'); g=clip(); combo('BackSpace'); return g
        r()
        for ms in (60,12):
            for s,e in (('va\x01\x02f ddi ','và đi'),('vieet\x01\x01\x02\x02j nam ','việt nam'),('thuowng\x01\x01\x01\x02\x02\x02f hocj ','thường học'),(VMAIN,want(VMAIN)),('giaf quas ','già quá')):
                k2(s,ms); rep('Google Chrome '+k,'%d ms %r'%(ms,s[:9]),r(),e)
        stop(p)
    q.terminate(); print('INFO | ten',sh('grep string /tmp/kt/ten.txt | sort | uniq -c'),flush=True)
APPS['chr2']=chr2
