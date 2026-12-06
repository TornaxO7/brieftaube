mod message;
mod message_request;
mod types;
mod user_action;
mod view;

use crate::{
    config::{self, Username},
    datasource::types::{MailPatch, MailPatchType, MailboxPatch, Patches, QueryWindow},
    types::{
        AccountData, AccountId, CachedMail, CachedMailbox, InitMailboxData, MailId, MailKeyword,
        MailboxId, ParentMailboxId, ROOT_MAILBOX_ID, ThreadId,
    },
    ui::{
        Layer, Loadable, Navigation,
        mailfs::types::{
            MailEntry, MailPreview, MailboxEntry, UserEntry,
            column::{
                AccountsColumn, Column, DEFAULT_SECTION_SIZE, MailboxColumn, MailboxColumnEntry,
                ThreadColumn, UserColumn,
            },
        },
        statusbar::{StatusMsgType, StatusbarState},
        utils::keybindmanager::{self, KeybindManager},
    },
};
use crossterm::event::Event;
use ratatui::layout::Size;
use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};
use throbber_widgets_tui::ThrobberState;
use tracing::{debug, error, warn};
use user_action::UserAction;

pub use message::*;
pub use message_request::*;
pub use view::view;

pub struct State {
    keybindings: KeybindManager<UserAction>,
    statusbar: StatusbarState,

    throbber: ThrobberState,
    selection: HashMap<SelectedValue, SelectionCtx>,
    selection_mode: SelectionMode,

    column_stack: Vec<ColumnStackEntry>,
    users: Users,

    column_area_size: Option<Size>,
}

impl State {
    pub fn new() -> (Self, UserEntry) {
        let users = Users::new();
        let initial_user = users.column.get_selected_entry().clone();

        (
            Self {
                statusbar: StatusbarState::new(),
                throbber: ThrobberState::default(),
                selection_mode: SelectionMode::Normal,
                column_stack: vec![ColumnStackEntry::Users],

                users,
                column_area_size: None,

                selection: HashMap::new(),

                keybindings: KeybindManager::new(HashMap::from([
                    ("q", UserAction::Quit),
                    ("j", UserAction::NavigateDown),
                    ("l", UserAction::NavigateRight),
                    ("h", UserAction::NavigateLeft),
                    ("k", UserAction::NavigateUp),
                    ("gg", UserAction::NavigateToTop),
                    ("ge", UserAction::NavigateToBottom),
                    (" ", UserAction::SelectEntryToggle),
                    (":", UserAction::OpenCommandPalette),
                    ("<C-d>", UserAction::NavigateHalfPageDown),
                    ("<C-u>", UserAction::NavigateHalfPageUp),
                ])),
            },
            initial_user,
        )
    }
}

impl Layer<Message, crate::ui::Message> for State {
    fn update(&mut self, msg: Message) -> Vec<crate::ui::Message> {
        self.throbber.calc_next();
        let mut response_msgs = match msg {
            Message::Event(event) => self.handle_event(event),
            Message::SelectedPaletteEntry(entry) => self.handle_selected_palette_entry(entry),
            Message::SetUserAccounts {
                username: to,
                accounts,
            } => self.handle_set_user_accounts(to, accounts),
            Message::InitMailbox {
                username,
                account_id,
                mailbox_id,

                data,
            } => self.handle_init_mailbox(username, account_id, mailbox_id, data),
            Message::SetRootMails {
                username,
                account_id,
                mailbox,
                window,
                result,
            } => self.handle_set_root_mails(username, account_id, mailbox, window, result),
            Message::SetThreadMails {
                username,
                account_id,
                thread_id,
                thread_mails,
            } => self.handle_set_thread_mails(username, account_id, thread_id, thread_mails),
            Message::SetMailPreview {
                username,
                account_id,
                mail_id,
                preview,
            } => self.handle_set_mail_preview(username, account_id, mail_id, preview),
            Message::SetColumnAreaSize(size) => self.handle_set_column_area_size(size),
            Message::Reload => self.handle_reload(),
            Message::CreateMailboxStep(step) => self.handle_create_mailbox_step(step),
            Message::RemoveMailboxes(mailboxes) => self.handle_remove_mailboxes(mailboxes),
            Message::RenameMailboxStep(step) => self.handle_rename_mailbox_step(step),
        };

        response_msgs.extend(self.ensure_right_column_data());

        response_msgs
            .into_iter()
            .map(crate::ui::Message::from)
            .collect()
    }
}

// Message handling
impl State {
    fn handle_event(&mut self, event: Event) -> Vec<crate::ui::Message> {
        match event {
            Event::Mouse(_) | Event::Paste(_) | Event::FocusGained | Event::FocusLost => vec![],
            Event::Resize(_, _) => {
                // TODO: If new height exceeds mails list for mailbox column => query more
                vec![]
            }
            Event::Key(key_event) => match self.keybindings.handle_event(key_event) {
                keybindmanager::HandleEvent::Action(action) => {
                    self.statusbar.reset_pressed_keys();
                    self.handle_user_action(action)
                }
                keybindmanager::HandleEvent::Registered => {
                    self.statusbar.register_key_event(key_event);
                    vec![]
                }
                keybindmanager::HandleEvent::Cancel => {
                    self.statusbar.reset_pressed_keys();
                    vec![]
                }
            },
        }
    }

    #[must_use]
    fn handle_user_action(&mut self, action: UserAction) -> Vec<crate::ui::Message> {
        debug!("{:?}", action);

        match action {
            UserAction::Quit => self.action_quit(),
            UserAction::OpenCommandPalette => self.action_open_command_palette(),
            UserAction::NavigateDown => self.action_navigate_down(),
            UserAction::NavigateUp => self.action_navigate_up(),
            UserAction::NavigateToTop => self.action_navigate_to_top(),
            UserAction::NavigateToBottom => self.action_navigate_to_bottom(),
            UserAction::NavigateRight => self.action_navigate_right(),
            UserAction::NavigateLeft => self.action_navigate_left(),
            UserAction::NavigateHalfPageDown => self.action_navigate_half_page_down(),
            UserAction::NavigateHalfPageUp => self.action_navigate_half_page_up(),

            UserAction::SelectEntryToggle => {
                let mut msgs = self.action_select_entry();
                msgs.extend(self.action_navigate_down());
                msgs
            }
            UserAction::CutSelectedEntries => self.action_cut_selected_entries(),
            UserAction::PasteSelectedEntries => self.action_paste_selected_entries(),

            UserAction::MoveMailboxUp => self.action_move_mailbox_up(),
            UserAction::MoveMailboxDown => self.action_move_mailbox_down(),

            UserAction::ComposeNewMail => self.action_compose_new_mail(),

            UserAction::MarkMailAsSeen => self.action_mark_mail_as_seen(),
            UserAction::MarkMailAsUnseen => self.action_mark_mail_as_unseen(),

            UserAction::ClearSelection => self.action_clear_selection(),
            UserAction::ClearStatusMessage => self.action_clear_status_msg(),

            UserAction::CreateMailbox => self.action_create_mailbox(),
            UserAction::RemoveEmptyMailboxes => self.action_remove_empty_mailboxes(),
            UserAction::RemoveMailboxesWithMails => self.action_remove_mailboxes_with_mails(),
            UserAction::RenameMailbox => self.action_rename_mailbox(),
        }
    }

