// 仓库上下文状态：左侧导航需要读取当前仓库，避免重复请求详情接口。

/// 当前仓库与当前用户的管理权限。
export const projectContext = $state({
  repository: null,
  canManage: false,
});

/// 仓库详情加载完成后写入上下文。
export function updateProjectContext(repository, canManage) {
  projectContext.repository = repository;
  projectContext.canManage = canManage;
}

/// 离开仓库页时清空上下文。
export function resetProjectContext() {
  projectContext.repository = null;
  projectContext.canManage = false;
}
