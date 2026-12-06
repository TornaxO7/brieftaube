use std::collections::HashSet;

use crate::{
    config::Username,
    datasource::types::QueryWindow,
    types::{
        AccountData, AccountId, CachedMail, InitMailboxData, MailId, MailboxId, ParentMailboxId,
        ThreadId,
    },
    ui::mailfs::types::MailPreview,
};
use crossterm::event::Event;
use ratatui::layout::Size;

#[derive(Debug)]
pub enum Message {
    Reload,

    Event(Event),

    SetUserAccounts {
        username: Username,
        accounts: color_eyre::Result<Vec<AccountData>>,
    },

    InitMailbox {
        username: Username,
        account_id: AccountId,
        mailbox_id: ParentMailboxId,

        data: color_eyre::Result<InitMailboxData>,
    },

    SetRootMails {
        username: Username,
        account_id: AccountId,
        mailbox: MailboxId,

        window: QueryWindow,
        result: color_eyre::Result<Vec<CachedMail>>,
    },
    SetThreadMails {
        username: Username,
        account_id: AccountId,
        thread_id: ThreadId,

        thread_mails: color_eyre::Result<Vec<CachedMail>>,
    },
    SetMailPreview {
        username: Username,
        account_id: AccountId,
        mail_id: MailId,

        preview: color_eyre::Result<MailPreview>,
    },

    SelectedPaletteEntry(String),

    SetColumnAreaSize(Size),

    CreateMailboxStep(CreateMailboxStep),
    RemoveMailboxes(HashSet<MailboxId>),
    RenameMailboxStep(RenameMailboxStep),
}

impl From<Message> for crate::ui::Message {
    fn from(msg: Message) -> Self {
        Self::Mailfs(msg)
    }
}

type SortOrder = u32;

#[derive(Debug)]
pub enum CreateMailboxStep {
    PromptName(ParentMailboxId, SortOrder),
    CreateWithName(String, ParentMailboxId, SortOrder),
}

#[derive(Debug)]
pub enum RenameMailboxStep {
    PromptName(MailboxId),
    RenameMailbox(MailboxId, String),
}
