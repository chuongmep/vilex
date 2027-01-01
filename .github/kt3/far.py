exec(open('/tmp/kt/vimt4.py').read().split("print('|',sh('vilex --vim')")[0])
T=[('dd','hai ba\nbon\n'),('ohocj !odd','mot nam\nhọc \nđ\nhai ba\nbon\n'),('ddohocj !odd','hai ba\nhọc \nđ\nbon\n'),('odd','mot nam\nđ\nhai ba\nbon\n'),('ciwtooi ddi !jddohocj baif','tôi đi  nam\nbon\nhọc bài\n')]
SPD=(60,8)
SSHC='ssh -t -i /tmp/k_far -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR far@127.0.0.1 -p '
def go(app,cmd,wait=3):
    for spd in SPD:
        for c,exp in T:
            f=f'/tmp/far{D[1:]}.txt'; open(f,'w').write(B); os.chmod(f,0o666); p=start(cmd+' '+f,wait)
            for part in c.split('!'):
                (keys(part) if spd==60 else fast(part))
                if part!=c.split('!')[-1]: sh('xdotool key Escape')
            time.sleep(.8); sh('xdotool key Escape'); time.sleep(.6); sh('xdotool key --delay 60 colon w q Return'); time.sleep(1.2)
            rep(app,f'{spd}ms '+c,open(f).read(),exp); stop(p)
SPD=tuple(map(int,os.environ.get("SPD","60,8").split(",")))
for w in which:
    t,port,ed=w.split('-'); e={'xterm':'xterm -e ','konsole':'konsole -e ','kitty':'GLFW_IM_MODULE=ibus kitty ','gt':'/usr/bin/python3.12 /usr/bin/gnome-terminal --wait -- ','konw':'konsole -p RemoteTabTitleFormat=%w -e '}[t]
    go(w,e+SSHC+port+' '+{'vim':'vim -n -i NONE','nvim':'nvim -n -i NONE','tmux':'tmux new vim -n -i NONE'}[ed])
