use crate::{
    types::{MailId, MailKeyword, ParentMailboxId, ROOT_MAILBOX_ID, ThreadId},
    ui::{
        Loadable,
        mailfs::{
            ColumnStackEntry, SelectedValue, SelectionMode,
            types::column::{Column, MailboxColumnEntry},
        },
        statusbar::StatusbarWidget,
    },
    utils::IntoColor,
};
use material_theme_loader::Scheme;
use ratatui::{
    Frame,
    layout::{Constraint, HorizontalAlignment, Layout, Rect},
    style::Style,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Cell, List, ListDirection, ListItem, Paragraph, Row, Table, Wrap},
};
use throbber_widgets_tui::Throbber;

const MAX_DATE_LENGTH: usize = "Jan 10, 1996".len();

const SEPARATION_LINE: &str = "│";
const PLACEHOLDER: &str = " ";

const FOLDER_ICON: &str = "🖿";
const MAIL_UNREAD_ICON: &str = "●";
const PAPERCLIP: &str = "📎";

pub fn view(
    scheme: &Scheme,
    state: &mut super::State,
    frame: &mut Frame,
    area: Rect,
) -> Vec<crate::ui::Message> {
    let [path_area, columns_area, statusbar_area] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);

    render_path(scheme, state, frame, path_area);
    render_columns(scheme, state, frame, columns_area);
    render_statusbar(scheme, state, frame, statusbar_area);

    vec![super::Message::SetColumnAreaSize(columns_area.as_size()).into()]
}

fn render_path(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    let mut path: Vec<Span> = Vec::new();

    for column_entry in state.column_stack.iter().cloned() {
        match column_entry {
            ColumnStackEntry::Users => {}
            ColumnStackEntry::Accounts => {
                let selected_user = &state.users.column.get_selected_entry().username;
                let account = &state
                    .users
                    .ctxs
                    .get(selected_user)
                    .expect("User context exists")
                    .loaded()
                    .unwrap()
                    .accounts_column
                    .get_selected_entry()
                    .name;

                path.push(Span::styled(
                    format!("[{}]:", account.as_str()),
                    Style::new().fg(scheme.primary.into_color()),
                ));
            }
            ColumnStackEntry::Mailbox(mailbox_id) => {
                let column = state
                    .users
                    .selected_account_ctx()
                    .mailbox_columns
                    .get(&mailbox_id)
                    .expect("Column exists")
                    .loaded()
                    .expect("If it's in the center, it must be loaded");

                let Some((_idx, selected_entry)) = column.get_selected_entry() else {
                    break;
                };

                match selected_entry {
                    MailboxColumnEntry::Mailbox(mailbox) => {
                        path.push(Span::styled(
                            format!("/{}", mailbox.name.as_str()),
                            Style::new().fg(scheme.secondary.into_color()),
                        ));
                    }
                    MailboxColumnEntry::RootMail(_root_mail) => continue,
                }
            }
            ColumnStackEntry::Thread(_thread_id) => {
                path.push(Span::styled(
                    "/<Thread>",
                    Style::new().fg(scheme.secondary.into_color()),
                ));
                continue;
            }
        }
    }

    frame.render_widget(
        Paragraph::new(Line::from(path)).block(
            Block::new()
                .borders(Borders::BOTTOM)
                .style(Style::new().fg(scheme.outline.into_color())),
        ),
        area,
    );
}

fn render_statusbar(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    let (layer_name, layer_name_style) = {
        let column_type = match state.column_stack.last().unwrap() {
            ColumnStackEntry::Users => "Users",
            ColumnStackEntry::Accounts => "Accounts",
            ColumnStackEntry::Mailbox(_) => "Mailbox",
            ColumnStackEntry::Thread(_) => "Thread",
        };

        let (mode, style) = match state.selection_mode {
            SelectionMode::Normal => (
                "normal",
                Style::new()
                    .fg(scheme.on_primary_container.into_color())
                    .bg(scheme.primary_container.into_color()),
            ),
            SelectionMode::Cut => (
                "cut",
                Style::new()
                    .fg(scheme.on_error_container.into_color())
                    .bg(scheme.error_container.into_color()),
            ),
        };

        (format!("{}({})", column_type, mode), style)
    };

    frame.render_stateful_widget(
        StatusbarWidget::new(scheme)
            .layer_name(layer_name.as_str())
            .layer_name_style(layer_name_style),
        area,
        &mut state.statusbar,
    );
}

