#!/usr/bin/env bun
// 拉取自托管 UI 字体：从 Google Fonts 取 woff2 分片与 unicode-range，
// 落到 web/public/fonts/ 并由 Google 的 CSS 生成 web/src/styles/fonts.css。
// Google 对中文字体按 unicode-range 切片且返回可变字体，页面只下载渲染到的分片。

import { mkdir, writeFile, readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join, dirname } from 'node:path';

// 浏览器 UA：Google Fonts 按 UA 返回 woff2 与可变字体版本。
const BROWSER_UA =
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36';

const ROOT = join(import.meta.dir, '..');
const FONT_ROOT = join(ROOT, 'web/public/fonts');
const CSS_OUT = join(ROOT, 'web/src/styles/fonts.css');

// 字体来源清单：order 决定 @font-face 书写顺序，靠后者在重叠 unicode-range 上胜出，
// 因此拉丁字形交给排在最后的 Geist，中日韩字形交给排在前面的 Noto Sans SC。
const SOURCES = [
  {
    family: 'Forge Sans', // 对外单一字体名
    dir: 'noto-sans-sc',
    query: 'Noto+Sans+SC:wght@400;500;600',
    license: 'https://raw.githubusercontent.com/notofonts/noto-cjk/main/Sans/LICENSE',
  },
  {
    family: 'Forge Sans', // 拉丁字形，声明在后覆盖 Noto 的拉丁片段
    dir: 'geist',
    query: 'Geist:wght@400;500;600',
    license: 'https://raw.githubusercontent.com/vercel/geist-font/main/LICENSE.txt',
  },
  {
    family: 'Forge Mono', // 等宽，无中日韩字形，中文回落到 Forge Sans
    dir: 'jetbrains-mono',
    query: 'JetBrains+Mono:wght@400;500;600',
    license: 'https://cdn.jsdelivr.net/gh/JetBrains/JetBrainsMono@master/OFL.txt',
  },
];

/** 带浏览器 UA 请求文本资源。 */
async function fetchText(url) {
  const res = await fetch(url, { headers: { 'User-Agent': BROWSER_UA } });
  if (!res.ok) throw new Error(`GET ${url} -> ${res.status}`);
  return res.text();
}

/** 带浏览器 UA 下载二进制资源。 */
async function fetchBinary(url) {
  const res = await fetch(url, { headers: { 'User-Agent': BROWSER_UA } });
  if (!res.ok) throw new Error(`GET ${url} -> ${res.status}`);
  return new Uint8Array(await res.arrayBuffer());
}

/** 把 Google 返回的 @font-face 块解析成结构化记录。 */
function parseFaces(css) {
  return css
    .split('@font-face')
    .slice(1)
    .map((block) => ({
      style: block.match(/font-style:\s*([^;]+);/)?.[1].trim() ?? 'normal',
      weight: block.match(/font-weight:\s*([^;]+);/)?.[1].trim() ?? '400',
      range: block.match(/unicode-range:\s*([^;]+);/)?.[1].trim() ?? '',
      url: block.match(/url\((https[^)]+)\)/)?.[1] ?? '',
    }))
    .filter((face) => face.url);
}

/** 处理单个字体来源：下载分片并返回其 @font-face 声明。 */
async function buildSource(source) {
  const dirPath = join(FONT_ROOT, source.dir);
  await mkdir(dirPath, { recursive: true });

  const css = await fetchText(
    `https://fonts.googleapis.com/css2?family=${source.query}&display=swap`,
  );
  const faces = parseFaces(css);

  // 同一分片文件被 400/500/600 共用即为可变字体，字重声明合并成一个区间。
  const urlWeights = new Map();
  for (const face of faces) {
    const set = urlWeights.get(face.url) ?? new Set();
    set.add(face.weight);
    urlWeights.set(face.url, set);
  }
  const isVariable = [...urlWeights.values()].every((set) => set.size > 1);

  const fileIndex = new Map();
  for (const url of urlWeights.keys()) {
    const name = `${source.dir}-${fileIndex.size}.woff2`;
    fileIndex.set(url, name);
    const target = join(dirPath, name);
    if (existsSync(target)) continue;
    await writeFile(target, await fetchBinary(url));
  }

  const declared = new Map();
  for (const face of faces) {
    const name = fileIndex.get(face.url);
    const key = `${name}|${face.range}`;
    if (declared.has(key)) continue;
    declared.set(key, {
      name,
      range: face.range,
      style: face.style,
      weight: isVariable ? '100 900' : face.weight,
    });
  }

  const licensePath = join(dirPath, 'OFL.txt');
  if (!existsSync(licensePath)) {
    await writeFile(licensePath, await fetchText(source.license));
  }

  console.log(`${source.dir}: ${fileIndex.size} 个分片${isVariable ? '（可变字体）' : ''}`);

  return [...declared.values()].map(
    (face) => `@font-face {
  font-family: '${source.family}';
  font-style: ${face.style};
  font-weight: ${face.weight};
  font-display: swap;
  src: url('/fonts/${source.dir}/${face.name}') format('woff2');
  unicode-range: ${face.range};
}`,
  );
}

const blocks = [];
for (const source of SOURCES) blocks.push(...(await buildSource(source)));

await mkdir(dirname(CSS_OUT), { recursive: true });
await writeFile(
  CSS_OUT,
  `/* 由 scripts/fetch-fonts.mjs 生成，请勿手改。\n * Forge Sans = Geist（拉丁）+ Noto Sans SC（中日韩），Forge Mono = JetBrains Mono。\n */\n${blocks.join('\n')}\n`,
);

const total = (await readFile(CSS_OUT, 'utf8')).length;
console.log(`fonts.css: ${blocks.length} 条 @font-face，${(total / 1024).toFixed(1)} KB`);
