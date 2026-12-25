//! Huấn luyện mô hình: đếm bộ ba âm tiết từ văn bản, tỉa theo lượng thông tin, ghi tệp nhị phân gọn.
//! Chạy: train <thư mục dữ liệu> <tệp ra> <số bigram> <số trigram> <trọng số lời nói> [bỏ phần cuối wiki để thử]
use std::collections::HashMap;
use std::fs;
use vilex_core::syl::*;

const DIG: [&str; 11] = [
    "không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín", "mốt",
];

fn sort_count(mut v: Vec<u64>) -> Vec<(u64, u32)> {
    let n = v.len();
    let k = 4;
    let sz = n.div_ceil(k).max(1);
    std::thread::scope(|s| {
        for c in v.chunks_mut(sz) {
            s.spawn(move || c.sort_unstable());
        }
    });
    let parts: Vec<&[u64]> = v.chunks(sz).collect();
    let mut at = vec![0usize; parts.len()];
    let mut o: Vec<(u64, u32)> = vec![];
    loop {
        let mut m = u64::MAX;
        for (i, p) in parts.iter().enumerate() {
            if at[i] < p.len() {
                m = m.min(p[at[i]]);
            }
        }
        if m == u64::MAX {
            break;
        }
        let mut c = 0;
        for (i, p) in parts.iter().enumerate() {
            while at[i] < p.len() && p[at[i]] == m {
                at[i] += 1;
                c += 1;
            }
        }
        o.push((m, c));
    }
    o
}
fn merge(ls: Vec<(Vec<(u64, u32)>, f32)>) -> Vec<(u64, f32)> {
    let mut at = vec![0usize; ls.len()];
    let mut o = vec![];
    loop {
        let mut m = u64::MAX;
        for (i, p) in ls.iter().enumerate() {
            if at[i] < p.0.len() {
                m = m.min(p.0[at[i]].0);
            }
        }
        if m == u64::MAX {
            return o;
        }
        let mut c = 0.0;
        for (i, p) in ls.iter().enumerate() {
            if at[i] < p.0.len() && p.0[at[i]].0 == m {
                c += p.0[at[i]].1 as f32 * p.1;
                at[i] += 1;
            }
        }
        o.push((m, c));
    }
}
fn canon(r: &Rules, w: &str) -> Option<String> {
    let (b, t) = parse(w)?;
    if r.level(&b, t) > 0 {
        Some(format!("{b}{t}"))
    } else {
        None
    }
}
/// cắt thành các đoạn, bỏ dãy chữ số đọc thành lời của viwik18
fn segs<'a>(t: &'a str, wiki: bool, f: &mut dyn FnMut(&[&'a str])) {
    for s in t.split(if wiki { "  " } else { "\n" }) {
        let w: Vec<&str> = s
            .split(|c: char| c.is_whitespace())
            .filter(|x| !x.is_empty())
            .collect();
        if !wiki {
            for q in w.split(|x| !x.chars().all(|c| c.is_alphabetic())) {
                if !q.is_empty() {
                    f(q);
                }
            }
            continue;
        }
        let mut i = 0;
        let mut a = 0;
        while i < w.len() {
            if DIG.contains(&w[i]) {
                let mut j = i;
                while j < w.len() && DIG.contains(&w[j]) {
                    j += 1;
                }
                if j - i >= 2 {
                    if i > a {
                        f(&w[a..i]);
                    }
                    a = j;
                }
                i = j;
            } else {
                i += 1;
            }
        }
        if a < w.len() {
            f(&w[a..]);
        }
    }
}
fn put_table(out: &mut Vec<u8>, items: &[(u64, u8)]) {
    let m = (items.len() as f64 / 0.88) as usize + 1;
    let mut fp = vec![0u16; m];
    let mut c = vec![0u8; m];
    for &(k, q) in items {
        let h = vilex_core::model::mix(k);
        let mut i = ((h >> 20) % m as u64) as usize;
        let f = (h as u16) | 1;
        while fp[i] != 0 {
            i = (i + 1) % m;
        }
        fp[i] = f;
        c[i] = q;
    }
    let mut b = vec![];
    for x in fp {
        b.extend(x.to_le_bytes());
    }
    b.extend(c);
    sec(out, &(m as u32).to_le_bytes());
    sec(out, &b);
}
fn sec(o: &mut Vec<u8>, b: &[u8]) {
    o.extend((b.len() as u32).to_le_bytes());
    o.extend(b);
}
fn q(p: f64) -> u8 {
    (-(p.ln()) * 12.0).round().clamp(0.0, 255.0) as u8
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = &a[1];
    let (n2, n3, tw): (usize, usize, f32) = (
        a[3].parse().unwrap(),
        a[4].parse().unwrap(),
        a[5].parse().unwrap(),
    );
    let r = Rules::new();
    let mut fs_: Vec<_> = fs::read_dir(format!("{d}/wiki"))
        .unwrap()
        .map(|x| x.unwrap().path())
        .collect();
    fs_.sort();
    let wiki: Vec<String> = fs_
        .iter()
        .map(|p| String::from_utf8_lossy(&fs::read(p).unwrap()).into_owned())
        .collect();
    let ted = fs::read_to_string(format!("{d}/talk.txt")).unwrap_or_default();
    // từ vựng
    let cnt = |t: &str, w: bool| {
        let mut m: HashMap<String, u32> = HashMap::new();
        segs(t, w, &mut |s| {
            for x in s {
                if let Some(c) = m.get_mut(*x) {
                    *c += 1
                } else {
                    m.insert(x.to_string(), 1);
                }
            }
        });
        m
    };
    let maps: Vec<HashMap<String, u32>> = std::thread::scope(|s| {
        let hs: Vec<_> = wiki.iter().map(|t| s.spawn(move || cnt(t, true))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut tot: HashMap<String, f32> = HashMap::new();
    for m in &maps {
        for (k, v) in m {
            *tot.entry(k.clone()).or_default() += *v as f32;
        }
    }
    drop(maps);
    for (k, v) in cnt(&ted, false) {
        *tot.entry(k).or_default() += v as f32 * tw.max(1.0);
    }
    let mut sy: HashMap<String, f32> = HashMap::new();
    let mut fo: Vec<(String, f32)> = vec![];
    for (w, c) in &tot {
        if let Some(k) = canon(&r, w) {
            *sy.entry(k).or_default() += c;
        } else if w.len() > 2 && w.bytes().all(|b| b.is_ascii_lowercase()) {
            fo.push((w.clone(), *c));
        }
    }
    // tần suất lời nói (phụ đề) và wordfreq
    let mut sub: HashMap<String, f64> = HashMap::new();
    let mut subt = 0.0;
    for l in fs::read_to_string(format!("{d}/vi_sub.txt"))
        .unwrap()
        .lines()
    {
        let (w, c) = l.rsplit_once(' ').unwrap();
        let c: f64 = c.parse().unwrap();
        if let Some(k) = canon(&r, &w.to_lowercase()) {
            *sub.entry(k).or_default() += c;
            subt += c;
        }
    }
    let mut wf: HashMap<String, f64> = HashMap::new();
    let mut wft = 0.0;
    for l in fs::read_to_string(format!("{d}/vi_wf.txt"))
        .unwrap()
        .lines()
    {
        let (w, c) = l.split_once('\t').unwrap();
        let c: f64 = c.parse().unwrap();
        if let Some(k) = canon(&r, w) {
            *wf.entry(k).or_default() += c;
            wft += c;
        }
    }
    let mut voc: Vec<String> = sy
        .iter()
        .filter(|x| {
            *x.1 >= 12.0 || sub.get(x.0).map_or(false, |c| *c >= 40.0) || wf.contains_key(x.0)
        })
        .map(|x| x.0.clone())
        .collect();
    voc.sort();
    fo.sort_by(|x, y| y.1.total_cmp(&x.1));
    fo.truncate(6000);
    let nsy = voc.len();
    let mut words = vec!["<f>".to_string(), "<s>".to_string()];
    words.extend(voc);
    words.extend(fo.iter().map(|x| x.0.clone()));
    let id: HashMap<&str, u16> = words
        .iter()
        .enumerate()
        .map(|(i, w)| (w.as_str(), i as u16))
        .collect();
    eprintln!("am tiet {nsy} tu ngoai {}", fo.len());
    let mut w2: HashMap<&str, u16> = HashMap::new();
    for w in tot.keys() {
        let i = canon(&r, w)
            .and_then(|k| id.get(k.as_str()).copied())
            .or_else(|| {
                if w.is_ascii() {
                    id.get(w.as_str()).copied()
                } else {
                    None
                }
            })
            .unwrap_or(0);
        w2.insert(w, i);
    }
    let grams = |t: &str, w: bool| {
        let (mut u, mut b, mut c) = (vec![], vec![], vec![]);
        segs(t, w, &mut |s| {
            let (mut x, mut y) = (1u64, 1u64);
            for k in s {
                let z = *w2.get(*k).unwrap_or(&0) as u64;
                u.push(z);
                b.push(y << 16 | z);
                c.push(x << 32 | y << 16 | z);
                x = y;
                y = z;
            }
        });
        (u, b, c)
    };
    #[allow(non_snake_case)]
    let mut L: Vec<[Vec<u64>; 3]> = vec![];
    for g in std::thread::scope(|s| {
        let g = &grams;
        let hs: Vec<_> = wiki.iter().map(|t| s.spawn(move || g(t, true))).collect();
        hs.into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    }) {
        L.push([g.0, g.1, g.2]);
    }
    drop(wiki);
    let t = grams(&ted, false);
    #[allow(non_snake_case)]
    let mut T = [t.0, t.1, t.2];
    let mut cs: Vec<Vec<(u64, f32)>> = vec![];
    for i in 0..3 {
        let mut all = vec![];
        for x in L.iter_mut() {
            all.append(&mut std::mem::take(&mut x[i]));
        }
        let ws = sort_count(all);
        let ts = sort_count(std::mem::take(&mut T[i]));
        cs.push(merge(vec![(ws, 1.0), (ts, tw)]));
    }
    eprintln!("dem xong: {} {} {}", cs[0].len(), cs[1].len(), cs[2].len());
    // xác suất đơn: trộn wiki+nói, phụ đề, wordfreq
    let ut: f64 = cs[0].iter().map(|x| x.1 as f64).sum();
    let uc: HashMap<u64, f64> = cs[0].iter().map(|x| (x.0, x.1 as f64)).collect();
    let p1: Vec<f64> = words
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let c = uc.get(&(i as u64)).copied().unwrap_or(0.0) / ut;
            if i < 2 + nsy {
                0.3 * c
                    + 0.45 * sub.get(w).copied().unwrap_or(0.0) / subt
                    + 0.25 * wf.get(w).copied().unwrap_or(0.0) / wft
                    + 1e-9
            } else {
                c + 1e-9
            }
        })
        .collect();
    let (a2, a3) = (0.4f64, 0.4f64);
    let mut ctx1: HashMap<u64, f64> = HashMap::new();
    for (k, c) in &cs[1] {
        *ctx1.entry(k >> 16).or_default() += *c as f64;
    }
    let mut b2: Vec<(f64, u64, u8)> = vec![];
    let mut pm: HashMap<u64, f32> = HashMap::new();
    for (k, c) in &cs[1] {
        let (x, y) = (k >> 16, k & 65535);
        if *c < 2.0 {
            continue;
        }
        let p = *c as f64 / ctx1[&x];
        let g = *c as f64 * (p.ln() - (a2 * p1[y as usize]).ln());
        if g > 0.0 {
            b2.push((g, *k, q(p)));
        }
    }
    b2.sort_by(|x, y| y.0.total_cmp(&x.0));
    b2.truncate(n2);
    for x in &b2 {
        pm.insert(x.1, (-(x.2 as f32) / 12.0).exp());
    }
    let mut ctx2: HashMap<u64, f64> = HashMap::new();
    {
        let mut i = 0;
        let v = &cs[2];
        while i < v.len() {
            let c = v[i].0 >> 16;
            let mut s = 0.0;
            let mut j = i;
            while j < v.len() && v[j].0 >> 16 == c {
                s += v[j].1 as f64;
                j += 1;
            }
            if s >= 3.0 {
                ctx2.insert(c, s);
            }
            i = j;
        }
    }
    let mut b3: Vec<(f64, u64, u8)> = vec![];
    for (k, c) in &cs[2] {
        if *c < 3.0 {
            continue;
        }
        let (cx, z) = (k >> 16, k & 65535);
        let y = cx & 65535;
        let p = *c as f64 / ctx2[&cx];
        let p2 = pm
            .get(&(y << 16 | z))
            .map(|x| *x as f64)
            .unwrap_or(a2 * p1[z as usize]);
        let g = *c as f64 * (p.ln() - (a3 * p2).ln());
        if g > 0.0 {
            b3.push((g, *k, q(p)));
        }
    }
    b3.sort_by(|x, y| y.0.total_cmp(&x.0));
    b3.truncate(n3);
    eprintln!("giu {} {}", b2.len(), b3.len());
    let mut o = vec![];
    sec(&mut o, words.join("\n").as_bytes());
    sec(&mut o, &(nsy as u32).to_le_bytes());
    sec(&mut o, &p1.iter().map(|p| q(*p)).collect::<Vec<u8>>());
    put_table(
        &mut o,
        &b2.iter().map(|x| (x.1 | 1 << 60, x.2)).collect::<Vec<_>>(),
    );
    put_table(
        &mut o,
        &b3.iter().map(|x| (x.1 | 2 << 60, x.2)).collect::<Vec<_>>(),
    );
    // tiếng Anh: từ và tần suất, cộng bộ ba chữ cái cho từ lạ
    let en: Vec<(String, f64)> = fs::read_to_string(format!("{d}/en_wf.txt"))
        .unwrap()
        .lines()
        .map(|l| {
            let (w, c) = l.split_once('\t').unwrap();
            (w.to_string(), c.parse().unwrap())
        })
        .collect();
    sec(
        &mut o,
        en.iter()
            .map(|x| x.0.as_str())
            .collect::<Vec<_>>()
            .join("\n")
            .as_bytes(),
    );
    sec(&mut o, &en.iter().map(|x| q(x.1)).collect::<Vec<u8>>());
    let mut tr = vec![0.02f64; 27 * 27 * 27];
    for (w, p) in &en {
        let (mut x, mut y) = (0usize, 0usize);
        for c in w.bytes().map(|c| (c - b'a' + 1) as usize).chain([0]) {
            tr[(x * 27 + y) * 27 + c] += p.powf(0.35) * 100.0;
            x = y;
            y = c;
        }
    }
    let mut tb = vec![];
    for c in tr.chunks(27) {
        let s: f64 = c.iter().sum();
        for x in c {
            tb.push((-(x / s).ln() * 24.0).round().clamp(0.0, 255.0) as u8);
        }
    }
    sec(&mut o, &tb);
    fs::write(&a[2], &o).unwrap();
    eprintln!("ghi {} byte", o.len());
}
