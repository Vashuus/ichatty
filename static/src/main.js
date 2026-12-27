import { createChatPage } from './components/pages/chat-page.js';

const app = createChatPage();

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', app.init);
} else {
  app.init();
}
