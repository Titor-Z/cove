// 代码高亮。
// Shiki 引擎、语法与主题全部按需加载，同时加载 github-light 与 github-dark 两套主题。
// token 只输出 CSS 自定义属性，由 data-theme 选择生效配色，切换主题不需要重新高亮。
// 引擎使用纯 JavaScript 正则实现，不依赖 wasm，避免 oniguruma 内联包在部分浏览器上
// 因缺少 DecompressionStream 与 ReadableStream.bytes 而整体失效。

let highlighterPromise = null;

/// 语言标识到按需加载模块的映射。
const LANG_LOADERS = {
  javascript: () => import('shiki/langs/javascript.mjs'),
  typescript: () => import('shiki/langs/typescript.mjs'),
  tsx: () => import('shiki/langs/tsx.mjs'),
  json: () => import('shiki/langs/json.mjs'),
  rust: () => import('shiki/langs/rust.mjs'),
  python: () => import('shiki/langs/python.mjs'),
  go: () => import('shiki/langs/go.mjs'),
  java: () => import('shiki/langs/java.mjs'),
  c: () => import('shiki/langs/c.mjs'),
  cpp: () => import('shiki/langs/cpp.mjs'),
  csharp: () => import('shiki/langs/csharp.mjs'),
  ruby: () => import('shiki/langs/ruby.mjs'),
  php: () => import('shiki/langs/php.mjs'),
  html: () => import('shiki/langs/html.mjs'),
  css: () => import('shiki/langs/css.mjs'),
  scss: () => import('shiki/langs/scss.mjs'),
  sql: () => import('shiki/langs/sql.mjs'),
  yaml: () => import('shiki/langs/yaml.mjs'),
  toml: () => import('shiki/langs/toml.mjs'),
  markdown: () => import('shiki/langs/markdown.mjs'),
  bash: () => import('shiki/langs/bash.mjs'),
  docker: () => import('shiki/langs/docker.mjs'),
  xml: () => import('shiki/langs/xml.mjs'),
  diff: () => import('shiki/langs/diff.mjs'),
  lua: () => import('shiki/langs/lua.mjs'),
  swift: () => import('shiki/langs/swift.mjs'),
  kotlin: () => import('shiki/langs/kotlin.mjs'),
};

/// 扩展名到语言标识的映射。
const EXTENSIONS = {
  js: 'javascript',
  jsx: 'javascript',
  mjs: 'javascript',
  cjs: 'javascript',
  ts: 'typescript',
  mts: 'typescript',
  cts: 'typescript',
  tsx: 'tsx',
  json: 'json',
  rs: 'rust',
  py: 'python',
  go: 'go',
  java: 'java',
  c: 'c',
  h: 'c',
  cc: 'cpp',
  cpp: 'cpp',
  cxx: 'cpp',
  hpp: 'cpp',
  hh: 'cpp',
  cs: 'csharp',
  rb: 'ruby',
  php: 'php',
  html: 'html',
  htm: 'html',
  vue: 'html',
  svelte: 'html',
  css: 'css',
  scss: 'scss',
  sass: 'scss',
  sql: 'sql',
  yml: 'yaml',
  yaml: 'yaml',
  toml: 'toml',
  md: 'markdown',
  markdown: 'markdown',
  sh: 'bash',
  bash: 'bash',
  zsh: 'bash',
  dockerfile: 'docker',
  xml: 'xml',
  svg: 'xml',
  diff: 'diff',
  patch: 'diff',
  lua: 'lua',
  swift: 'swift',
  kt: 'kotlin',
  kts: 'kotlin',
};

/// 把 token 样式转为 CSS 自定义属性：默认主题色改名为 `--shiki-light`，
/// `--shiki-dark` 与字体样式原样保留，实际生效值由样式表按主题选择。
function themeStyleOf(htmlStyle) {
  return Object.entries(htmlStyle ?? {})
    .map(([key, value]) => `${key === 'color' ? '--shiki-light' : key}:${value}`)
    .join(';');
}

/// 从文件名推断语言标识，未知时返回空串。
export function languageOf(path) {
  const name = String(path).split('/').pop()?.toLowerCase() ?? '';
  if (name === 'dockerfile') return 'docker';
  if (name === 'makefile') return '';
  const extension = name.includes('.') ? name.split('.').pop() : name;
  return EXTENSIONS[extension] ?? '';
}

/// 初始化高亮器；并发调用共用同一个 Promise。
function getHighlighter() {
  highlighterPromise ??= (async () => {
    const [{ createHighlighterCore }, { createJavaScriptRegexEngine }] = await Promise.all([
      import('shiki/core'),
      import('shiki/engine/javascript'),
    ]);

    return createHighlighterCore({
      themes: [
        import('shiki/themes/github-light.mjs'),
        import('shiki/themes/github-dark.mjs'),
      ],
      langs: [],
      // forgiving 跳过 JavaScript 正则不支持的模式，保证语法包能加载完成。
      engine: createJavaScriptRegexEngine({ forgiving: true }),
    });
  })();

  return highlighterPromise;
}

/// 代码块语言标记的常见写法到语言标识的映射。
const ALIASES = {
  js: 'javascript',
  jsx: 'javascript',
  ts: 'typescript',
  tsx: 'tsx',
  sh: 'bash',
  shell: 'bash',
  zsh: 'bash',
  console: 'bash',
  py: 'python',
  rs: 'rust',
  'c++': 'cpp',
  cs: 'csharp',
  yml: 'yaml',
  md: 'markdown',
  dockerfile: 'docker',
  html: 'html',
  xml: 'xml',
  scss: 'scss',
  golang: 'go',
  kt: 'kotlin',
};

/// 把代码块的语言标记规范化为语言标识。
export function normalizeLanguage(value) {
  const name = String(value || '').toLowerCase();
  if (!name) return '';
  return ALIASES[name] ?? name;
}

/// 按行返回高亮结果；语言未知或初始化失败时返回 `null`，由调用方降级为纯文本。
export async function highlightLines(code, path) {
  return highlightLinesByLang(code, languageOf(path));
}

/// 按语言标识返回逐行高亮结果。
export async function highlightLinesByLang(code, language) {
  if (!LANG_LOADERS[language]) return null;

  try {
    const highlighter = await getHighlighter();
    if (!highlighter.getLoadedLanguages().includes(language)) {
      await highlighter.loadLanguage(LANG_LOADERS[language]);
    }

    const { tokens } = highlighter.codeToTokens(code, {
      lang: language,
      themes: { light: 'github-light', dark: 'github-dark' },
    });

    return tokens.map((line) =>
      line.map((token) => ({
        text: token.content,
        style: themeStyleOf(token.htmlStyle),
      })),
    );
  } catch (cause) {
    // 失败时降级为纯文本，但保留日志，避免高亮整体失效时无声无息。
    console.error('[highlight] 高亮失败', language, cause);
    return null;
  }
}
