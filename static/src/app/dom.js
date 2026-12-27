export const $ = (id) => document.getElementById(id);

export function esc(s) {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export function uid() {
  return Math.random().toString(36).slice(2) + Date.now().toString(36);
}

export function nowSec() { return Math.floor(Date.now() / 1000); }

export function isChatNearBottom() {
  const chat = $('chat');
  return chat.scrollHeight - chat.scrollTop - chat.clientHeight < 96;
}
