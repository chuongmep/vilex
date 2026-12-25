// Vài hàm ngắn để làm việc với trang.

export const byId = id => document.getElementById(id);

// Tạo một phần tử. props nào là thuộc tính JavaScript của phần tử thì gán thẳng, còn lại đặt làm thuộc tính HTML.
export function create(tag, props = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (name in element) element[name] = value;
    else element.setAttribute(name, value);
  }
  element.append(...children);
  return element;
}

// Dòng thông báo ngay dưới khung gõ
export function showMessage(text) {
  byId('message').textContent = text;
}

// localStorage có thể bị trình duyệt chặn. Khi đó trang vẫn chạy, chỉ là không nhớ.
export function readStorage(key) {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

export function writeStorage(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // không nhớ được thì thôi
  }
}
