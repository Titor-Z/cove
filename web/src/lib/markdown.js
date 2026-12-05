// Markdown 渲染。
// marked 与 DOMPurify 按需加载，避免解析库进入首屏包；
// 渲染结果先经 DOMPurify 清洗，避免仓库内容注入脚本。

import { highlightLinesByLang, normalizeLanguage } from './highlight.js';

let enginePromise = null;

/// 按需加载解析与清洗库。
function loadEngine() {
  enginePromise ??= Promise.all([import('marked'), import('dompurify')]).then(
    ([markedModule, purifyModule]) => {
      const { marked } = markedModule;
      marked.setOptions({
        gfm: true,
        breaks: false,
      });
      return { marked, DOMPurify: purifyModule.default };
    },
  );
  return enginePromise;
}

/// 把标题文本转为锚点标识，保留中文与字母数字。
function slugify(text, used) {
  const base =
    text
      .trim()
      .toLowerCase()
      .replace(/[^\p{Letter}\p{Number}\s-]/gu, '')
      .replace(/\s+/g, '-') || 'section';
  // 同名标题追加序号，保证锚点唯一。
  const count = used.get(base) ?? 0;
  used.set(base, count + 1);
  return count === 0 ? base : `${base}-${count}`;
}

/// 渲染 Markdown，并返回正文 HTML 与标题目录。
export async function renderMarkdownDoc(source) {
  const { marked, DOMPurify } = await loadEngine();
  const html = DOMPurify.sanitize(marked.parse(source || ''), {
    USE_PROFILES: { html: true },
    FORBID_TAGS: ['style', 'form', 'input'],
    FORBID_ATTR: ['style', 'srcset'],
  });

  const used = new Map();
  const headings = [];
  const container = document.createElement('div');
  container.innerHTML = html;

  for (const heading of container.querySelectorAll('h1, h2, h3, h4, h5, h6')) {
    const level = Number(heading.tagName.slice(1));
    const text = heading.textContent.trim();
    if (!text) continue;
    const id = slugify(text, used);
    heading.id = id;
    headings.push({ level, text, id });
  }

  await highlightCodeBlocks(container);

  return { html: container.innerHTML, headings };
}

/// 为围栏代码块补上语法高亮，失败时保留纯文本。
async function highlightCodeBlocks(container) {
  const blocks = [...container.querySelectorAll('pre > code')];

  await Promise.all(
    blocks.map(async (block) => {
      const language = normalizeLanguage(languageFromClass(block.className));
      if (!language) return;

      const tokens = await highlightLinesByLang(block.textContent, language);
      if (!tokens) return;

      block.textContent = '';
      tokens.forEach((line, lineIndex) => {
        if (lineIndex > 0) block.append('\n');
        for (const token of line) {
          const span = document.createElement('span');
          span.className = 'tok';
          span.setAttribute('style', token.style);
          span.textContent = token.text;
          block.append(span);
        }
      });
      block.classList.add('shiki');
    }),
  );
}

/// 从 `language-xx` 类名里取出语言标记。
function languageFromClass(className) {
  const match = /language-([\w+#-]+)/.exec(className || '');
  return match ? match[1] : '';
}

/// 渲染 Markdown 为安全 HTML。
export async function renderMarkdown(source) {
  return (await renderMarkdownDoc(source)).html;
}

/// 渲染后取纯文本，用于列表摘要。
export async function markdownToText(source) {
  const html = await renderMarkdown(source);
  return new DOMParser().parseFromString(html, 'text/html').body.textContent.trim();
}
