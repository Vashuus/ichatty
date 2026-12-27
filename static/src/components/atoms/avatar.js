import { esc } from '../../app/dom.js';

export function avatarURL(value) {
  const v = String(value || '').trim();
  if (v.startsWith('data:image/') || /^https?:\/\//i.test(v)) return v;
  return '';
}

export function validateAvatar(value) {
  const v = String(value || '').trim();
  if (!v) return '';
  if (v.startsWith('data:image/')) return v.length <= 200000 ? v : null;
  if (/^https?:\/\//i.test(v)) return v.length <= 2048 ? v : null;
  return [...v].length <= 16 ? v : null;
}

export function avatarContent(avatar, label) {
  const url = avatarURL(avatar);
  if (url) return `<img src="${esc(url)}" alt="${esc(label || 'Assistant')}" />`;
  const glyph = String(avatar || '').trim();
  return esc(glyph || '◆');
}
