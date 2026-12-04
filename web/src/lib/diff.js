// 差异渲染辅助：行号标注与行内字符级差异。

/// 为区块补上新旧行号，并标记成对行的字符级差异。
export function withLineNumbers(hunks) {
  return hunks.map((hunk) => {
    let beforeNo = hunk.before_start;
    let afterNo = hunk.after_start;

    const lines = hunk.lines.map((line) => {
      const row = {
        kind: line.kind,
        text: line.text,
        beforeNo: line.kind === 'addition' ? null : beforeNo,
        afterNo: line.kind === 'deletion' ? null : afterNo,
        segments: null,
      };
      if (line.kind !== 'addition') beforeNo += 1;
      if (line.kind !== 'deletion') afterNo += 1;
      return row;
    });

    return { ...hunk, lines: markInline(lines) };
  });
}

/// 对连续的删除与新增行按顺序配对，标出字符级差异。
function markInline(lines) {
  let index = 0;
  while (index < lines.length) {
    if (lines[index].kind !== 'deletion') {
      index += 1;
      continue;
    }

    const deleteStart = index;
    while (index < lines.length && lines[index].kind === 'deletion') index += 1;
    const addStart = index;
    while (index < lines.length && lines[index].kind === 'addition') index += 1;

    // 删除与新增数量不等时只配对能对齐的部分，多余的整行按全量差异展示。
    const pairs = Math.min(addStart - deleteStart, index - addStart);
    for (let offset = 0; offset < pairs; offset += 1) {
      const removed = lines[deleteStart + offset];
      const added = lines[addStart + offset];
      const [left, right] = splitByCommon(removed.text, added.text);
      removed.segments = left;
      added.segments = right;
    }
  }

  return lines;
}

/// 按公共前缀与公共后缀切分两行文本。
function splitByCommon(left, right) {
  const limit = Math.min(left.length, right.length);

  let head = 0;
  while (head < limit && left[head] === right[head]) head += 1;

  let tail = 0;
  while (tail < limit - head && left[left.length - 1 - tail] === right[right.length - 1 - tail]) {
    tail += 1;
  }

  const build = (text) =>
    [
      { text: text.slice(0, head), changed: false },
      { text: text.slice(head, text.length - tail), changed: true },
      { text: text.slice(text.length - tail), changed: false },
    ].filter((segment) => segment.text.length > 0);

  return [build(left), build(right)];
}

/// 把文件列表整理成带层级的行，便于渲染文件树。
export function flattenFileTree(files) {
  const root = { children: new Map() };

  for (const file of files) {
    const parts = file.path.split('/');
    let node = root;

    parts.forEach((part, index) => {
      const leaf = index === parts.length - 1;
      if (leaf) {
        node.children.set(part, { name: part, file });
        return;
      }

      const existing = node.children.get(part);
      const next = existing?.children ? existing : { name: part, children: new Map() };
      node.children.set(part, next);
      node = next;
    });
  }

  const rows = [];
  const walk = (node, depth) => {
    const entries = [...node.children.values()].sort((left, right) => {
      // 目录排在文件前面，同级按名称排序。
      const leftDir = Boolean(left.children);
      const rightDir = Boolean(right.children);
      if (leftDir !== rightDir) return leftDir ? -1 : 1;
      return left.name.localeCompare(right.name);
    });

    for (const entry of entries) {
      rows.push({ name: entry.name, depth, file: entry.file ?? null });
      if (entry.children) walk(entry, depth + 1);
    }
  };

  walk(root, 0);
  return rows;
}