fn render_columns(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    let [left_area, middle_area, right_area] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(area);

    render_left_column(scheme, state, frame, left_area);
    render_middle_column(scheme, state, frame, middle_area);
    render_right_column(scheme, state, frame, right_area);
}

fn render_left_column(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    let Some(prev_last) = state.column_stack.iter().rev().skip(1).next().cloned() else {
        return;
    };

    render_column(scheme, prev_last, state, frame, area);
}

fn render_middle_column(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    let entry = state.column_stack.last().cloned().unwrap();
    render_column(scheme, entry, state, frame, area);
}

fn render_right_column(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    match state.column_stack.last().unwrap() {
        ColumnStackEntry::Users => {
            render_accounts_column(scheme, state, frame, area);
        }
        ColumnStackEntry::Accounts => {
            render_mailbox_column(scheme, ROOT_MAILBOX_ID, state, frame, area);
        }
        ColumnStackEntry::Mailbox(mailbox_id) => {
            let center_column = state
                .users
                .selected_account_ctx()
                .mailbox_columns
                .get(mailbox_id)
                .expect("Column exists")
                .loaded()
                .expect("Center column must be loaded");

            let Some((_idx, entry)) = center_column.get_selected_entry() else {
                return;
            };

            match entry {
                MailboxColumnEntry::Mailbox(mailbox_data) => {
                    render_mailbox_column(scheme, Some(mailbox_data.id.clone()), state, frame, area)
                }
                MailboxColumnEntry::RootMail(loadable) => match loadable {
                    Loadable::NotLoaded => {}
                    Loadable::Loading => render_loading_column(scheme, state, frame, area),
                    Loadable::Loaded(root_mail) => render_thread_column(
                        scheme,
                        root_mail.thread_id.clone(),
                        state,
                        frame,
                        area,
                    ),
                    Loadable::Error(err) => {
                        render_error_column(
                            scheme,
                            frame,
                            area,
                            format!("Can't load thread column:\n{err}"),
                        );
                    }
                },
            }
        }
        ColumnStackEntry::Thread(thread_id) => {
            match state
                .users
                .selected_account_ctx()
                .thread_columns
                .get(thread_id)
                .expect("Column exists")
            {
                Loadable::NotLoaded => unreachable!(),
                Loadable::Loading => {
                    render_loading_column(scheme, state, frame, area);
                }
                Loadable::Loaded(column) => {
                    let mail_id = column.get_selected_entry().id.clone();
                    render_mail_preview(scheme, mail_id, state, frame, area);
                }
                Loadable::Error(err) => frame.render_widget(
                    Paragraph::new(format!("Couldn't load thread:\n{err}"))
                        .wrap(Wrap { trim: false })
                        .style(Style::new().fg(scheme.error.into_color())),
                    area,
                ),
            }
        }
    }
}

fn render_column(
    scheme: &Scheme,
    entry: ColumnStackEntry,
    state: &mut super::State,
    frame: &mut Frame,
    area: Rect,
) {
    match entry {
        ColumnStackEntry::Users => render_users_column(scheme, state, frame, area),
        ColumnStackEntry::Accounts => {
            render_accounts_column(scheme, state, frame, area);
        }
        ColumnStackEntry::Mailbox(mailbox_id) => {
            render_mailbox_column(scheme, mailbox_id, state, frame, area)
        }
        ColumnStackEntry::Thread(thread_id) => {
            render_thread_column(scheme, thread_id, state, frame, area)
        }
    }
}

