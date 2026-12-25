#[cfg(target_arch = "wasm32")]
mod browser;

mod chat_composer;
mod chat_composer_drawer;
mod chat_composer_input;
mod chat_composer_token;
mod chat_composer_token_element;
mod chat_context;
mod chat_dictation_button;
mod chat_layout;
mod chat_layout_scroll_button;
mod chat_message;
mod chat_message_bubble;
mod chat_message_context;
mod chat_message_list;
mod chat_message_metadata;
mod chat_send_button;
mod chat_system_message;

mod use_metered_chat_dictation;

mod chat_tokenized_text;
mod chat_tool_calls;
mod use_chat_dictation;
mod use_chat_stream_scroll;
mod use_speech_recognition;

pub use chat_composer_token::ChatComposerToken;
pub use chat_composer_token_element::{ChatComposerTokenElement, ChatComposerTokenElementProps};
pub use chat_tokenized_text::{ChatTokenizedText, ChatTokenizedTextProps};
pub use chat_tool_calls::{
    ChatToolCallItem, ChatToolCallStatus, ChatToolCalls, ChatToolCallsProps,
};

pub use chat_composer::{ChatComposer, ChatComposerProps};
pub use chat_composer_drawer::{ChatComposerDrawer, ChatComposerDrawerProps};
pub use chat_composer_input::{ChatComposerInput, ChatComposerInputHandle, ChatComposerInputProps};
pub use chat_dictation_button::{
    ChatDictationButton, ChatDictationButtonProps, ChatDictationButtonSize, ChatDictationState,
};
pub use chat_layout::{ChatLayout, ChatLayoutProps, ChatLayoutScrollAction, ChatLayoutScrollRef};
pub use chat_layout_scroll_button::{ChatLayoutScrollButton, ChatLayoutScrollButtonProps};
pub use chat_message::{ChatDensity, ChatMessage, ChatMessageProps, ChatMessageSender};
pub use chat_message_bubble::{
    ChatMessageBubble, ChatMessageBubbleGroup, ChatMessageBubbleProps, ChatMessageBubbleVariant,
};
pub use chat_message_list::{ChatMessageList, ChatMessageListAlign, ChatMessageListProps};
pub use chat_message_metadata::{ChatMessageMetadata, ChatMessageMetadataProps, ChatMessageStatus};
pub use chat_send_button::{ChatSendButton, ChatSendButtonProps, ChatSendButtonSize};
pub use use_chat_dictation::use_chat_dictation;
pub use use_speech_recognition::{SpeechRecognition, use_speech_recognition};

pub use chat_system_message::{
    ChatSystemMessage, ChatSystemMessageProps, ChatSystemMessageVariant,
};
pub use use_metered_chat_dictation::{
    ChatDictation, ChatDictationOptions, use_metered_chat_dictation,
};
