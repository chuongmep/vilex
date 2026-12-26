# rec.py NAME: run a command-line app inside this real terminal, pass every byte on unchanged, and keep what it draws
import os,pty,sys,select,termios,tty,fcntl,shutil,json,time
n=sys.argv[1]; H='/tmp/h'; P='/tmp/p'; os.makedirs(P,exist_ok=True); os.makedirs(H+'/.codex',exist_ok=True); os.makedirs(H+'/.gemini',exist_ok=True)
K='sk-ant-api03-'+'x'*80
json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':[K[-20:]],'rejected':[]},'projects':{d:{'hasTrustDialogAccepted':True} for d in (P,'/private/tmp/p')}},open(H+'/.claude.json','w'))
json.dump({'OPENAI_API_KEY':'sk-x','auth_mode':'apikey'},open(H+'/.codex/auth.json','w')); open(H+'/.codex/config.toml','w').write('[projects."/tmp/p"]\ntrust_level="trusted"\n[projects."/private/tmp/p"]\ntrust_level="trusted"\n')
json.dump({'security':{'auth':{'selectedType':'gemini-api-key'}},'general':{'disableAutoUpdate':True}},open(H+'/.gemini/settings.json','w'))
B='/tmp/npm/node_modules/.bin/'
C={'claude':B+'claude','codex':B+'codex','gemini':B+'gemini --skip-trust','opencode':B+'opencode','python':sys.executable+' -q','node':'node','zsh':'zsh -f','bash':'bash --norc','nano':'nano /tmp/p/n.txt'}[n]
sz=shutil.get_terminal_size(); json.dump([sz.columns,sz.lines],open('/tmp/rec.size','w')); out=open('/tmp/rec.out','wb',buffering=0); inp=open('/tmp/rec.in','wb',buffering=0)
pid,fd=pty.fork()
if pid==0:
    os.chdir(P); os.environ.update(HOME=H,CLAUDE_CONFIG_DIR=H,ANTHROPIC_API_KEY=K,OPENAI_API_KEY='sk-x',GEMINI_API_KEY='x',LANG='en_US.UTF-8',PATH=os.environ['PATH']+':/opt/homebrew/bin:/usr/local/bin'); os.execvp('sh',['sh','-c','exec '+C])
import struct; fcntl.ioctl(fd,termios.TIOCSWINSZ,struct.pack('HHHH',sz.lines,sz.columns,0,0)); tty.setraw(0)
while True:
    r,_,_=select.select([0,fd],[],[])
    try:
        if 0 in r: d=os.read(0,65536); inp.write(d+b'|'); os.write(fd,d)
        if fd in r: d=os.read(fd,65536); out.write(d); os.write(1,d)
    except OSError: break
