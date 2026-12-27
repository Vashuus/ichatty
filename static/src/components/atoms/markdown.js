import { esc } from '../../app/dom.js';

export function renderMarkdown(text) {
  const codeBlocks = [];
  let s = String(text ?? '').replace(/\r\n/g, '\n');

  // Extract fenced code blocks first
  s = s.replace(/```([a-zA-Z0-9_\-+]*)\n([\s\S]*?)```/g, (_, lang, code) => {
    const idx = codeBlocks.length;
    codeBlocks.push({ lang: (lang || '').trim(), code: code.replace(/\n$/, '') });
    return `\n@@CODEBLOCK_${idx}@@\n`;
  });

  // Escape HTML
  s = esc(s);

  // Inline code
  s = s.replace(/`([^`\n]+)`/g, (_, c) => `<code>${c}</code>`);

  // Headings
  s = s.replace(/^#### (.*)$/gm, '<h4>$1</h4>');
  s = s.replace(/^### (.*)$/gm, '<h3>$1</h3>');
  s = s.replace(/^## (.*)$/gm, '<h2>$1</h2>');
  s = s.replace(/^# (.*)$/gm, '<h1>$1</h1>');

  // Blockquotes
  s = s.replace(/(^&gt; ?.*(?:\n&gt; ?.*)*)/gm, (block) => {
    const inner = block.split('\n').map(l => l.replace(/^&gt; ?/, '')).join('<br>');
    return `<blockquote>${inner}</blockquote>`;
  });

  // Links [text](url)
  s = s.replace(/\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)/g, '<a href="$2" target="_blank" rel="noopener noreferrer">$1</a>');

  // Bold / italic
  s = s.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  s = s.replace(/(^|[^\*])\*([^*\n]+)\*(?!\*)/g, '$1<em>$2</em>');

  // Lists
  s = s.replace(/((?:^(?:- |\* |\d+\. ).*(?:\n|$))+)/gm, (block) => {
    const lines = block.trim().split('\n');
    const isOrdered = /^\d+\. /.test(lines[0]);
    const items = lines.map(l => l.replace(/^(?:- |\* |\d+\. )/, '').trim()).filter(Boolean);
    const tag = isOrdered ? 'ol' : 'ul';
    return `<${tag}>${items.map(it => `<li>${it}</li>`).join('')}</${tag}>`;
  });

  // Paragraphs / line breaks
  const parts = s.split(/\n{2,}/).map(p => p.trim()).filter(Boolean);
  s = parts.map(p => {
    if (/^@@CODEBLOCK_\d+@@$/.test(p)) return p;
    if (/^<(h\d|ul|ol|blockquote|pre|div)/.test(p)) return p;
    return `<p>${p.replace(/\n/g, '<br>')}</p>`;
  }).join('\n');

  // Restore code blocks
  s = s.replace(/@@CODEBLOCK_(\d+)@@/g, (_, i) => {
    const b = codeBlocks[Number(i)];
    const lang = b.lang ? esc(b.lang) : 'text';
    const code = esc(b.code);
    return `<div class="code-block" data-code="${encodeURIComponent(b.code)}">` +
      `<div class="code-head"><span class="code-lang">${lang}</span>` +
      `<button class="copy-btn" onclick="window.copyCode(this)">Copy code</button></div>` +
      `<pre><code>${code}</code></pre></div>`;
  });

  return s;
}

export function registerCopyCode() {
  window.copyCode = async (btn) => {
    try {
      const wrap = btn.closest('.code-block');
      const code = decodeURIComponent(wrap.getAttribute('data-code') || '');
      await navigator.clipboard.writeText(code);
      const old = btn.textContent;
      btn.textContent = 'Copied';
      btn.classList.add('copied');
      setTimeout(() => { btn.textContent = old; btn.classList.remove('copied'); }, 1200);
    } catch (e) {
      btn.textContent = 'Error';
      setTimeout(() => { btn.textContent = 'Copy code'; }, 1200);
    }
  };
}