    fn handle_selected_palette_entry(&mut self, entry: String) -> Vec<crate::ui::Message> {
        let action = UserAction::from_str(entry.as_str()).unwrap();
        self.handle_user_action(action)
    }

    fn handle_set_user_accounts(
        &mut self,
        username: config::Username,
        accounts: color_eyre::Result<Vec<AccountData>>,
    ) -> Vec<crate::ui::Message> {
        match accounts {
            Ok(accounts) => {
                self.users.set_accounts(username, accounts);
            }
            Err(err) => {
                self.users
                    .ctxs
                    .insert(username, Loadable::Error(err.to_string()));
            }
        }
        vec![]
    }

    fn handle_init_mailbox(
        &mut self,
        username: Username,
        account_id: AccountId,
        mailbox_id: ParentMailboxId,
        data: color_eyre::Result<InitMailboxData>,
    ) -> Vec<crate::ui::Message> {
        let mut msgs = vec![];

        match data {
            Ok(InitMailboxData {
                total_threads,
                child_mailboxes,
                first_mails,
            }) => {
                let is_root_mailbox = mailbox_id.is_none();
                if is_root_mailbox {
                    debug_assert!(first_mails.is_empty());
                }

                let mut mailboxes = child_mailboxes
                    .into_iter()
                    .map(MailboxEntry::from)
                    .collect::<Vec<MailboxEntry>>();

                mailboxes.sort_by(|a, b| {
                    if a.sort_order != b.sort_order {
                        a.sort_order.cmp(&b.sort_order)
                    } else {
                        a.name.cmp(&b.name)
                    }
                });

                // fix sort order if not done yet by any other client
                {
                    let used_sort_orders = mailboxes
                        .iter()
                        .map(|mailbox| mailbox.sort_order)
                        .collect::<HashSet<u32>>();

                    if used_sort_orders.len() < mailboxes.len() {
                        tracing::debug!(
                            "Mailboxes not normalized => Sending request for normalizing mailbox sort orders."
                        );

                        msgs.push(
                            MessageRequest::PatchMailAndMailboxes {
                                username: username.clone(),
                                account_id: account_id.clone(),
                                patches: {
                                    let mailbox_patches = mailboxes
                                        .iter()
                                        .enumerate()
                                        .map(|(idx, mailbox)| MailboxPatch {
                                            id: mailbox.id.clone(),
                                            new_name: None,
                                            new_parent_id: None,
                                            new_role: None,
                                            new_sort_order: Some(idx as u32 * 4),
                                        })
                                        .collect();

                                    Patches {
                                        mailbox_patches,
                                        mail_patches: vec![],
                                    }
                                },
                            }
                            .into(),
                        );
                    }
                }

                let Some(account) = self.users.account_ctx_mut(&username, &account_id) else {
                    debug!("Dropping mailbox response: account context is gone.");
                    return msgs;
                };

                match account.mailbox_columns.get_mut(&mailbox_id).unwrap() {
                    Loadable::NotLoaded => unreachable!(),
                    Loadable::Loading | Loadable::Error(_) => {
                        account.mailbox_columns.insert(
                            mailbox_id,
                            Loadable::Loaded(MailboxColumn::new(
                                mailboxes,
                                total_threads,
                                first_mails,
                            )),
                        );
                    }
                    Loadable::Loaded(column) => {
                        column.set_entries(total_threads, mailboxes, first_mails);
                    }
                };
            }
            Err(err) => {
                if let Some(account) = self.users.account_ctx_mut(&username, &account_id) {
                    account
                        .mailbox_columns
                        .insert(mailbox_id, Loadable::Error(err.to_string()));
                }
            }
        };

        msgs
    }

    fn handle_set_root_mails(
        &mut self,
        username: Username,
        account_id: AccountId,
        mailbox_id: MailboxId,
        window: QueryWindow,
        result: color_eyre::Result<Vec<CachedMail>>,
    ) -> Vec<crate::ui::Message> {
        let Some(account) = self.users.account_ctx_mut(&username, &account_id) else {
            debug!("Dropping root mails response: account context is gone.");
            return vec![];
        };

        let column = account
            .mailbox_columns
            .get_mut(&Some(mailbox_id))
            .expect("The mailbox column itself should request this so it must be there.")
            .loaded_mut()
            .expect("Request must've come from a loaded mailbox");

        column.set_mails(window, result);
        vec![]
    }

    fn handle_set_thread_mails(
        &mut self,
        username: Username,
        account_id: AccountId,
        thread_id: ThreadId,
        thread_mails: color_eyre::Result<Vec<CachedMail>>,
    ) -> Vec<crate::ui::Message> {
        let Some(account) = self.users.account_ctx_mut(&username, &account_id) else {
            debug!("Dropping thread response: account context is gone.");
            return vec![];
        };
        let key = thread_id;

        match thread_mails {
            Ok(mails) => {
                let mail_entries = mails.into_iter().map(MailEntry::from).collect();

                match account.thread_columns.get_mut(&key) {
                    Some(column) => match column.loaded_mut() {
                        Some(column) => column.set_mails(mail_entries),
                        None => *column = Loadable::Loaded(ThreadColumn::new(mail_entries)),
                    },
                    None => {
                        account
                            .thread_columns
                            .insert(key, Loadable::Loaded(ThreadColumn::new(mail_entries)));
                    }
                }
            }
            Err(err) => {
                account
                    .thread_columns
                    .insert(key, Loadable::Error(err.to_string()));
            }
        }
        vec![]
    }

    fn handle_set_mail_preview(
        &mut self,
        username: Username,
        account_id: AccountId,
        mail_id: MailId,
        mail_preview: color_eyre::Result<MailPreview>,
    ) -> Vec<crate::ui::Message> {
        let Some(account) = self.users.account_ctx_mut(&username, &account_id) else {
            debug!("Dropping preview response: account context is gone.");
            return vec![];
        };

        let preview = match mail_preview {
            Ok(preview) => Loadable::Loaded(preview),
            Err(err) => Loadable::Error(err.to_string()),
        };

        account.mail_previews.insert(mail_id, preview);

        vec![]
    }

    fn handle_set_column_area_size(&mut self, new_size: Size) -> Vec<crate::ui::Message> {
        self.column_area_size = Some(new_size);
        vec![]
    }

