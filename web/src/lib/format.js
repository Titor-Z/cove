// 展示格式化工具。

/// 把 RFC3339 时间转换为相对描述。
export function relativeTime(value) {
  if (!value) return '—';
  const time = new Date(value);
  if (Number.isNaN(time.getTime())) return '—';

  const diff = Date.now() - time.getTime();
  const minute = 60 * 1000;
  const hour = 60 * minute;
  const day = 24 * hour;

  if (diff < minute) return '刚刚';
  if (diff < hour) return `${Math.floor(diff / minute)} 分钟前`;
  if (diff < day) return `${Math.floor(diff / hour)} 小时前`;
  if (diff < 30 * day) return `${Math.floor(diff / day)} 天前`;

  return time.toLocaleDateString('zh-CN', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  });
}

/// 把 RFC3339 时间转换为完整本地时间。
export function absoluteTime(value) {
  if (!value) return '—';
  const time = new Date(value);
  if (Number.isNaN(time.getTime())) return '—';
  return time.toLocaleString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  });
}

/// 格式化字节数。
export function formatBytes(bytes) {
  if (bytes === null || bytes === undefined) return '';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

/// 取名称首字母作为头像文本。
export function initials(name) {
  if (!name) return '?';
  return name.trim().slice(0, 2).toUpperCase();
}

/// 根据用户名生成稳定的头像底色。
export function avatarColor(name) {
  const palette = [
    '#e2560c',
    '#0e7490',
    '#7c3aed',
    '#b45309',
    '#15803d',
    '#be123c',
    '#4338ca',
  ];
  let hash = 0;
  for (const char of name || '') {
    hash = (hash * 31 + char.charCodeAt(0)) >>> 0;
  }
  return palette[hash % palette.length];
}

/// 截断提交 ID。
export function shortSha(sha) {
  return (sha || '').slice(0, 8);
}

/// 取提交信息首行。
export function commitTitle(message) {
  return (message || '').split('\n')[0];
}

/// 取提交信息正文。
export function commitBody(message) {
  const lines = (message || '').split('\n');
  return lines.slice(1).join('\n').trim();
}
