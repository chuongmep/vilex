// Chạy trong trình duyệt: dựng cửa sổ cài đặt với một trạng thái giả rồi soi bố cục.
// ui-layout.mjs đọc tệp này dạng chữ và đưa vào trang, nên ở đây không import được gì.

const SIZES = { small: [300, 430], wide: [480, 500] };
const TOLERANCE = 0.5; // điểm ảnh, vì trình duyệt làm tròn
const MIN_BUTTON = 24;

const wait = ms => new Promise(resolve => setTimeout(resolve, ms));

// Thay tiến trình Vilex: trả về luôn một trạng thái, và không cho trang đổi cửa sổ thật
function mockScript(state) {
  return `<script>
    const state = ${JSON.stringify(state)};
    history.replaceState = () => {};
    navigator.sendBeacon = () => true;
    window.close = window.resizeTo = window.moveTo = () => {};
    window.fetch = async () => ({ ok: true, json: async () => structuredClone(state) });
  <\/script>`;
}

async function openCase(page, { state, tab, spaced }) {
  const [width, height] = state.rong ? SIZES.wide : SIZES.small;
  const frame = document.createElement('iframe');
  frame.style.cssText = `border:0;width:${width}px;height:${height}px;position:absolute;left:0;top:0`;
  const spacing = spaced ? '<style>body{letter-spacing:.04em}</style>' : '';
  frame.srcdoc = page.replace('<head>', `<head>${mockScript(state)}${spacing}`);
  document.body.replaceChildren(frame);
  await new Promise(resolve => (frame.onload = resolve));

  const { contentWindow: view, contentDocument: doc } = frame;
  for (let i = 0; i < 100 && !doc.getElementById('state').textContent; i++) await wait(10);
  await doc.fonts.ready;
  if (tab === 'words') doc.getElementById('tab-words').click();
  await new Promise(resolve =>
    view.requestAnimationFrame(() => view.requestAnimationFrame(resolve)),
  );
  return { view, doc, width, height };
}

const describe = element => {
  const text = (element.getAttribute('aria-label') || element.textContent || '')
    .trim()
    .replace(/\s+/g, ' ')
    .slice(0, 40);
  const id = element.id ? `#${element.id}` : '';
  return element.tagName.toLowerCase() + id + (text ? ` "${text}"` : '');
};

