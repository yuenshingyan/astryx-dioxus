// Tracks message identity separately from transcript height: growing a streaming
// reply must not count as another unread message.
const trackChatNewMessages = area => {
  const messages = area.getElementsByClassName('astryx-chat-message');
  const latestMessage = () => messages[messages.length - 1];
  let last = latestMessage();
  let hasUnread = false;
  return {
    get hasUnread() { return hasUnread; },
    update(isPinned) {
      const latest = latestMessage();
      if (latest && latest !== last && !isPinned) hasUnread = true;
      last = latest;
    },
    dismiss() { hasUnread = false; },
  };
};