fn render_users_column(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    let [gutter_area, _padding, content_area] = Layout::horizontal([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(area);

    let rows: Vec<Row<'_>> = {
        let mut rows = Vec::new();

        for user in state.users.column.users.iter() {
            let row = Row::new([Cell::new(user.username.as_str())
                .style(Style::new().fg(scheme.secondary.into_color()))]);

            rows.push(row);
        }

        rows
    };

    let widths = [Constraint::Fill(1)];

    frame.render_stateful_widget(
        Table::new(rows, widths).row_highlight_style(
            Style::new()
                .bg(scheme.primary_container.into_color())
                .fg(scheme.on_primary_container.into_color()),
        ),
        content_area,
        &mut state.users.column.state,
    );

    render_separation_line(scheme, frame, gutter_area);
}

fn render_accounts_column(
    scheme: &Scheme,
    state: &mut super::State,
    frame: &mut Frame,
    area: Rect,
) {
    let selected_user = &state.users.column.get_selected_entry().username;

    let [gutter_area, _padding, content_area] = Layout::horizontal([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(area);

    match state
        .users
        .ctxs
        .get_mut(selected_user)
        .expect("User context exists")
    {
        Loadable::NotLoaded => unreachable!(),
        Loadable::Loading => {
            frame.render_stateful_widget(
                Throbber::default().label("Login user..."),
                content_area,
                &mut state.throbber,
            );

            render_separation_line(scheme, frame, gutter_area);
        }
        Loadable::Error(err) => {
            frame.render_widget(
                Paragraph::new(format!("Couldn't connect to server:\n{}", err))
                    .wrap(Wrap { trim: false })
                    .style(Style::new().fg(scheme.error.into_color())),
                content_area,
            );

            render_separation_line(scheme, frame, gutter_area);
        }
        Loadable::Loaded(user) => {
            let accounts = &mut user.accounts_column;
            let rows: Vec<Row<'_>> = {
                let mut rows = Vec::with_capacity(accounts.len());

                for account in &accounts.accounts {
                    let row = Row::new([Cell::new(account.name.as_str())
                        .style(Style::new().fg(scheme.primary.into_color()))]);

                    rows.push(row);
                }

                rows
            };

            let widths = [Constraint::Fill(1)];

            frame.render_stateful_widget(
                Table::new(rows, widths).row_highlight_style(
                    Style::new()
                        .bg(scheme.primary_container.into_color())
                        .fg(scheme.on_primary_container.into_color()),
                ),
                content_area,
                &mut accounts.state,
            );

            render_separation_line(scheme, frame, gutter_area);
        }
    }
}

fn render_mailbox_column(
    scheme: &Scheme,
    mailbox_id: ParentMailboxId,
    state: &mut super::State,
    frame: &mut Frame,
    area: Rect,
) {
    let mailbox_column = {
        match state
            .users
            .selected_account_ctx_mut()
            .mailbox_columns
            .get_mut(&mailbox_id)
            .expect("Column exists")
        {
            Loadable::NotLoaded => unreachable!(),
            Loadable::Loading => {
                render_loading_column(scheme, state, frame, area);
                render_separation_line(scheme, frame, area);
                return;
            }
            Loadable::Loaded(column) => column,
            Loadable::Error(err) => {
                render_error_column(scheme, frame, area, format!("Couldn't load column:\n{err}"));
                render_separation_line(scheme, frame, area);
                return;
            }
        }
    };

    let [gutter_area, _padding1, content_area, _padding2] = Layout::horizontal([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);

    let widths = [
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(MAX_DATE_LENGTH as u16),
    ];

    let rows = {
        let mut rows = Vec::with_capacity(content_area.height as usize);

        for entry in mailbox_column.entries.iter() {
            let row = match entry {
                MailboxColumnEntry::Mailbox(mailbox) => {
                    let unread_style = if mailbox.unread_mails > 0 {
                        Style::new().fg(scheme.primary_container.into_color())
                    } else {
                        Style::new().fg(scheme.secondary.into_color())
                    };

                    Row::new([
                        Cell::new(FOLDER_ICON).style(unread_style),
                        Cell::new(mailbox.name.as_str()),
                        Cell::new(format!("{}", mailbox.unread_mails)).style(unread_style),
                    ])
                }
                MailboxColumnEntry::RootMail(loadable_mail) => match loadable_mail {
                    Loadable::NotLoaded => Row::new([Cell::from(
                        Text::from("<Mail not requested yet>")
                            .centered()
                            .style(Style::new().italic()),
                    )
                    .column_span(widths.len() as u16)])
                    .style(Style::new().fg(scheme.tertiary.into_color())),
                    Loadable::Loading => {
                        let throbber = Throbber::default()
                            .throbber_style(Style::new().fg(scheme.primary.into_color()))
                            .to_symbol_span(&state.throbber);

                        let line = Cell::from(Line::from(vec![
                            throbber,
                            Span::styled(
                                "Fetching mail...",
                                Style::new().fg(scheme.primary.into_color()),
                            ),
                        ]))
                        .column_span(widths.len() as u16);

                        Row::new([line])
                    }
                    Loadable::Loaded(data) => {
                        let unread_symbol = if !data.keywords.contains(&MailKeyword::Seen) {
                            MAIL_UNREAD_ICON
                        } else {
                            PLACEHOLDER
                        };

                        let (subject, subject_style) =
                            get_subject_cell(scheme, data.subject.as_ref());

                        let received_at = data.received_at.format("%b %e, %Y").to_string();

                        Row::new([
                            Cell::from(unread_symbol)
                                .style(Style::new().fg(scheme.primary_container.into_color())),
                            Cell::from(subject).style(subject_style),
                            Cell::from(received_at)
                                .style(Style::new().fg(scheme.on_tertiary_container.into_color())),
                        ])
                    }
                    Loadable::Error(_) => Row::new([Cell::from("Couldn't fetch mail.")
                        .column_span(widths.len() as u16)
                        .style(Style::new().fg(scheme.error.into_color()))]),
                },
            };

            rows.push(row);
        }

        rows
    };

    frame.render_stateful_widget(
        Table::new(rows, widths).row_highlight_style(
            Style::new()
                .fg(scheme.on_primary_container.into_color())
                .bg(scheme.primary_container.into_color()),
        ),
        content_area,
        &mut mailbox_column.state,
    );

    render_gutter(
        scheme,
        frame,
        gutter_area,
        Some(SelectionCtx {
            mode: state.selection_mode,
            selected: mailbox_column
                .entries
                .iter()
                .skip(mailbox_column.state.offset())
                .map(|entry| match entry {
                    MailboxColumnEntry::Mailbox(mailbox) => state
                        .selection
                        .contains_key(&SelectedValue::Mailbox(mailbox.id.clone())),
                    MailboxColumnEntry::RootMail(mail) => mail
                        .as_ref()
                        .loaded()
                        .map(|mail| {
                            state
                                .selection
                                .contains_key(&SelectedValue::Mail(mail.id.clone()))
                        })
                        .unwrap_or(false),
                }),
        }),
    );
}

fn render_thread_column(
    scheme: &Scheme,
    thread_id: ThreadId,
    state: &mut super::State,
    frame: &mut Frame,
    area: Rect,
) {
    let [gutter_area, _padding, content_area] = Layout::horizontal([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(area);

    match state
        .users
        .selected_account_ctx_mut()
        .thread_columns
        .get_mut(&thread_id)
        .unwrap()
    {
        Loadable::NotLoaded => unreachable!(),
        Loadable::Loading => {
            frame.render_stateful_widget(
                Throbber::default().label("Loading thread"),
                content_area,
                &mut state.throbber,
            );
            render_separation_line(scheme, frame, gutter_area);
        }
        Loadable::Error(err) => {
            frame.render_widget(
                Paragraph::new(err.as_str()).style(Style::new().fg(scheme.error.into_color())),
                content_area,
            );
            render_separation_line(scheme, frame, gutter_area);
        }
        Loadable::Loaded(column) => {
            let widths = [
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(MAX_DATE_LENGTH as u16),
            ];

            let rows: Vec<Row<'_>> = {
                let mut rows = Vec::with_capacity(column.len());

                for mail in &column.mails {
                    let unread_symbol = if !mail.keywords.contains(&MailKeyword::Seen) {
                        MAIL_UNREAD_ICON
                    } else {
                        PLACEHOLDER
                    };

                    let (subject, subject_style) = {
                        let (subject, style) = get_subject_cell(scheme, mail.subject.as_ref());

                        if mail.has_attachment {
                            (format!("{} {}", PAPERCLIP, subject), style)
                        } else {
                            (subject.to_string(), style)
                        }
                    };

                    let received_at = mail.received_at.format("%b %e, %Y").to_string();

                    rows.push(Row::new([
                        Cell::from(unread_symbol)
                            .style(Style::new().fg(scheme.primary_container.into_color())),
                        Cell::from(subject).style(subject_style),
                        Cell::from(received_at)
                            .style(Style::new().fg(scheme.on_tertiary_container.into_color())),
                    ]));
                }

                rows
            };

            frame.render_stateful_widget(
                Table::new(rows, widths).row_highlight_style(
                    Style::new()
                        .bg(scheme.primary_container.into_color())
                        .fg(scheme.on_primary_container.into_color()),
                ),
                content_area,
                &mut column.state,
            );

            render_gutter(
                scheme,
                frame,
                gutter_area,
                Some(SelectionCtx {
                    mode: state.selection_mode,
                    selected: column.mails.iter().skip(column.state.offset()).map(|mail| {
                        state
                            .selection
                            .contains_key(&SelectedValue::Mail(mail.id.clone()))
                    }),
                }),
            );
        }
    }
}

fn render_mail_preview(
    scheme: &Scheme,
    mail_id: MailId,
    state: &mut super::State,
    frame: &mut Frame,
    area: Rect,
) {
    let [gutter_area, content_area] =
        Layout::horizontal([Constraint::Length(1), Constraint::Fill(1)]).areas(area);

    match state
        .users
        .selected_account_ctx()
        .mail_previews
        .get(&mail_id)
        .expect("State is there")
    {
        Loadable::NotLoaded => {
            frame.render_widget(
                Paragraph::new("Preview not loaded yet.")
                    .style(Style::new().fg(scheme.tertiary.into_color())),
                content_area,
            );

            render_separation_line(scheme, frame, gutter_area);
        }
        Loadable::Loading => {
            frame.render_stateful_widget(
                Throbber::default()
                    .label("Loading preview...")
                    .throbber_style(Style::new().fg(scheme.primary.into_color())),
                content_area,
                &mut state.throbber,
            );

            render_separation_line(scheme, frame, gutter_area);
        }
        Loadable::Error(err) => {
            frame.render_widget(
                Paragraph::new(format!("Couldn't load mail preview:\n{err}"))
                    .style(Style::new().fg(scheme.error.into_color())),
                content_area,
            );

            render_separation_line(scheme, frame, gutter_area);
        }
        Loadable::Loaded(mail) => {
            let received_at = mail.received_at.format("%c").to_string();

            // headers
            let header_widths = [
                Constraint::Length("Received at:".len() as u16),
                Constraint::Fill(1),
            ];

            let headers_rows = {
                let mut rows = Vec::with_capacity(5);

                let header_style = Style::new().fg(scheme.primary.into_color()).bold();
                let value_style = Style::new().fg(scheme.secondary.into_color());

                rows.push(Row::new(vec![
                    Cell::from("Received at:").style(header_style),
                    Cell::from(received_at.as_str()).style(value_style),
                ]));

                if let Some(from) = &mail.from {
                    rows.push(Row::new(vec![
                        Cell::from("From:").style(header_style),
                        Cell::from(from.to_string()).style(value_style),
                    ]))
                }

                if let Some(to) = &mail.to {
                    rows.push(Row::new(vec![
                        Cell::from("To:").style(header_style),
                        Cell::from(to.to_string()).style(value_style),
                    ]));
                }

                if let Some(subject) = &mail.subject {
                    rows.push(Row::new(vec![
                        Cell::from("Subject:").style(header_style),
                        Cell::from(subject.as_str()).style(value_style),
                    ]));
                }

                if let Some(cc) = &mail.cc {
                    rows.push(Row::new(vec![
                        Cell::from("Cc:").style(header_style),
                        Cell::from(cc.to_string()).style(value_style),
                    ]));
                }

                if let Some(bcc) = &mail.bcc {
                    rows.push(Row::new(vec![
                        Cell::from("Bcc:").style(header_style),
                        Cell::from(bcc.to_string()).style(value_style),
                    ]));
                }

                rows
            };

            let [headers_area, rest] = {
                Layout::vertical([
                    Constraint::Length(headers_rows.len() as u16 + 1),
                    Constraint::Fill(1),
                ])
                .spacing(1)
                .areas(content_area)
            };

            frame.render_widget(
                Table::new(headers_rows, header_widths).block(
                    Block::new()
                        .title(" Headers ")
                        .title_alignment(HorizontalAlignment::Center)
                        .borders(Borders::TOP)
                        .style(Style::new().fg(scheme.outline.into_color())),
                ),
                headers_area,
            );

            // preview
            let rest_area = if !mail.preview.trim().is_empty() {
                let [preview_area, rest] = Layout::vertical([
                    Constraint::Length(mail.preview.lines().count() as u16 + 1),
                    Constraint::Fill(1),
                ])
                .spacing(1)
                .areas(rest);

                frame.render_widget(
                    Paragraph::new(mail.preview.as_str())
                        .style(Style::new().fg(scheme.secondary.into_color()))
                        .block(
                            Block::new()
                                .title(" Content (preview) ")
                                .title_alignment(HorizontalAlignment::Center)
                                .borders(Borders::TOP)
                                .style(Style::new().fg(scheme.outline.into_color())),
                        )
                        .wrap(Wrap { trim: false }),
                    preview_area,
                );

                rest
            } else {
                rest
            };

            // attachments
            if !mail.attachments.is_empty() {
                let widths = [
                    Constraint::Length(2),
                    Constraint::Fill(1),
                    Constraint::Length("123,1 KB".len() as u16),
                ];

                let rows: Vec<Row<'_>> = mail
                    .attachments
                    .iter()
                    .map(|attachment| {
                        let paperclip = Cell::from(PAPERCLIP)
                            .style(Style::new().fg(scheme.secondary.into_color()));
                        let name = Cell::from(attachment.name.as_str())
                            .style(Style::new().fg(scheme.primary.into_color()));
                        let size =
                            Cell::from(Text::from(format_size(attachment.size)).right_aligned())
                                .style(Style::new().fg(scheme.tertiary.into_color()));

                        Row::new([paperclip, name, size])
                    })
                    .collect();

                frame.render_widget(
                    Table::new(rows, widths).block(
                        Block::new()
                            .title(" Attachments ")
                            .title_alignment(HorizontalAlignment::Center)
                            .borders(Borders::TOP)
                            .style(Style::new().fg(scheme.outline.into_color())),
                    ),
                    rest_area,
                );
            }
        }
    }

    render_separation_line(scheme, frame, gutter_area);
}

fn render_separation_line(scheme: &Scheme, frame: &mut Frame, area: Rect) {
    render_gutter(
        scheme,
        frame,
        area,
        None::<SelectionCtx<std::iter::Empty<bool>>>,
    );
}

fn render_gutter<SelectionIterator: Iterator<Item = bool>>(
    scheme: &Scheme,
    frame: &mut Frame,
    area: Rect,
    ctx: Option<SelectionCtx<SelectionIterator>>,
) {
    let list_items = {
        let mut list_items = Vec::with_capacity(area.height as usize);

        if let Some(ctx) = ctx {
            for is_selected in ctx.selected.take(area.height as usize) {
                let style = if is_selected {
                    match ctx.mode {
                        SelectionMode::Normal => Style::new().bg(scheme.tertiary.into_color()),
                        SelectionMode::Cut => Style::new().bg(scheme.error.into_color()),
                    }
                } else {
                    Style::new()
                };

                list_items.push(ListItem::new(SEPARATION_LINE).style(style));
            }
        }

        if list_items.len() < area.height as usize {
            list_items.resize(area.height as usize, ListItem::new(SEPARATION_LINE));
        }

        list_items
    };

    frame.render_widget(
        List::new(list_items).direction(ListDirection::TopToBottom),
        area,
    );
}

fn render_loading_column(scheme: &Scheme, state: &mut super::State, frame: &mut Frame, area: Rect) {
    const LABEL: &str = "Loading column";

    let area = area.centered(
        Constraint::Length(LABEL.len() as u16),
        Constraint::Length(1),
    );

    frame.render_stateful_widget(
        Throbber::default()
            .label("Loading column")
            .style(Style::new().fg(scheme.primary.into_color())),
        area,
        &mut state.throbber,
    );
}

fn render_error_column(scheme: &Scheme, frame: &mut Frame, area: Rect, msg: String) {
    let area = {
        let max_width = msg.lines().map(|line| line.len()).max().unwrap_or(0);
        let height = msg.lines().count();
        area.centered(
            Constraint::Length(max_width as u16),
            Constraint::Length(height as u16),
        )
    };

    frame.render_widget(
        Paragraph::new(msg)
            .wrap(Wrap { trim: true })
            .style(Style::new().fg(scheme.error.into_color())),
        area,
    );
}

fn format_size(size: usize) -> String {
    const UNITS: [(usize, &str); 3] = [(1_000_000_000, "GB"), (1_000_000, "MB"), (1_000, "KB")];

    for (unit, suffix) in UNITS {
        if size >= unit {
            let tenths = (size * 10 + unit / 2) / unit;
            if tenths >= 10 {
                return format!("{},{} {suffix}", tenths / 10, tenths % 10);
            }
        }
    }

    format!("{size} B")
}

fn get_subject_cell<'a>(scheme: &Scheme, subject: Option<&'a String>) -> (&'a str, Style) {
    match subject {
        Some(subject) => {
            let subject = subject.trim();

            if subject.is_empty() {
                (
                    "Empty subject",
                    Style::new().fg(scheme.error.into_color()).italic(),
                )
            } else {
                (subject, Style::new().fg(scheme.primary.into_color()))
            }
        }
        None => (
            "Empty subject",
            Style::new().fg(scheme.error.into_color()).italic(),
        ),
    }
}

struct SelectionCtx<SelectionIterator: Iterator<Item = bool> = std::iter::Empty<bool>> {
    pub mode: SelectionMode,
    pub selected: SelectionIterator,
}
