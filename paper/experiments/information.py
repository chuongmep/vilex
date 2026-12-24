# How much of a Vietnamese syllable is carried by letters, vowel quality and tone.
# usage: information.py vi_full.txt ../../core/src/syl.rs   (vi_full.txt from FrequencyWords, 2018)
import unicodedata as U,math,collections,re,sys
T={'\u0301','\u0300','\u0309','\u0303','\u0323'}
ons="b c ch d đ g gh gi h k kh l m n ng ngh nh p ph r s t th tr v x qu".split()
src=open(sys.argv[2],encoding='utf8').read();rh=set(re.search(r'pub const RHYMES: &str = "(.*?)"',src)[1].split())
def split(w):
    d=U.normalize('NFD',w);t=''.join(c for c in d if c in T);b=U.normalize('NFC',''.join(c for c in d if c not in T));return b,t
def ok(b,t):
    if len(t)>1:return False
    for o in ['']+ons:
        if b.startswith(o) and b[len(o):] in rh and (not re.search('(c|p|t|ch)$',b[len(o):]) or t in('\u0301','\u0323')):return True
    return b=='gi'
def plain(b):return ''.join('d' if c=='đ' else U.normalize('NFD',c)[0] for c in b)
C=collections.Counter()
for l in open(sys.argv[1],encoding='utf8'):
    w,n=l.rsplit(' ',1);b,t=split(w.lower())
    if ok(b,t):C[(b,t)]+=int(n)
N=sum(C.values());print('tokens',N,'types',len(C))
H=lambda c:-sum(v/N*math.log2(v/N) for v in c.values());full=H(C)
hat=lambda b:sum(c in 'ăâêôơưđ' for c in b)-('ươ' in b)
print('H(syllable)',round(full,3))
for n,f,k in [('letters',lambda b,t:plain(b),lambda b,t:len(b)),('letters+quality',lambda b,t:b,lambda b,t:len(b)+hat(b)),('letters+tone',lambda b,t:(plain(b),t),lambda b,t:len(b)+len(t)),('all',lambda b,t:(b,t),lambda b,t:len(b)+hat(b)+len(t))]:
    g=collections.Counter();m=collections.Counter();K=0
    for (b,t),c in C.items():x=f(b,t);g[x]+=c;m[x]=max(m[x],c);K+=k(b,t)*c
    print(n,'keys %.2f acc %.1f residual H %.3f groups %d'%(K/N,100*sum(m.values())/N,full-H(g),len(g)))
