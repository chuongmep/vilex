import ctypes as C, ctypes.wintypes as W
u=C.WinDLL('user32'); k=C.WinDLL('kernel32')
class E(C.Structure): _fields_=[('vk',W.DWORD),('scan',W.DWORD),('flags',W.DWORD),('time',W.DWORD),('extra',C.c_size_t)]
P=C.WINFUNCTYPE(C.c_ssize_t,C.c_int,C.c_size_t,C.POINTER(E)); u.CallNextHookEx.argtypes=[C.c_void_p,C.c_int,C.c_size_t,C.POINTER(E)]; u.CallNextHookEx.restype=C.c_ssize_t
u.SetWindowsHookExW.argtypes=[C.c_int,P,C.c_void_p,W.DWORD]; u.SetWindowsHookExW.restype=C.c_void_p; k.GetModuleHandleW.restype=C.c_void_p
f=open(r'C:\t\hook.txt','a',buffering=1); n=[0]
def cb(c,w,l):
    n[0]+=1
    if n[0]<4000 and w in (256,260): f.write('vk %x scan %x flags %x extra %x\n'%(l[0].vk,l[0].scan,l[0].flags,l[0].extra))
    return u.CallNextHookEx(None,c,w,l)
cb=P(cb); print(u.SetWindowsHookExW(13,cb,k.GetModuleHandleW(None),0)); m=W.MSG()
while u.GetMessageW(C.byref(m),None,0,0)>0: pass
