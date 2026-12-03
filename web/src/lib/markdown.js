// Markdown 渲染。
// 先由 marked 转成 HTML，再用 DOMPurify 清洗，避免仓库内容注入脚本。

import DOMPurify from 'dompurify';
import { marked } from 'marked';

marked.setOptions({
  gfm: true,
  breaks: false,
});

/// 渲染 Markdown 为安全 HTML。
export function renderMarkdown(source) {
  const raw = marked.parse(source || '');
  return DOMPurify.sanitize(raw, {
    USE_PROFILES: { html: true },
    FORBID_TAGS: ['style', 'form', 'input'],
    FORBID_ATTR: ['style', 'srcset'],
  });
}
