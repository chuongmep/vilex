# delays both directions: slow.py PORT MS_ROUND_TRIP
import asyncio,sys
port,d=int(sys.argv[1]),int(sys.argv[2])/2000
async def pump(r,w):
    q=asyncio.Queue(); loop=asyncio.get_running_loop()
    async def out():
        while True:
            t,b=await q.get(); await asyncio.sleep(max(0,t-loop.time()))
            if not b: w.close(); return
            w.write(b)
    asyncio.create_task(out())
    while True:
        try: b=await r.read(65536)
        except OSError: b=b''
        q.put_nowait((loop.time()+d,b))
        if not b: return
async def c(r,w):
    r2,w2=await asyncio.open_connection('127.0.0.1',2222); asyncio.create_task(pump(r,w2)); await pump(r2,w)
async def main():
    s=await asyncio.start_server(c,'127.0.0.1',port); await s.serve_forever()
asyncio.run(main())
