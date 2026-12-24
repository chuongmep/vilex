import fs from 'fs';
const ex=(await WebAssembly.instantiate(fs.readFileSync(new URL('../model/go_thuan_core.wasm',import.meta.url)),{})).instance.exports,E=new TextEncoder,D=new TextDecoder;
const wr=b=>{const p=ex.gt_alloc(b.length);new Uint8Array(ex.memory.buffer).set(b,p);return p};
export const call=(f,s,...a)=>{const b=E.encode(s),p=wr(b),n=f(p,b.length,...a);ex.gt_free(p,b.length);return n?D.decode(new Uint8Array(ex.memory.buffer).slice(ex.gt_out(),ex.gt_out()+n)):''};
const m=fs.readFileSync(process.env.M||new URL('../model/ship.bin',import.meta.url));let p=wr(m);let t=performance.now();if(!ex.gt_load(p,m.length))throw 1;console.log('nap ms',(performance.now()-t).toFixed(0));ex.gt_free(p,m.length);
export const go=(line)=>{ex.gt_reset();let cx=[],w=line.split(' '),out=[],pr=null;let mx=0;for(let i=0;i<w.length;i++){const q=(pr?pr.raw+'\t\n':'')+w[i]+'\t';const t0=performance.now();const r=JSON.parse(call(ex.gt_decode,cx.flat().join('\t')+'\n'+q));mx=Math.max(mx,performance.now()-t0);if(pr){out[i-1]=r[0].t;ex.gt_learn(0);cx=[...cx,[r[0].t,r[0].l]].slice(-2)}pr={raw:w[i]};out[i]=r.at(-1).t;}return out.join(' ')+'   ('+mx.toFixed(1)+' ms)'};
if(process.env.T){const [c,...w]=process.env.T.split("|");for(const x of JSON.parse(call(ex.gt_decode,c.replaceAll("_","\t")+"\n"+w.map(y=>y+"\t").join("\n"))))console.log(JSON.stringify(x));process.exit()}
const L=process.argv.slice(2);for(const l of L.length?L:`vietj nam laf ddats nuowcs tooi yeeu
vietj nam laf dats nuocs toi yeu
viet65 nam la2 dat91 nuoc75 toi6 yeu6
toi dang hoc cach go tieng viet
hom nay minh co meeting voi team luc 9h
hom nay minhf cos meeting vois team luc 9h
mix ddoof uoongs
box nayf ddeepj quas
six pack cuar anh aays
this is a test of the new system
toi dw suwcs lamf vieejc nayf
nhw vaayj laf tots
toi push code leen server rooif fix bug
Ddawks Lawks vaf Krong Buks
Bawcs Kanj Hoongf Koong Pleiku
useEffect mp3 covid19 A4 x86 arm64 win11 base64
email cuar anh laf gif
of course I was there for you
pass coffee messi office torr
ko dc r mng oi di choi
anh ay da den cong ty chua
chij owr nhaf hay ddi lamf
tw nhieen thuws tw
sex vaf cos
loongf ngwcj
queen dda
xin chaof casc banj`.split('\n'))console.log(l,'\n    ',go(l));
