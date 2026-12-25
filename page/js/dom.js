// A few short functions for working with the page.

export const byId = id => document.getElementById(id);

// Creates an element. props that are JavaScript properties of the element are assigned, the rest become HTML attributes.
export function create(tag, props = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (name in element) element[name] = value;
    else element.setAttribute(name, value);
  }
  element.append(...children);
  return element;
}

// The message line right under the typing box
export function showMessage(text) {
  byId('message').textContent = text;
}

// The browser may block localStorage. The page still works then, it just does not remember.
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
    // if it cannot be remembered, never mind
  }
}
