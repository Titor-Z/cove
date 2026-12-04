// DiceBear 本地头像生成。
//
// 该模块体积较大，由 Avatar 组件与资料页动态导入，避免拖慢首屏加载。
// 每种风格单独分包，普通页面只加载当前用户使用的风格。
import { createAvatar } from '@dicebear/core';

// 风格标识与 DiceBear 风格模块的加载器，需与后端白名单一致。
const STYLE_LOADERS = {
  adventurer: () => import('@dicebear/adventurer'),
  avataaars: () => import('@dicebear/avataaars'),
  'big-smile': () => import('@dicebear/big-smile'),
  bottts: () => import('@dicebear/bottts'),
  'fun-emoji': () => import('@dicebear/fun-emoji'),
  lorelei: () => import('@dicebear/lorelei'),
  micah: () => import('@dicebear/micah'),
  notionists: () => import('@dicebear/notionists'),
  'open-peeps': () => import('@dicebear/open-peeps'),
  personas: () => import('@dicebear/personas'),
  'pixel-art': () => import('@dicebear/pixel-art'),
  thumbs: () => import('@dicebear/thumbs'),
};

// 已加载的风格模块。
const styleCache = new Map();

// 缓存生成过的 SVG，避免重复计算。
const svgCache = new Map();

// 缓存上限，防止长时间浏览缩略图导致内存持续增长。
const MAX_CACHE_SIZE = 600;

/// 按需加载风格模块。
function loadStyle(styleId) {
  if (!styleCache.has(styleId)) {
    const load = STYLE_LOADERS[styleId] ?? STYLE_LOADERS.adventurer;
    styleCache.set(styleId, load());
  }
  return styleCache.get(styleId);
}

/// 生成稳定的选项缓存键。
function optionKey(options) {
  return Object.keys(options)
    .sort()
    .map((key) => [key, options[key]])
    .map((entry) => JSON.stringify(entry))
    .join(',');
}

/// 生成 SVG 头像的 data URL。
export async function renderAvatar(styleId, seed, options = {}) {
  const key = `${styleId}:${seed}:${optionKey(options)}`;
  const cached = svgCache.get(key);
  if (cached) return cached;

  const style = await loadStyle(styleId);
  const ready = svgCache.get(key);
  if (ready) return ready;

  // 历史数据可能把集合型选项存成单个字符串，渲染前统一修正。
  const normalized = normalizeOptions(style, options);
  const svg = createAvatar(style, { seed, radius: 50, ...normalized }).toString();
  const dataUrl = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  if (svgCache.size >= MAX_CACHE_SIZE) {
    svgCache.delete(svgCache.keys().next().value);
  }
  svgCache.set(key, dataUrl);
  return dataUrl;
}

/// 一次读取某个风格的多组选项。
///
/// 枚举型返回 `enum`，颜色型返回 `color`，未知键返回空列表。
/// `multiple` 表示该项在 DiceBear 里是集合，赋值时必须传数组。
export async function styleOptionValues(styleId, keys) {
  const style = await loadStyle(styleId);
  const map = {};
  for (const key of keys) {
    map[key] = valuesOf(style.schema?.properties?.[key]);
  }
  return map;
}

/// 把选项值归一化为 DiceBear 要求的集合形式。
///
/// DiceBear 的枚举与颜色选项均为数组型属性；传入裸字符串时会被逐字符解析，
/// 选项不匹配任何变体，最终渲染出大量空白图层。
function normalizeOptions(style, options) {
  const properties = style.schema?.properties ?? {};
  const normalized = {};

  for (const [key, value] of Object.entries(options)) {
    const property = properties[key];
    const needsArray = Boolean(property && (property.items?.enum || property.type === 'array'));
    normalized[key] = needsArray && !Array.isArray(value) ? [value] : value;
  }

  return normalized;
}

/// 把 DiceBear 属性定义转换为统一的可选值描述。
function valuesOf(property) {
  if (!property) return { kind: 'none', values: [], multiple: false };
  if (property.items?.enum) {
    return { kind: 'enum', values: property.items.enum, multiple: true };
  }
  if (property.enum) return { kind: 'enum', values: property.enum, multiple: false };
  if (property.type === 'array' && property.items?.type === 'string') {
    return { kind: 'color', values: property.default ?? [], multiple: true };
  }
  return { kind: 'none', values: [], multiple: false };
}
