// 站点公开信息状态。

import { api } from './api.js';

/// 全局站点信息。
export const meta = $state({
  loading: true,
  registrationEnabled: true,
  defaultVisibility: 'private',
  sshEnabled: false,
  sshUrl: null,
  version: '',
});

/// 加载站点信息，通常只在应用启动时调用。
export async function loadMeta() {
  try {
    const data = await api.meta();
    meta.registrationEnabled = data.registration_enabled;
    meta.defaultVisibility = data.default_visibility;
    meta.sshEnabled = data.ssh_enabled;
    meta.sshUrl = data.ssh_url;
    meta.version = data.version;
  } catch {
    // 元信息失败不影响主流程，保留默认值。
  } finally {
    meta.loading = false;
  }
}