    fn handle_reload(&mut self) -> Vec<crate::ui::Message> {
        if !self
            .column_stack
            .iter()
            .any(|entry| matches!(entry, ColumnStackEntry::Accounts))
        {
            // no account opened yet => nothing account-specific to reload
            return vec![];
        }

        let username = self.get_selected_username();
        let account_id = self.get_selected_account_id();
        let section_size = self.column_area_size.map(|size| size.height as usize);
        let column_stack = self.column_stack.clone();

        let account = self.users.selected_account_ctx_mut();

        let mut loaded_mailboxes = HashSet::new();
        let mut loaded_thread = None;
        let mut loaded_preview = None;
        let mut msgs = Vec::new();

        for entry in column_stack {
            match entry {
                ColumnStackEntry::Users | ColumnStackEntry::Accounts => {}
                ColumnStackEntry::Mailbox(mailbox_id) => {
                    let window = {
                        let mailbox_column = account
                            .mailbox_columns
                            .get(&mailbox_id)
                            .unwrap()
                            .loaded()
                            .unwrap();
                        let range = mailbox_column.get_min_start_max_end(section_size);
                        QueryWindow {
                            start: range.start as u32,
                            limit: range.len(),
                        }
                    };

                    msgs.push(
                        MessageRequest::InitMailbox {
                            username: username.clone(),
                            account_id: account_id.clone(),
                            mailbox_id: mailbox_id.clone(),
                            mail_window: window,
                            mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                        }
                        .into(),
                    );

                    loaded_mailboxes.insert(mailbox_id);
                }
                ColumnStackEntry::Thread(thread_id) => {
                    let column = account
                        .thread_columns
                        .get(&thread_id)
                        .unwrap()
                        .loaded()
                        .unwrap();
                    loaded_preview = Some(column.get_selected_entry().id.clone());

                    msgs.push(
                        MessageRequest::GetThreadMails {
                            username: username.clone(),
                            account_id: account_id.clone(),
                            thread_id: thread_id.clone(),
                            mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                        }
                        .into(),
                    );

                    debug_assert!(loaded_thread.is_none(), "Only one thread column is open");
                    loaded_thread = Some(thread_id);
                }
            }
        }

        // keep only the columns which are visible (and get reloaded)
        account
            .mailbox_columns
            .retain(|mailbox_id, _column| loaded_mailboxes.contains(mailbox_id));
        account
            .thread_columns
            .retain(|thread_id, _column| Some(thread_id) == loaded_thread.as_ref());
        account
            .mail_previews
            .retain(|mail_id, _column| Some(mail_id) == loaded_preview.as_ref());

        // drop the cached columns of all other accounts of this user
        if let Some(user) = self.users.selected_user_ctx_mut() {
            user.ctxs.retain(|id, _account| *id == account_id);
        }

        msgs
    }

    fn handle_create_mailbox_step(&mut self, step: CreateMailboxStep) -> Vec<crate::ui::Message> {
        match step {
            CreateMailboxStep::PromptName(parent, sort_order) => {
                self.statusbar
                    .set_message("[1/2] Creating mailbox".to_string(), StatusMsgType::Loading);

                vec![
                    Navigation::OpenPrompt {
                        description: "Mailbox name".to_string(),
                        map: Box::new(move |name| {
                            Message::CreateMailboxStep(CreateMailboxStep::CreateWithName(
                                name,
                                parent.clone(),
                                sort_order,
                            ))
                            .into()
                        }),
                    }
                    .into(),
                ]
            }
            CreateMailboxStep::CreateWithName(name, parent, sort_order) => {
                vec![
                    MessageRequest::CreateMailbox {
                        username: self.get_selected_username(),
                        account_id: self.get_selected_account_id(),
                        new_mailbox: CachedMailbox::new(name, parent, sort_order),
                    }
                    .into(),
                ]
            }
        }
    }

    fn handle_remove_mailboxes(
        &mut self,
        mailboxes: HashSet<MailboxId>,
    ) -> Vec<crate::ui::Message> {
        let mailbox_to_be_removed = self.column_stack.iter().enumerate().find(
            |(_idx, entry)| matches!(entry, ColumnStackEntry::Mailbox(Some(id)) if mailboxes.contains(&id)),
        );

        if let Some((idx, _entry)) = mailbox_to_be_removed {
            while self.column_stack.len() > idx + 1 {
                self.column_stack.pop();
            }
        }

        if let ColumnStackEntry::Mailbox(mailbox_id) = self.column_stack.last().unwrap() {
            let key = mailbox_id.clone();
            let column = self
                .users
                .selected_account_ctx_mut()
                .mailbox_columns
                .get_mut(&key)
                .unwrap()
                .loaded_mut()
                .unwrap();

            let selected_idx = column.state.selected().unwrap_or(0);

            let next_unremoved_entry_below = column
                .entries[selected_idx..]
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_offset, entry)| !matches!(entry, MailboxColumnEntry::Mailbox(entry) if mailboxes.contains(&entry.id)));

            match next_unremoved_entry_below {
                Some((offset, _entry)) => {
                    column.state.select(Some(selected_idx + offset));
                }
                None => {
                    // try above
                    let next_unremoved_entry_above = column.entries[0..selected_idx]
                            .iter()
                            .rev()
                            .enumerate()
                            .find(|(_offset, entry)| !matches!(entry, MailboxColumnEntry::Mailbox(entry) if mailboxes.contains(&entry.id)));

                    match next_unremoved_entry_above {
                        Some((offset, _entry)) => {
                            column.state.select(Some(selected_idx - offset - 1));
                        }
                        None => {
                            self.column_stack.pop();
                        }
                    }
                }
            }
        }

        vec![Message::Reload.into()]
    }

    fn handle_rename_mailbox_step(&mut self, step: RenameMailboxStep) -> Vec<crate::ui::Message> {
        match step {
            RenameMailboxStep::PromptName(mailbox_id) => {
                vec![
                    Navigation::OpenPrompt {
                        description: "New mailbox name".to_string(),
                        map: Box::new(move |name| {
                            Message::RenameMailboxStep(RenameMailboxStep::RenameMailbox(
                                mailbox_id.clone(),
                                name,
                            ))
                            .into()
                        }),
                    }
                    .into(),
                ]
            }
            RenameMailboxStep::RenameMailbox(mailbox_id, name) => {
                vec![
                    MessageRequest::PatchMailAndMailboxes {
                        username: self.get_selected_username(),
                        account_id: self.get_selected_account_id(),
                        patches: Patches {
                            mail_patches: vec![],
                            mailbox_patches: vec![MailboxPatch {
                                id: mailbox_id,
                                new_name: Some(name),
                                new_parent_id: None,
                                new_role: None,
                                new_sort_order: None,
                            }],
                        },
                    }
                    .into(),
                ]
            }
        }
    }
}

/// Action implementations
impl State {
    fn action_quit(&self) -> Vec<crate::ui::Message> {
        vec![Navigation::Quit.into()]
    }

    fn action_open_command_palette(&self) -> Vec<crate::ui::Message> {
        let entries = UserAction::palette_options();
        vec![
            Navigation::OpenPalette {
                entries,
                map: |entry| Message::SelectedPaletteEntry(entry).into(),
            }
            .into(),
        ]
    }

