import fs from 'fs';import zlib from 'zlib';import {createRequire} from 'module';const R=createRequire(import.meta.url);const {LoiNhat}=R('../page/nhat.js'),{LoiGo,BoGo}=R('../page/go.js');
const inst=async p=>(await WebAssembly.instantiate(fs.readFileSync(p),{})).instance.exports;
const loi=LoiGo(await inst(new URL('../model/go_thuan_core.wasm',import.meta.url)));loi.load(fs.readFileSync(new URL('../model/ship.bin',import.meta.url)));loi.opts(2);
const nh=LoiNhat(await inst(new URL('../model/nhat-loi-cu.wasm',import.meta.url)));console.log(nh.load((Buffer.from(fs.readFileSync(new URL('../page/nhat-tu-dien.txt',import.meta.url),'utf8'),'base64'))));
const run=s=>{loi.reset();const g=new BoGo(loi);g.nhat=x=>nh.doi(x);for(const c of s)g.phim(c);return g.text};
for(const s of ['hom nay minh co kaigi voi sensei luc 9h ','arigatou nhes ','tooi hocj nihongo owr toukyou ','konnichiwa ','minh an ramen va sushi ','tanaka san oi ','kyou wa ii tenki desu ','ganbatte nhe ban '])console.log(s,'->',run(s));
// tiếng Nhật bật lên có làm hỏng tiếng Việt và Anh không
for(const f of ['tat_mix.dev','chat.dev','tat_en.dev']){let n=0,b=0;const ex=[];for(const l of fs.readFileSync((process.env.GO_TEST||'../van-ban-do/')+''+f,'utf8').split('\n').slice(0,400)){const o=run(l.normalize('NFC').split(' ').map(w=>/^[\x00-\x7f]*$/.test(w)?w:loi.keys(w)).join(' ')+' ');n+=l.split(' ').length;const j=o.match(/[\u3040-\u30ff\u4e00-\u9fff]+/g);if(j){b+=j.length;ex.push(...j)}}console.log(f,'tu bi doi nham sang Nhat',b,'/',n,ex.slice(0,12).join(' '))}
if(process.env.D)for(const w of ['kaigi','sensei','arigatou','nihongo','kyou','ramen','ganbatte'])console.log(w,JSON.stringify(nh.doi(w)),JSON.stringify(loi.decode([],[[w]])[0]).slice(0,90));