async function checkCase(page, testCase) {
  const { view, doc, width, height } = await openCase(page, testCase);
  const style = element => view.getComputedStyle(element);

  const problems = new Map();
  const report = (kind, what, detail = '') => {
    const key = `${kind}|${what}`;
    if (!problems.has(key)) problems.set(key, { kind, what, detail });
  };

  const isShown = element => {
    if (!element.getClientRects().length || element.closest('[hidden]')) return false;
    const { visibility, opacity } = style(element);
    return visibility !== 'hidden' && Number(opacity) !== 0;
  };

  // Phần nhìn thấy được của một khung: cắt theo mọi tổ tiên có overflow khác visible
  const clip = (element, { left, top, right, bottom }) => {
    const box = { left, top, right, bottom };
    for (
      let parent = element.parentElement;
      parent && parent !== doc.documentElement;
      parent = parent.parentElement
    ) {
      const { overflowX, overflowY } = style(parent);
      if (overflowX === 'visible' && overflowY === 'visible') continue;
      const edge = parent.getBoundingClientRect();
      box.left = Math.max(box.left, edge.left);
      box.top = Math.max(box.top, edge.top);
      box.right = Math.min(box.right, edge.right);
      box.bottom = Math.min(box.bottom, edge.bottom);
    }
    const visible = box.right - box.left > TOLERANCE && box.bottom - box.top > TOLERANCE;
    return visible ? box : null;
  };

  const textRects = element =>
    [...element.childNodes]
      .filter(node => node.nodeType === Node.TEXT_NODE && node.textContent.trim())
      .flatMap(node => {
        const range = doc.createRange();
        range.selectNodeContents(node);
        return [...range.getClientRects()].filter(rect => rect.width > TOLERANCE);
      });

  // ---- từng ô chữ và nút
  const boxes = [];
  for (const element of doc.body.querySelectorAll('b,p,span,a,button,h1,textarea')) {
    if (!isShown(element)) continue;
    const name = describe(element);
    const isButton = element.tagName === 'BUTTON';
    const own = element.getBoundingClientRect();
    if (element.hasAttribute('data-text') && !element.textContent.trim()) report('trống', name);

    const isBlock = style(element).display !== 'inline';
    const rects = isButton || element.tagName === 'TEXTAREA' ? [own] : textRects(element);
    for (const rect of rects) {
      const escapes =
        rect.left < own.left - 1 ||
        rect.right > own.right + 1 ||
        rect.bottom > own.bottom + 1 ||
        rect.top < own.top - 1;
      if (isBlock && !isButton && escapes) report('tràn', name, 'chữ ra khỏi khung của nó');

      const box = clip(element, rect);
      if (!box) continue;
      const outside =
        box.left < -TOLERANCE ||
        box.top < -TOLERANCE ||
        box.right > width + TOLERANCE ||
        box.bottom > height + TOLERANCE;
      if (outside) report('ngoài', name, `ra ngoài cửa sổ ${width}x${height}`);
      boxes.push({ element, box });
    }

    if (isButton) {
      const tooSmall = own.width < MIN_BUTTON || own.height < MIN_BUTTON;
      if (tooSmall && !element.closest('#words')) {
        report('nhỏ', name, `${Math.round(own.width)}x${Math.round(own.height)}`);
      }
      if (element.scrollWidth > element.clientWidth + 1) {
        report('tràn', name, 'chữ bị cắt trong nút');
      }
    }
  }

  // ---- hai ô bất kỳ không được đè nhau
  boxes.forEach((a, i) => {
    for (const b of boxes.slice(i + 1)) {
      if (a.element.contains(b.element) || b.element.contains(a.element)) continue;
      const overlapX = Math.min(a.box.right, b.box.right) - Math.max(a.box.left, b.box.left);
      const overlapY = Math.min(a.box.bottom, b.box.bottom) - Math.max(a.box.top, b.box.top);
      if (overlapX > TOLERANCE && overlapY > TOLERANCE) {
        report('đè', [describe(a.element), describe(b.element)].sort().join(' với '));
      }
    }
  });

  // ---- khối nào cũng phải chứa hết nội dung của nó
  // Trình duyệt được phép ép một dòng thấp hơn nội dung (flex-shrink), khi đó chữ tràn xuống và đè dòng dưới,
  // có khi chỉ một hai điểm ảnh ở đây mà rõ hơn nhiều trên máy thật
  for (const element of doc.body.querySelectorAll('*')) {
    if (!isShown(element) || element.closest('#words li')) continue;
    const { display, overflowX, overflowY } = style(element);
    if (display === 'inline' || display === 'contents') continue;

    // lề âm cố ý (nút đóng sát mép, thanh cuộn nằm trong phần đệm) thì để kiểm tra ngoài cửa sổ và đè lo
    const hasNegativeMargin = (...sides) =>
      [...element.children].some(child =>
        sides.some(side => parseFloat(style(child)[`margin${side}`]) < 0),
      );
    const { scrollHeight, clientHeight, scrollWidth, clientWidth } = element;
    const tooTall = overflowY === 'visible' && clientHeight > 0 && scrollHeight > clientHeight + 1;
    const tooWide = overflowX === 'visible' && clientWidth > 0 && scrollWidth > clientWidth + 1;
    if (tooTall && !hasNegativeMargin('Top', 'Bottom')) {
      report(
        'tràn',
        describe(element),
        `nội dung cao ${scrollHeight} mà khung chỉ ${clientHeight}`,
      );
    }
    if (tooWide && !hasNegativeMargin('Left', 'Right')) {
      report('tràn', describe(element), `nội dung rộng ${scrollWidth} mà khung chỉ ${clientWidth}`);
    }
  }

  // ---- không phải cuộn mới thấy hết. Danh sách từ thì được cuộn
  const scroller = doc.querySelector(testCase.state.rong ? 'main' : 'aside');
  if (testCase.tab === 'typing' && scroller.scrollHeight > scroller.clientHeight + 1) {
    const detail = `cần ${scroller.scrollHeight} mà chỉ có ${scroller.clientHeight}`;
    report('cuộn', describe(scroller), detail);
  }
  return [...problems.values()];
}

window.checkAll = async (page, cases) => {
  const results = [];
  for (const testCase of cases) {
    results.push({ name: testCase.name, problems: await checkCase(page, testCase) });
  }
  return results;
};