    fn action_navigate_down(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap().clone() {
            ColumnStackEntry::Users => {
                self.users.column.navigate_down(1);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Accounts => {
                let Some(column) = self
                    .users
                    .selected_user_ctx_mut()
                    .map(|ctx| &mut ctx.accounts_column)
                else {
                    return vec![];
                };

                column.navigate_down(1);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .mailbox_columns
                    .get_mut(&key)
                    .expect("Mailbox column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };
                column.navigate_down(1);

                let mut msgs = Vec::new();
                if let Some(mailbox_id) = mailbox_id {
                    let section_size = self.column_area_size.map(|size| size.height as usize);
                    msgs.extend(column.ensure_loaded_mails(section_size).into_iter().map(
                        |window| {
                            MessageRequest::QueryMails {
                                username: self.get_selected_username(),
                                account_id: self.get_selected_account_id(),
                                mailbox: mailbox_id.clone(),
                                mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                window,
                            }
                            .into()
                        },
                    ));
                }

                msgs.extend(self.ensure_right_column_data());
                msgs
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id;
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .thread_columns
                    .get_mut(&key)
                    .expect("Column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_down(1);
                self.ensure_right_column_data()
            }
        }
    }

    fn action_navigate_up(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap().clone() {
            ColumnStackEntry::Users => {
                self.users.column.navigate_up(1);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Accounts => {
                let Some(column) = self
                    .users
                    .selected_user_ctx_mut()
                    .map(|ctx| &mut ctx.accounts_column)
                else {
                    return vec![];
                };

                column.navigate_up(1);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .mailbox_columns
                    .get_mut(&key)
                    .unwrap()
                    .loaded_mut()
                else {
                    return vec![];
                };
                column.navigate_up(1);

                let mut msgs = Vec::new();
                if let Some(mailbox_id) = mailbox_id {
                    let section_size = self.column_area_size.map(|size| size.height as usize);
                    msgs.extend(column.ensure_loaded_mails(section_size).into_iter().map(
                        |window| {
                            MessageRequest::QueryMails {
                                username: self.get_selected_username(),
                                account_id: self.get_selected_account_id(),
                                mailbox: mailbox_id.clone(),
                                mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                window,
                            }
                            .into()
                        },
                    ));
                }
                msgs.extend(self.ensure_right_column_data());
                msgs
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id;
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .thread_columns
                    .get_mut(&key)
                    .expect("Colum exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_up(1);
                self.ensure_right_column_data()
            }
        }
    }

    fn action_navigate_to_top(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap() {
            ColumnStackEntry::Users => {
                self.users.column.navigate_to_top();
                vec![]
            }
            ColumnStackEntry::Accounts => {
                let Some(column) = self
                    .users
                    .selected_user_ctx_mut()
                    .map(|ctx| &mut ctx.accounts_column)
                else {
                    return vec![];
                };

                column.navigate_to_top();
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .mailbox_columns
                    .get_mut(&key)
                    .unwrap()
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_to_top();
                let mut msgs = Vec::new();
                if let Some(mailbox_id) = mailbox_id {
                    let section_size = self.column_area_size.map(|size| size.height as usize);
                    msgs.extend(column.ensure_loaded_mails(section_size).into_iter().map(
                        |window| {
                            MessageRequest::QueryMails {
                                username: self.get_selected_username(),
                                account_id: self.get_selected_account_id(),
                                mailbox: mailbox_id.clone(),
                                mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                window,
                            }
                            .into()
                        },
                    ));
                }

                msgs.extend(self.ensure_right_column_data());
                msgs
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .thread_columns
                    .get_mut(&key)
                    .expect("Column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_to_top();
                vec![]
            }
        }
    }

    fn action_navigate_to_bottom(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap() {
            ColumnStackEntry::Users => {
                self.users.column.navigate_to_bottom();
                vec![]
            }
            ColumnStackEntry::Accounts => {
                let Some(column) = self
                    .users
                    .selected_user_ctx_mut()
                    .map(|ctx| &mut ctx.accounts_column)
                else {
                    return vec![];
                };
                column.navigate_to_bottom();
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .mailbox_columns
                    .get_mut(&key)
                    .unwrap()
                    .loaded_mut()
                else {
                    return vec![];
                };
                column.navigate_to_bottom();
                let mut msgs = Vec::new();
                if let Some(mailbox_id) = mailbox_id {
                    let section_size = self.column_area_size.map(|size| size.height as usize);
                    msgs.extend(column.ensure_loaded_mails(section_size).into_iter().map(
                        |window| {
                            MessageRequest::QueryMails {
                                username: self.get_selected_username(),
                                account_id: self.get_selected_account_id(),
                                mailbox: mailbox_id.clone(),
                                mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                window,
                            }
                            .into()
                        },
                    ));
                }

                msgs.extend(self.ensure_right_column_data());
                msgs
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .thread_columns
                    .get_mut(&key)
                    .expect("Column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_to_bottom();
                self.ensure_right_column_data()
            }
        }
    }

    fn action_navigate_right(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().cloned().unwrap() {
            ColumnStackEntry::Users => {
                let selected_user = self.users.column.get_selected_entry();

                match self
                    .users
                    .ctxs
                    .get(&selected_user.username)
                    .expect("User context exists")
                {
                    Loadable::Loading => vec![],
                    Loadable::NotLoaded | Loadable::Error(_) => {
                        // retry
                        vec![MessageRequest::GetAccountsOf(selected_user.clone()).into()]
                    }
                    Loadable::Loaded(_) => {
                        self.column_stack.push(ColumnStackEntry::Accounts);
                        self.ensure_right_column_data()
                    }
                }
            }
            ColumnStackEntry::Accounts => {
                self.column_stack
                    .push(ColumnStackEntry::Mailbox(ROOT_MAILBOX_ID));
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id;
                let column = self
                    .users
                    .selected_account_ctx()
                    .mailbox_columns
                    .get(&key)
                    .unwrap()
                    .loaded()
                    .unwrap();
                let Some((_idx, selected_entry)) = column.get_selected_entry() else {
                    // mailbox could be empty
                    return vec![];
                };

                match selected_entry {
                    MailboxColumnEntry::Mailbox(mailbox_data) => {
                        let key = Some(mailbox_data.id.clone());
                        let next_mailbox_column_is_loaded = self
                            .users
                            .selected_account_ctx()
                            .mailbox_columns
                            .get(&key)
                            .unwrap()
                            .loaded()
                            .is_some();

                        if next_mailbox_column_is_loaded {
                            self.column_stack
                                .push(ColumnStackEntry::Mailbox(Some(mailbox_data.id.clone())));
                            self.ensure_right_column_data()
                        } else {
                            vec![]
                        }
                    }
                    MailboxColumnEntry::RootMail(loadable_root_mail) => {
                        if let Some(root_mail) = loadable_root_mail.loaded() {
                            self.column_stack
                                .push(ColumnStackEntry::Thread(root_mail.thread_id.clone()));
                            self.ensure_right_column_data()
                        } else {
                            vec![]
                        }
                    }
                }
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id;

                match self
                    .users
                    .selected_account_ctx()
                    .thread_columns
                    .get(&key)
                    .expect("Column exists")
                {
                    Loadable::NotLoaded => unreachable!("Start loading?"),
                    Loadable::Loading => vec![],
                    Loadable::Error(_) => {
                        unreachable!("Middle column can't be this thread if it's an error")
                    }
                    Loadable::Loaded(column) => {
                        let selected_mail = column.get_selected_entry();
                        let mut msgs = vec![
                            Navigation::OpenReader {
                                username: self.get_selected_username(),
                                account_id: self.get_selected_account_id(),
                                mail_id: selected_mail.id.clone(),
                            }
                            .into(),
                        ];

                        if !selected_mail.keywords.contains(&MailKeyword::Seen) {
                            msgs.push(
                                MessageRequest::PatchMailAndMailboxes {
                                    username: self.get_selected_username(),
                                    account_id: self.get_selected_account_id(),

                                    patches: {
                                        let mail_patches = vec![MailPatch {
                                            id: selected_mail.id.clone(),
                                            new_mailbox_ids: None,
                                            new_keywords: Some(MailPatchType::Patch(vec![(
                                                MailKeyword::Seen,
                                                true,
                                            )])),
                                        }];

                                        Patches {
                                            mailbox_patches: vec![],
                                            mail_patches,
                                        }
                                    },
                                }
                                .into(),
                            );
                        }

                        msgs
                    }
                }
            }
        }
    }

    fn action_navigate_left(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap() {
            ColumnStackEntry::Users => {
                vec![]
            }
            ColumnStackEntry::Accounts
            | ColumnStackEntry::Mailbox(_)
            | ColumnStackEntry::Thread(_) => {
                self.column_stack.pop();
                vec![]
            }
        }
    }

    fn action_navigate_half_page_down(&mut self) -> Vec<crate::ui::Message> {
        let Some(size) = self.column_area_size else {
            return vec![];
        };

        let offset = size.height / 2;

        match self.column_stack.last().unwrap() {
            ColumnStackEntry::Users => {
                self.users.column.navigate_down(offset);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Accounts => {
                let Some(column) = self
                    .users
                    .selected_user_ctx_mut()
                    .map(|ctx| &mut ctx.accounts_column)
                else {
                    return vec![];
                };

                column.navigate_down(offset);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .mailbox_columns
                    .get_mut(&key)
                    .expect("Column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_down(offset);
                let mut msgs = Vec::new();
                if let Some(mailbox_id) = mailbox_id {
                    let section_size = self.column_area_size.map(|size| size.height as usize);
                    msgs.extend(column.ensure_loaded_mails(section_size).into_iter().map(
                        |window| {
                            MessageRequest::QueryMails {
                                username: self.get_selected_username(),
                                account_id: self.get_selected_account_id(),
                                mailbox: mailbox_id.clone(),
                                mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                window,
                            }
                            .into()
                        },
                    ));
                }

                msgs.extend(self.ensure_right_column_data());
                msgs
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .thread_columns
                    .get_mut(&key)
                    .expect("Column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_down(offset);
                self.ensure_right_column_data()
            }
        }
    }

    fn action_navigate_half_page_up(&mut self) -> Vec<crate::ui::Message> {
        let Some(size) = self.column_area_size else {
            return vec![];
        };

        let offset = size.height / 2;

        match self.column_stack.last().unwrap() {
            ColumnStackEntry::Users => {
                self.users.column.navigate_up(offset);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Accounts => {
                let Some(column) = self
                    .users
                    .selected_user_ctx_mut()
                    .map(|ctx| &mut ctx.accounts_column)
                else {
                    return vec![];
                };

                column.navigate_up(offset);
                self.ensure_right_column_data()
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .mailbox_columns
                    .get_mut(&key)
                    .expect("Column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_up(offset);
                let mut msgs = Vec::new();
                if let Some(mailbox_id) = mailbox_id {
                    let section_size = self.column_area_size.map(|size| size.height as usize);
                    msgs.extend(column.ensure_loaded_mails(section_size).into_iter().map(
                        |window| {
                            MessageRequest::QueryMails {
                                username: self.get_selected_username(),
                                account_id: self.get_selected_account_id(),
                                mailbox: mailbox_id.clone(),
                                mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                window,
                            }
                            .into()
                        },
                    ));
                }

                msgs.extend(self.ensure_right_column_data());
                msgs
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .thread_columns
                    .get_mut(&key)
                    .expect("Column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                column.navigate_up(offset);
                self.ensure_right_column_data()
            }
        }
    }

    fn action_select_entry(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap() {
            ColumnStackEntry::Users | ColumnStackEntry::Accounts => {
                self.statusbar.set_message(
                    "This action can be only applied to threads, mails and mailboxes.".to_string(),
                    StatusMsgType::Error,
                );
                return vec![];
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .mailbox_columns
                    .get_mut(&key)
                    .expect("Mailbox column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                let Some((_idx, selected_entry)) = column.get_selected_entry_mut() else {
                    return vec![];
                };

                match selected_entry {
                    MailboxColumnEntry::Mailbox(mailbox) => {
                        let selected = SelectedValue::Mailbox(mailbox.id.clone());
                        if self.selection.remove(&selected).is_none() {
                            self.selection.insert(
                                selected,
                                SelectionCtx {
                                    parent_mailbox: mailbox_id.clone(),
                                },
                            );
                        }
                    }
                    MailboxColumnEntry::RootMail(loadable_mail) => {
                        let Some(thread_id) =
                            loadable_mail.loaded().map(|mail| mail.thread_id.clone())
                        else {
                            return vec![];
                        };

                        let key = thread_id;
                        let Some(column) = self
                            .users
                            .selected_account_ctx_mut()
                            .thread_columns
                            .get_mut(&key)
                            .expect("Thread column exists")
                            .loaded_mut()
                        else {
                            return vec![];
                        };

                        for mail in column.mails.iter_mut() {
                            let selected = SelectedValue::Mail(mail.id.clone());
                            if self.selection.remove(&selected).is_none() {
                                self.selection.insert(
                                    selected,
                                    SelectionCtx {
                                        parent_mailbox: mailbox_id.clone(),
                                    },
                                );
                            }
                        }
                    }
                }
            }
            ColumnStackEntry::Thread(thread_id) => {
                let key = thread_id.clone();

                let Some(column) = self
                    .users
                    .selected_account_ctx_mut()
                    .thread_columns
                    .get_mut(&key)
                    .expect("Thread column exists")
                    .loaded_mut()
                else {
                    return vec![];
                };

                let ColumnStackEntry::Mailbox(parent_mailbox) = self
                    .column_stack
                    .iter()
                    .rev()
                    .skip(1)
                    .next()
                    .cloned()
                    .unwrap()
                else {
                    unreachable!();
                };

                let mail = column.get_selected_entry_mut();

                let selected = SelectedValue::Mail(mail.id.clone());
                if self.selection.remove(&selected).is_none() {
                    self.selection
                        .insert(selected, SelectionCtx { parent_mailbox });
                }
            }
        };

        vec![]
    }

    fn action_cut_selected_entries(&mut self) -> Vec<crate::ui::Message> {
        let mut msgs = vec![];

        if self.selection.is_empty() {
            msgs.extend(self.action_select_entry());
        }

        self.selection_mode = SelectionMode::Cut;
        vec![]
    }

    fn action_paste_selected_entries(&mut self) -> Vec<crate::ui::Message> {
        if !matches!(self.selection_mode, SelectionMode::Cut) {
            error!("Can't paste selected entries. Not in selection-cut-mode.");
            self.statusbar.set_message(
                "You need to cut the selected entries first.".to_string(),
                StatusMsgType::Error,
            );
            return vec![];
        }

        if self.selection.is_empty() {
            warn!("Selection is empty. Skipping pasting.");
            return vec![];
        }

        let ColumnStackEntry::Mailbox(new_parent_mailbox) =
            self.column_stack.last().cloned().unwrap()
        else {
            const MSG: &str = "You can only paste the cut-selected entries in a mailbox!";
            error!(MSG);

            self.statusbar
                .set_message(MSG.to_string(), StatusMsgType::Error);
            return vec![];
        };

        let mut mailbox_patches = vec![];
        let mut mail_patches = vec![];

        for (selection, ctx) in self.selection.drain() {
            match selection {
                SelectedValue::Mailbox(mailbox_id) => {
                    mailbox_patches.push(MailboxPatch {
                        id: mailbox_id,
                        new_name: None,
                        new_parent_id: Some(new_parent_mailbox.clone()),
                        new_role: None,
                        new_sort_order: None,
                    });
                }
                SelectedValue::Mail(mail_id) => match new_parent_mailbox.clone() {
                    None => {
                        warn!(
                            "You can't paste/move mails to the root-mailbox! Mail movement will be skipped..."
                        )
                    }
                    Some(new_parent_mailbox) => {
                        mail_patches.push(MailPatch {
                            id: mail_id,
                            new_mailbox_ids: Some(MailPatchType::Patch(vec![
                                (new_parent_mailbox.clone(), true),
                                (ctx.parent_mailbox.clone().unwrap(), false),
                            ])),
                            new_keywords: None,
                        });
                    }
                },
            }
        }

        self.selection_mode = SelectionMode::Normal;

        let mut msgs = self.action_clear_selection();

        msgs.push(
            MessageRequest::PatchMailAndMailboxes {
                username: self.get_selected_username(),
                account_id: self.get_selected_account_id(),
                patches: Patches {
                    mailbox_patches,
                    mail_patches,
                },
            }
            .into(),
        );

        msgs
    }

    fn action_move_mailbox_up(&mut self) -> Vec<crate::ui::Message> {
        self.move_mailbox_inner(|idx| idx - 1, UserAction::NavigateUp)
    }

    fn action_move_mailbox_down(&mut self) -> Vec<crate::ui::Message> {
        self.move_mailbox_inner(|idx| idx + 1, UserAction::NavigateDown)
    }

    fn action_compose_new_mail(&mut self) -> Vec<crate::ui::Message> {
        vec![
            Navigation::OpenComposer {
                username: self.get_selected_username(),
                account_id: self.get_selected_account_id(),
                mail_id: None,
            }
            .into(),
        ]
    }

    fn action_mark_mail_as_seen(&mut self) -> Vec<crate::ui::Message> {
        let mut msgs = Vec::with_capacity(2);
        if self.selection.is_empty() {
            msgs.extend(self.action_select_entry());
        }

        // TODO: Filter out mails which already have tags
        let ids: Vec<MailId> = self
            .selection
            .drain()
            .filter_map(|(value, _ctx)| match value {
                SelectedValue::Mailbox(_mailbox_id) => {
                    warn!("Can't mark a mailbox as 'unseen'.");
                    None
                }
                SelectedValue::Mail(mail_id) => Some(mail_id),
            })
            .collect();

        msgs.push(
            MessageRequest::PatchMailAndMailboxes {
                username: self.get_selected_username(),
                account_id: self.get_selected_account_id(),

                patches: {
                    let mail_patches = ids
                        .into_iter()
                        .map(|id| MailPatch {
                            id,
                            new_mailbox_ids: None,
                            new_keywords: Some(MailPatchType::Patch(vec![(
                                MailKeyword::Seen,
                                true,
                            )])),
                        })
                        .collect();

                    Patches {
                        mailbox_patches: vec![],
                        mail_patches,
                    }
                },
            }
            .into(),
        );

        msgs
    }

    fn action_mark_mail_as_unseen(&mut self) -> Vec<crate::ui::Message> {
        let mut msgs = Vec::with_capacity(2);
        if self.selection.is_empty() {
            msgs.extend(self.action_select_entry());
        }

        let ids: Vec<MailId> = self
            .selection
            .drain()
            .filter_map(|(value, _ctx)| match value {
                SelectedValue::Mailbox(_mailbox_id) => {
                    warn!("Can't mark a mailbox as 'seen'.");
                    None
                }
                SelectedValue::Mail(mail_id) => Some(mail_id),
            })
            .collect();

        msgs.push(
            MessageRequest::PatchMailAndMailboxes {
                username: self.get_selected_username(),
                account_id: self.get_selected_account_id(),

                patches: {
                    let mail_patches = ids
                        .into_iter()
                        .map(|id| MailPatch {
                            id,
                            new_mailbox_ids: None,
                            new_keywords: Some(MailPatchType::Patch(vec![(
                                MailKeyword::Seen,
                                false,
                            )])),
                        })
                        .collect();

                    Patches {
                        mailbox_patches: vec![],
                        mail_patches,
                    }
                },
            }
            .into(),
        );

        msgs
    }

    fn action_clear_selection(&mut self) -> Vec<crate::ui::Message> {
        self.selection.clear();
        self.selection_mode = SelectionMode::Normal;
        vec![]
    }

    fn action_clear_status_msg(&mut self) -> Vec<crate::ui::Message> {
        self.statusbar.clear_message();
        vec![]
    }

    fn action_create_mailbox(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap() {
            ColumnStackEntry::Users | ColumnStackEntry::Accounts | ColumnStackEntry::Thread(_) => {
                todo!("Throw error ");
            }
            ColumnStackEntry::Mailbox(parent_of_new_mailbox) => {
                let key = parent_of_new_mailbox.clone();
                let Some(column) = self
                    .users
                    .selected_account_ctx()
                    .mailbox_columns
                    .get(&key)
                    .unwrap()
                    .loaded()
                else {
                    return vec![];
                };

                let amount_mailboxes = column.get_amount_mailboxes();
                let sort_order = if amount_mailboxes > 0 {
                    let Some(MailboxColumnEntry::Mailbox(last_mailbox)) =
                        column.get_entry(amount_mailboxes - 1)
                    else {
                        unreachable!();
                    };

                    last_mailbox.sort_order + 1
                } else {
                    0
                };

                vec![
                    Message::CreateMailboxStep(CreateMailboxStep::PromptName(
                        parent_of_new_mailbox.clone(),
                        sort_order,
                    ))
                    .into(),
                ]
            }
        }
    }

    fn action_remove_empty_mailboxes(&mut self) -> Vec<crate::ui::Message> {
        self.remove_mailbox_inner(false)
    }

    fn action_remove_mailboxes_with_mails(&mut self) -> Vec<crate::ui::Message> {
        self.remove_mailbox_inner(true)
    }

    fn action_rename_mailbox(&mut self) -> Vec<crate::ui::Message> {
        let ColumnStackEntry::Mailbox(id) = self.column_stack.last().unwrap() else {
            self.statusbar.set_message(
                "You need to be in a mailbox-column to execute this action.".to_string(),
                StatusMsgType::Error,
            );
            return vec![];
        };

        let key = id.clone();
        let Some(column) = self
            .users
            .selected_account_ctx()
            .mailbox_columns
            .get(&key)
            .unwrap()
            .loaded()
        else {
            return vec![];
        };

        let Some((_idx, selected_entry)) = column.get_selected_entry() else {
            return vec![];
        };

        match selected_entry {
            MailboxColumnEntry::RootMail(_) => {
                self.statusbar.set_message(
                    "You need to select a mailbox to execute this".to_string(),
                    StatusMsgType::Error,
                );
                return vec![];
            }
            MailboxColumnEntry::Mailbox(mailbox_entry) => {
                vec![
                    Message::RenameMailboxStep(RenameMailboxStep::PromptName(
                        mailbox_entry.id.clone(),
                    ))
                    .into(),
                ]
            }
        }
    }
}

// helpers
impl State {
    fn get_selected_username(&self) -> Username {
        self.users.column.get_selected_entry().username.clone()
    }

    fn get_selected_account_id(&self) -> AccountId {
        self.users
            .selected_user_ctx()
            .expect("Accounts of the selected user are loaded")
            .accounts_column
            .get_selected_entry()
            .id
            .clone()
    }

    /// Depending on what is selected in the middle column it will return the suitable requests so that the
    /// right column can display things.
    fn ensure_right_column_data(&mut self) -> Vec<crate::ui::Message> {
        match self.column_stack.last().unwrap().clone() {
            ColumnStackEntry::Users => {
                let selected_user = self.users.column.get_selected_entry();

                if self.users.ctxs.contains_key(&selected_user.username) {
                    vec![]
                } else {
                    self.users
                        .ctxs
                        .insert(selected_user.username.clone(), Loadable::Loading);

                    vec![MessageRequest::GetAccountsOf(selected_user.clone()).into()]
                }
            }
            ColumnStackEntry::Accounts => {
                let key = ROOT_MAILBOX_ID;

                if self
                    .users
                    .selected_account_ctx()
                    .mailbox_columns
                    .contains_key(&key)
                {
                    vec![]
                } else {
                    self.users
                        .selected_account_ctx_mut()
                        .mailbox_columns
                        .insert(key.clone(), Loadable::Loading);

                    vec![
                        MessageRequest::InitMailbox {
                            username: self.get_selected_username(),
                            account_id: self.get_selected_account_id(),
                            mailbox_id: ROOT_MAILBOX_ID,
                            mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                            mail_window: QueryWindow {
                                start: 0,
                                limit: self
                                    .column_area_size
                                    .map(|size| size.height as usize)
                                    .unwrap_or(DEFAULT_SECTION_SIZE),
                            },
                        }
                        .into(),
                    ]
                }
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let key = mailbox_id;
                let Some(middle_mailbox_column) = self
                    .users
                    .selected_account_ctx()
                    .mailbox_columns
                    .get(&key)
                    .expect("Middle column must exist!")
                    .loaded()
                else {
                    return vec![];
                };

                let Some((_idx, middle_column_selected_entry)) =
                    middle_mailbox_column.get_selected_entry()
                else {
                    return vec![];
                };

                match middle_column_selected_entry {
                    MailboxColumnEntry::Mailbox(mailbox_data) => {
                        let mailbox_id = mailbox_data.id.clone();
                        let key = Some(mailbox_id.clone());

                        if self
                            .users
                            .selected_account_ctx()
                            .mailbox_columns
                            .contains_key(&key)
                        {
                            vec![]
                        } else {
                            self.users
                                .selected_account_ctx_mut()
                                .mailbox_columns
                                .insert(key.clone(), Loadable::Loading);

                            vec![
                                MessageRequest::InitMailbox {
                                    username: self.get_selected_username(),
                                    account_id: self.get_selected_account_id(),
                                    mailbox_id: Some(mailbox_id),
                                    mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                    mail_window: QueryWindow {
                                        start: 0,
                                        limit: self
                                            .column_area_size
                                            .map(|size| size.height as usize)
                                            .unwrap_or(DEFAULT_SECTION_SIZE),
                                    },
                                }
                                .into(),
                            ]
                        }
                    }
                    MailboxColumnEntry::RootMail(loadable_root_mail) => match loadable_root_mail {
                        Loadable::NotLoaded | Loadable::Loading | Loadable::Error(_) => {
                            vec![]
                        }
                        Loadable::Loaded(root_mail) => {
                            let thread_id = root_mail.thread_id.clone();
                            let key = thread_id.clone();

                            if self
                                .users
                                .selected_account_ctx()
                                .thread_columns
                                .contains_key(&key)
                            {
                                vec![]
                            } else {
                                self.users
                                    .selected_account_ctx_mut()
                                    .thread_columns
                                    .insert(key.clone(), Loadable::Loading);

                                vec![
                                    MessageRequest::GetThreadMails {
                                        username: self.get_selected_username(),
                                        account_id: self.get_selected_account_id(),
                                        thread_id,
                                        mail_properties: MailEntry::MAIL_PROPERTIES.to_vec(),
                                    }
                                    .into(),
                                ]
                            }
                        }
                    },
                }
            }
            ColumnStackEntry::Thread(thread_id) => {
                let thread_key = thread_id;
                let Some(column) = self
                    .users
                    .selected_account_ctx()
                    .thread_columns
                    .get(&thread_key)
                    .unwrap()
                    .loaded()
                else {
                    return vec![];
                };
                let selected_mail = column.get_selected_entry();

                let mail_id = selected_mail.id.clone();
                let preview_key = mail_id.clone();
                if self
                    .users
                    .selected_account_ctx()
                    .mail_previews
                    .contains_key(&preview_key)
                {
                    vec![]
                } else {
                    self.users
                        .selected_account_ctx_mut()
                        .mail_previews
                        .insert(preview_key.clone(), Loadable::Loading);

                    let username = self.get_selected_username();
                    let account_id = self.get_selected_account_id();

                    vec![
                        MessageRequest::GetMail {
                            username: username.clone(),
                            account_id: account_id.clone(),
                            mail_id: mail_id.clone(),
                            properties: MailPreview::MAIL_PROPERTIES.to_vec(),
                            callback: Box::new(
                                move |cached_mail: color_eyre::Result<CachedMail>| {
                                    Message::SetMailPreview {
                                        username: username.clone(),
                                        account_id: account_id.clone(),
                                        mail_id: mail_id.clone(),
                                        preview: cached_mail.map(MailPreview::from),
                                    }
                                    .into()
                                },
                            ),
                        }
                        .into(),
                    ]
                }
            }
        }
    }

    fn move_mailbox_inner<GetOtherIndex>(
        &mut self,
        get_other_index: GetOtherIndex,
        callback_navigation: UserAction,
    ) -> Vec<crate::ui::Message>
    where
        GetOtherIndex: FnOnce(usize) -> usize,
    {
        let Some(ColumnStackEntry::Mailbox(mailbox_id)) = self.column_stack.last() else {
            const MSG: &str = "Action can be only executed in a mailbox-column.";

            error!(MSG);
            self.statusbar
                .set_message(MSG.to_string(), StatusMsgType::Error);
            return vec![];
        };

        let key = mailbox_id.clone();
        let Some(Loadable::Loaded(column)) =
            self.users.selected_account_ctx().mailbox_columns.get(&key)
        else {
            return vec![];
        };

        let Some((idx, MailboxColumnEntry::Mailbox(mailbox))) = column.get_selected_entry() else {
            const MSG: &str = "This action can be only applied to a mailbox on a mailbox entry.";

            error!(MSG);
            self.statusbar
                .set_message(MSG.to_string(), StatusMsgType::Error);
            return vec![];
        };

        let mut msgs = vec![];

        if 0 < idx && idx + 1 < column.get_amount_mailboxes() {
            let MailboxColumnEntry::Mailbox(entry_over_selected_entry) =
                column.get_entry(get_other_index(idx)).unwrap()
            else {
                unreachable!();
            };

            let username = self.get_selected_username();
            let account_id = self.get_selected_account_id();

            msgs.push(
                MessageRequest::PatchMailAndMailboxes {
                    username: username.clone(),
                    account_id: account_id.clone(),
                    patches: {
                        let mailbox_patches = vec![
                            MailboxPatch {
                                id: mailbox.id.clone(),
                                new_name: None,
                                new_parent_id: None,
                                new_role: None,
                                new_sort_order: Some(entry_over_selected_entry.sort_order),
                            },
                            MailboxPatch {
                                id: entry_over_selected_entry.id.clone(),
                                new_name: None,
                                new_parent_id: None,
                                new_role: None,
                                new_sort_order: Some(mailbox.sort_order),
                            },
                        ];

                        Patches {
                            mailbox_patches,
                            mail_patches: vec![],
                        }
                    },
                }
                .into(),
            );

            msgs.extend(self.handle_user_action(callback_navigation));
        }

        msgs
    }

    fn remove_mailbox_inner(&mut self, on_destroy_remove_mails: bool) -> Vec<crate::ui::Message> {
        let mut msgs = vec![];
        if self.selection.is_empty() {
            msgs.extend(self.action_select_entry());
        }

        let ids = self.selection.drain()
            .filter_map(|(selection, _ctx)| match selection {
                SelectedValue::Mail(_) => {
                    warn!("The 'remove-mailbox-action' is only effective on mailboxes. Skipping mail...");
                    None
                },
                SelectedValue::Mailbox(mailbox_id) => {
                    Some(mailbox_id)
                },
            }).collect::<HashSet<MailboxId>>();

        if ids.is_empty() {
            return vec![];
        }

        vec![
            MessageRequest::RemoveMailboxes {
                username: self.get_selected_username(),
                account_id: self.get_selected_account_id(),
                ids: ids.into_iter().collect(),
                on_destroy_remove_mails,
            }
            .into(),
        ]
    }
}

/// The users column and everything loaded below it.
struct Users {
    column: UserColumn,
    ctxs: HashMap<Username, Loadable<UserCtx>>,
}

impl Users {
    fn new() -> Self {
        let column = UserColumn::new();

        let ctxs = {
            let selected_user = column.get_selected_entry().clone();

            HashMap::from([(selected_user.username, Loadable::Loading)])
        };

        Self { column, ctxs }
    }

    fn set_accounts(&mut self, username: Username, accounts: Vec<AccountData>) {
        self.ctxs
            .insert(username, Loadable::Loaded(UserCtx::new(accounts)));
    }

    /// The context of the selected user, if its accounts are loaded.
    fn selected_user_ctx(&self) -> Option<&UserCtx> {
        let username = &self.column.get_selected_entry().username;
        self.ctxs.get(username)?.loaded()
    }

    fn selected_user_ctx_mut(&mut self) -> Option<&mut UserCtx> {
        let username = &self.column.get_selected_entry().username;
        self.ctxs.get_mut(username)?.loaded_mut()
    }

    /// The context of the selected account.
    fn selected_account_ctx(&self) -> &AccountCtx {
        let user = self
            .selected_user_ctx()
            .expect("Accounts of the selected user are loaded");
        let account_id = &user.accounts_column.get_selected_entry().id;

        user.ctxs
            .get(account_id)
            .expect("Context of the selected account exists")
    }

    /// Like [`Self::selected_account_ctx`], but mutable.
    fn selected_account_ctx_mut(&mut self) -> &mut AccountCtx {
        let user = self.selected_user_ctx_mut().unwrap();
        let account_id = &user.accounts_column.get_selected_entry().id;

        user.ctxs.get_mut(account_id).unwrap()
    }

    /// The context of a specific account. Used by response handlers, which must route by the
    /// account the request was sent for, not by the current selection.
    fn account_ctx_mut(
        &mut self,
        username: &Username,
        account_id: &AccountId,
    ) -> Option<&mut AccountCtx> {
        self.ctxs
            .get_mut(username)?
            .loaded_mut()?
            .ctxs
            .get_mut(account_id)
    }
}

/// Everything loaded for one user: its accounts and the columns of each opened account.
struct UserCtx {
    accounts_column: AccountsColumn,
    ctxs: HashMap<AccountId, AccountCtx>,
}

impl UserCtx {
    fn new(accounts: Vec<AccountData>) -> Self {
        let ctxs = accounts
            .iter()
            .map(|account| (account.id.clone(), AccountCtx::default()))
            .collect();

        Self {
            accounts_column: AccountsColumn::new(accounts),
            ctxs,
        }
    }
}

/// The loaded columns of one account.
#[derive(Default)]
struct AccountCtx {
    mailbox_columns: HashMap<ParentMailboxId, Loadable<MailboxColumn>>,
    thread_columns: HashMap<ThreadId, Loadable<ThreadColumn>>,
    mail_previews: HashMap<MailId, Loadable<MailPreview>>,
}

#[derive(strum::Display, Debug, Clone, Copy)]
enum SelectionMode {
    Normal,
    Cut,
}

#[derive(Debug, Clone, Hash)]
enum ColumnStackEntry {
    Users,
    Accounts,
    Mailbox(ParentMailboxId),
    Thread(ThreadId),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum SelectedValue {
    Mailbox(MailboxId),
    Mail(MailId),
}

#[derive(Debug)]
struct SelectionCtx {
    pub parent_mailbox: ParentMailboxId,
}
