import asyncio,os,time,base64,io,inspect
from aardwolf.commons.factory import RDPConnectionFactory
from aardwolf.commons.iosettings import RDPIOSettings
from aardwolf.commons.queuedata.constants import VIDEO_FORMAT
SC=dict(zip("qwertyuiop",range(0x10,0x1a)))|dict(zip("asdfghjkl",range(0x1e,0x27)))|dict(zip("zxcvbnm",range(0x2c,0x33)))|{' ':0x39,'<':0x0e}
F=r'C:\t\text.txt'
def text():
    try: return open(F,encoding='utf8',newline='').read()
    except OSError as e: return None
async def main():
    s=RDPIOSettings(); s.video_width=1024; s.video_height=768; s.video_bpp_min=15; s.video_bpp_max=32; s.video_out_format=VIDEO_FORMAT.PIL; s.clipboard_use_pyperclip=False; s.channels=[]
    f=RDPConnectionFactory.from_url('rdp+ntlm-password://thu:%s@127.0.0.1:3389'%os.environ['PW'].replace('!','%21'),s); c=f.get_connection(s)
    _,e=await c.connect(); print('connect',e)
    if e: raise e
    async def drain():
        while True: await c.ext_out_queue.get()
    asyncio.create_task(drain())
    def shot(n):
        try: im=c.get_desktop_buffer(VIDEO_FORMAT.PIL).convert('RGB'); im.thumbnail((800,600)); b=io.BytesIO(); im.save(b,'JPEG',quality=35); print('SHOT',n,base64.b64encode(b.getvalue()).decode())
        except Exception as x: print('noshot',repr(x))
    print(inspect.signature(c.send_key_scancode),inspect.signature(c.send_key_char))
    async def sc(code,ext=False):
        for d in (True,False): await c.send_key_scancode(code,d,ext); await asyncio.sleep(.01)
    async def ch(x):
        for d in (True,False): await c.send_key_char(x,d); await asyncio.sleep(.01)
    async def clear():
        await c.send_key_scancode(0x1d,True,False); await sc(SC['a']); await c.send_key_scancode(0x1d,False,False); await sc(0x0e); await asyncio.sleep(.8)
    async def put(l,uni):
        for x in l:
            if x=='<' or not uni:
                up=x.isupper()
                if up: await c.send_key_scancode(0x2a,True,False)
                await sc(SC[x.lower()])
                if up: await c.send_key_scancode(0x2a,False,False)
            else: await ch(x)
            await asyncio.sleep(.04)
    for i in range(90):
        if text() is not None: break
        await asyncio.sleep(1)
    print('ready after',i); await asyncio.sleep(6); shot('ready')
    for i in range(4): await sc(1); await asyncio.sleep(1.5)
    shot('escaped')
    M='tooi ddang gox tieengs vieetj phaamr quas suwar looxi vaf ddi hocj '; W='tôi đang gõ tiếng việt phẩm quá sửa lỗi và đi học '
    for name,t,uni in [('keys',M,False),('characters',M,True),('keys again',M,False),('characters again',M,True)]+[tuple(l.rstrip('\n').split('|')[:2])+(l.rstrip('\n').split('|')[2]=='U',) for l in (open('wire.txt',encoding='utf8') if os.path.exists('wire.txt') else [])]:
        await clear(); await put(t,uni); await asyncio.sleep(1.5); g=(text() or '').rstrip('\r\n'); print('OK    |' if g.lower()==W else 'WRONG |',name,'|',repr(g),flush=True)
    shot('end')
try: asyncio.run(asyncio.wait_for(main(),400))
except BaseException as e: import traceback; traceback.print_exc()
os._exit(0)
