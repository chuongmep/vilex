// Các ca cố ý làm khó. Lần chạy đầu đúng 64/81: 7 ca do viết sai mong muốn (đã sửa ở đây), 4 lỗi thật đã sửa trong lõi, còn lại để nguyên. Dấu | ngăn phím và chữ mong muốn.
import fs from 'fs';import {createRequire} from 'module';const {LoiGo,BoGo}=createRequire(import.meta.url)('../page/go.js');
const loi=LoiGo((await WebAssembly.instantiate(fs.readFileSync(process.env.WASM||new URL('../model/go_thuan_core.wasm',import.meta.url)),{})).instance.exports);loi.load(fs.readFileSync(process.env.MODEL||new URL('../model/ship.bin',import.meta.url)));loi.opts(2);
const G={'Tên riêng, địa danh':`DDawks Lawks|Đắk Lắk
Krông Buks|Krông Búk
Bawcs Kanj|Bắc Kạn
Pleiku|Pleiku
Nguyeexn Vawn Huyf|Nguyễn Văn Hùy
Erling Haaland|Erling Haaland
Messi vaf Ronaldo|Messi và Ronaldo
Suarez|Suarez
Lionel Messi|Lionel Messi
Hoaf Lacj|Hòa Lạc
Taylor Swift|Taylor Swift
anh Tuaans|anh Tuấn`,'Mã, đường dẫn, số':`useEffect|useEffect
git push origin main|git push origin main
npm run dev|npm run dev
https://vnexpress.net/the-thao|https://vnexpress.net/the-thao
file_name_test.txt|file_name_test.txt
user@test.com|user@test.com
C:\\Users\\test|C:\\Users\\test
for (let i = 0; i < 10; i++)|for (let i = 0; i < 10; i++)
SELECT * FROM users|SELECT * FROM users
max-width: 100px|max-width: 100px
sha256|sha256
arm64|arm64
A4|A4
phongf 101|phòng 101
100W|100W
11h30|11h30
return res.json(err)|return res.json(err)
class Foo extends Bar|class Foo extends Bar`,'Anh trùng âm tiết Việt':`mix ddoof|mix đồ
box nayf|box này
sex vaf cos|sẽ và có
haf nooij|hà nội
is this ok|is this ok
six of us|six of us
tooi ddi gym|tôi đi gym
now or never|now or never
nghe nhacj too quas|nghe nhạc too quá
queue ddaayf|queue đầy
form ddawng kys|form đăng ký
car naf nhaf|cả nà nhà
own|own
nhaf cos car|nhà có car
her booster|her booster
as you wish|as you wish`,'Tiếng lóng, viết tắt':`ko dc|ko dc
vkl|vkl
zaayj har|zậy hả
khphas|khphá
ntn r|ntn r
j z tr|j z tr
gheej|ghệ
luoon ddi mas|luôn đi má
hihi haha|hihi haha
okie nha|okie nha`,'Vần hiếm':`loongf ngwcj|lồng ngực
xooong nooif|xoong nồi
huow tay|huơ tay
uyjch|uỵch
khuyur tay|khuỷu tay
ngoawnf ngoeof|ngoằn ngoèo
quows|quớ
thuowr aays|thuở ấy
gif|gì
giuwowngf|giường
quoocs|quốc
gioongs|giống`,'Gõ chồng phím, bỏ dấu muộn':`vieejt|việt
vietje|việt
vietej|việt
ddduowcj|được
duowcdj|được
dduocwj|được
nguwowif|người
nguoiwf|người
nguoiwf ta|người ta
ngwowif|người
thasng|tháng
hojc|học
tuyeen|tuyên`};
let all=0,ok=0;const res=[];for(const [k,v] of Object.entries(G)){let a=0,b=0;for(const l of v.split('\n')){const i=l.lastIndexOf('|'),q=l.slice(0,i),w=l.slice(i+1);loi.reset();const g=new BoGo(loi);for(const c of q+' ')g.phim(c);const o=g.text.trim();let taps=null;a++;if(o===w)b++;else res.push(k+': '+q+' -> '+o+' (muon '+w+')')}all+=a;ok+=b;console.log(k,b+'/'+a)}console.log('tong',ok+'/'+all);console.log(res.join('\n'));
