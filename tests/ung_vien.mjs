// So các phương án trên cùng văn bản: số phím và chữ ra đúng. Gõ Tâm và Gõ Kết dùng lõi cũ của kênh research.
import fs from 'fs';
const ex=(await WebAssembly.instantiate(fs.readFileSync(new URL('../model/nhat-loi-cu.wasm',import.meta.url)),{})).instance.exports,E=new TextEncoder,D=new TextDecoder;
const call=(f,s,...a)=>{const b=E.encode(s),p=ex.fz_alloc(b.length);new Uint8Array(ex.memory.buffer).set(b,p);const n=f(p,b.length,...a);ex.fz_free(p,b.length);return n?D.decode(new Uint8Array(ex.memory.buffer).slice(ex.fz_out(),ex.fz_out()+n)):''};
console.log(Object.keys(ex).join(' '));
const vi=/[ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ]/i;
for(const f of process.argv.slice(2)){const w=fs.readFileSync(f,'utf8').split('\n').slice(0,600).join(' ').split(/\s+/).filter(Boolean);
 for(const[n,g,back] of [['Go Tam',x=>call(ex.tm_code,x,0),k=>call(ex.tm_end,k.slice(0,-1),0)],['Go Ket',x=>call(ex.kt_code,x,0),k=>call(ex.kt_end,k.slice(0,-1),k.charCodeAt(k.length-1),0)]]){let k=0,c=0,ok=0,no=0;for(const x of w){if(!vi.test(x))continue;const q=g(x.toLowerCase());if(!q){no++;continue}c++;k+=q.length;ok+=back(q).trim()===x.toLowerCase()||0}
 console.log(f.split('/').pop(),n,'phim/am tiet co dau (gom phim ket)',(k/c).toFixed(3),'ra dung',(100*ok/c).toFixed(1),'khong go duoc',no,'n',c)}
 let t=0,c=0;for(const x of w){if(!vi.test(x))continue;c++;const d=x.toLowerCase().normalize('NFD'),tone=/[\u0300\u0301\u0303\u0309\u0323]/.test(d);let b=d.replace(/[\u0300\u0301\u0303\u0309\u0323]/g,'').normalize('NFC').replace('ươ','uow');t+=1+tone;for(const y of b)t+=/[ăâêôơưđ]/.test(y)?2:1}let q=0;for(const x of w){if(!vi.test(x))continue;const d=x.toLowerCase().normalize('NFD');q+=1+/[\u0300\u0301\u0303\u0309\u0323]/.test(d)+x.length}console.log('Go Thuan bo mu, gom phim cach',(q/c).toFixed(3));console.log(f.split('/').pop(),'Telex gom phim cach',(t/c).toFixed(3))}
