// 前端入口：挂载应用、启动路由、加载会话。

import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { initRouter } from './lib/router.svelte.js';
import { loadSession } from './lib/session.svelte.js';
import { initTheme } from './lib/theme.svelte.js';

initTheme();
initRouter();
loadSession();

const app = mount(App, {
  target: document.getElementById('app'),
});

export default app;
