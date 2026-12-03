// 头像风格元数据与可选分类。
//
// 这里只放轻量配置，DiceBear 生成器与 schema 由 avatar-generator.js
// 动态加载，避免把大体积代码打进首屏。
export const AVATAR_STYLES = [
  {
    id: 'adventurer',
    name: '冒险者',
    creator: 'Lisa Wischofsky',
    license: 'CC BY 4.0',
    source: 'https://www.figma.com/community/file/1184595184137881796',
    licenseUrl: 'https://creativecommons.org/licenses/by/4.0/',
    options: ['hair', 'eyes', 'mouth', 'glasses', 'hairColor', 'skinColor'],
  },
  {
    id: 'avataaars',
    name: '经典',
    creator: 'Pablo Stanley',
    license: 'Free for personal and commercial use',
    source: 'https://avataaars.com/',
    licenseUrl: 'https://avataaars.com/',
    options: ['top', 'clothing', 'clothesColor', 'eyes', 'mouth', 'hairColor', 'skinColor'],
  },
  {
    id: 'big-smile',
    name: '大笑',
    creator: 'Ashley Seo',
    license: 'CC BY 4.0',
    source: 'https://www.figma.com/community/file/881358461963645496',
    licenseUrl: 'https://creativecommons.org/licenses/by/4.0/',
    options: ['hair', 'eyes', 'mouth', 'accessories', 'hairColor', 'skinColor'],
  },
  {
    id: 'bottts',
    name: '机器人',
    creator: 'Pablo Stanley',
    license: 'Free for personal and commercial use',
    source: 'https://bottts.com/',
    licenseUrl: 'https://bottts.com/',
    options: ['top', 'face', 'eyes', 'mouth', 'texture', 'baseColor'],
  },
  {
    id: 'fun-emoji',
    name: '表情',
    creator: 'Davis Uche',
    license: 'CC BY 4.0',
    source: 'https://www.figma.com/community/file/968125295144990435',
    licenseUrl: 'https://creativecommons.org/licenses/by/4.0/',
    options: ['eyes', 'mouth'],
  },
  {
    id: 'lorelei',
    name: '手绘',
    creator: 'Lisa Wischofsky',
    license: 'CC0 1.0',
    source: 'https://www.figma.com/community/file/1198749693280469639',
    licenseUrl: 'https://creativecommons.org/publicdomain/zero/1.0/',
    options: ['hair', 'eyes', 'mouth', 'glasses', 'hairColor', 'skinColor'],
  },
  {
    id: 'micah',
    name: '插画',
    creator: 'Micah Lanier',
    license: 'CC BY 4.0',
    source: 'https://www.figma.com/community/file/829741575478342595',
    licenseUrl: 'https://creativecommons.org/licenses/by/4.0/',
    options: ['hair', 'eyebrows', 'eyes', 'mouth', 'hairColor', 'shirtColor'],
  },
  {
    id: 'notionists',
    name: '线稿',
    creator: 'Zoish',
    license: 'CC0 1.0',
    source: 'https://heyzoish.gumroad.com/l/notionists',
    licenseUrl: 'https://creativecommons.org/publicdomain/zero/1.0/',
    options: ['hair', 'eyes', 'glasses', 'body', 'bodyIcon', 'gesture'],
  },
  {
    id: 'open-peeps',
    name: '简笔',
    creator: 'Pablo Stanley',
    license: 'CC0 1.0',
    source: 'https://www.openpeeps.com/',
    licenseUrl: 'https://creativecommons.org/publicdomain/zero/1.0/',
    options: ['head', 'face', 'accessories', 'clothingColor', 'skinColor'],
  },
  {
    id: 'personas',
    name: '人物',
    creator: 'Draftbit',
    license: 'CC BY 4.0',
    source: 'https://personas.draftbit.com/',
    licenseUrl: 'https://creativecommons.org/licenses/by/4.0/',
    options: ['hair', 'body', 'eyes', 'mouth', 'hairColor', 'skinColor'],
  },
  {
    id: 'pixel-art',
    name: '像素',
    creator: 'DiceBear',
    license: 'CC0 1.0',
    source: 'https://www.dicebear.com',
    licenseUrl: 'https://creativecommons.org/publicdomain/zero/1.0/',
    options: ['hair', 'eyes', 'mouth', 'clothing', 'hat', 'hairColor', 'skinColor'],
  },
  {
    id: 'thumbs',
    name: '拇指',
    creator: 'DiceBear',
    license: 'CC0 1.0',
    source: 'https://www.dicebear.com',
    licenseUrl: 'https://creativecommons.org/publicdomain/zero/1.0/',
    options: ['face', 'eyes', 'mouth', 'shapeColor', 'eyesColor'],
  },
];

// 通用选项标签。
const OPTION_LABELS = {
  accessories: '配饰',
  accessoriesColor: '配饰颜色',
  baseColor: '机身颜色',
  body: '身体',
  bodyIcon: '胸前图案',
  clothesColor: '服装颜色',
  clothing: '服装',
  clothingColor: '服装颜色',
  earrings: '耳环',
  eyebrows: '眉毛',
  eyebrowsColor: '眉毛颜色',
  eyes: '眼睛',
  eyesColor: '眼睛颜色',
  face: '表情',
  facialHair: '胡须',
  gesture: '手势',
  glasses: '眼镜',
  glassesColor: '眼镜颜色',
  hair: '发型',
  hairColor: '发色',
  hat: '帽子',
  hatColor: '帽子颜色',
  head: '头部',
  mouth: '嘴巴',
  nose: '鼻子',
  shapeColor: '背景形状',
  shirtColor: '上衣颜色',
  skinColor: '肤色',
  texture: '纹理',
  top: '顶部',
};

// 个别风格对同名选项有更准确的说法。
const STYLE_LABELS = {
  avataaars: { top: '发型 / 帽子', clothesColor: '服装颜色' },
  bottts: { top: '顶部部件', baseColor: '机身颜色', face: '脸型' },
  'open-peeps': { head: '头部', face: '表情' },
  thumbs: { face: '脸型' },
  'pixel-art': { clothing: '服装', hat: '帽子' },
};

/// 读取选项的中文标签。
export function optionLabel(styleId, key) {
  return STYLE_LABELS[styleId]?.[key] ?? OPTION_LABELS[key] ?? key;
}

// 背景色色板。
export const BACKGROUND_COLORS = [
  'ffffff',
  'f6f6f9',
  'fff3e0',
  'ffe4e6',
  'ffd6e8',
  'ede9fe',
  'dbeafe',
  'd9f2f4',
  'dcfce7',
  'fef9c3',
  'e7e5e4',
  '111827',
];
