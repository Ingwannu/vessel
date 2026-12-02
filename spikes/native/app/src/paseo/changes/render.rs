//! The Paseo Changes page uses the existing native file headers, line rows,
//! picker, spacing and virtual list. Its callbacks stay on the Paseo entity.

use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement as _, Render, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::assets::Glyph;
use vessel_app_kit::theme::spacing::{S0, S1, S1_5, S2};
use vessel_app_kit::ui::FluentBuilder as _;
use vessel_app_kit::{
    ButtonKind, ButtonState, ComboHandlers, ComboHeader, ComboRow, Leading, PillParts, Side,
    Tokens, Type, TypeExt as _, button_with_kind, combobox, pill_parts,
};
use vessel_app_link::paseo::changes::{Branch, Comparison};
use vessel_app_view::Lang;
use vessel_app_view::workspace::changes::{ChangeRow, FileState, totals};
use vessel_app_view::workspace::diff_rows::DiffBody;
use vessel_proto::workspace::DiffScope;

use super::{BranchList, Changes, Read, View};
use crate::areas::workspace::{diff_row, file_header_frame, note_row};

const COMPARISONS: [Comparison; 3] = [Comparison::Uncommitted, Comparison::Base, Comparison::All];
const PICKER_WIDTH: f32 = 280.0;

impl Render for Changes {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = vessel_app_kit::tokens(cx);
        let comparison_picker = self.comparison_menu(&tokens, window, cx);
        let branch_picker = self.branch_menu(&tokens, window, cx);
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .relative()
            .child(self.toolbar(&tokens, cx))
            .children(self.commit_form(&tokens, window, cx))
            .children(self.commit_success(&tokens))
            .children(self.operation_error.as_ref().map(|error| {
                note_row(error.clone(), &tokens).text_color(tokens.neutral.destructive)
            }))
            .child(self.body(&tokens, cx))
            .children(comparison_picker)
            .children(branch_picker)
    }
}

impl Changes {
    fn toolbar(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> Div {
        let ready = self.read.is_none() && !self.commit.is_pending() && self.client(cx).is_some();
        let mut bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(S2))
            .px(px(S2))
            .py(px(S1))
            .border_b_1()
            .border_color(tokens.neutral.border);
        if let View::Git { status, diff } = &self.view {
            let branch = status
                .branch()
                .map_or(self.lang.workspace().labels().detached, Branch::as_str);
            bar = bar
                .child(
                    pill_parts(
                        "paseo-changes-branches",
                        PillParts {
                            leading: Some(Glyph::Branch),
                            label: Some(branch.to_owned().into()),
                            caret: true,
                            ..PillParts::default()
                        },
                        self.branch_picker.is_open(),
                        false,
                        tokens,
                    )
                    .child(self.branch_picker.anchor())
                    .when(ready, |trigger| {
                        trigger.on_click(cx.listener(|this, _event, window, cx| {
                            this.toggle_branches(window, cx);
                        }))
                    }),
                )
                .child(self.comparison_trigger(ready, tokens, cx))
                .child(self.commit_trigger(status, ready, tokens, cx))
                .child(div().flex_1())
                .children(
                    diff.as_ref()
                        .ok()
                        .filter(|rows| !rows.files.is_empty())
                        .map(|rows| {
                            let count = totals(&rows.files);
                            div()
                                .flex()
                                .items_center()
                                .gap(px(S1_5))
                                .type_(Type::Meta)
                                .text_color(tokens.neutral.foreground_muted)
                                .child(
                                    self.lang
                                        .workspace()
                                        .files(u64::try_from(rows.files.len()).unwrap_or(u64::MAX)),
                                )
                                .child(
                                    div()
                                        .text_color(tokens.st_ready)
                                        .child(format!("+{}", count.added)),
                                )
                                .child(
                                    div()
                                        .text_color(tokens.neutral.destructive)
                                        .child(format!("−{}", count.removed)),
                                )
                        }),
                );
        }
        bar.child(
            button_with_kind(
                "paseo-changes-refresh",
                self.lang.git_labels().refresh,
                ButtonKind::Ghost,
                if ready {
                    ButtonState::Enabled
                } else {
                    ButtonState::Disabled
                },
                tokens,
            )
            .when(ready, |button| {
                button.on_click(cx.listener(|this, _event, window, cx| {
                    this.branch_picker.close_and_restore(window, cx);
                    this.comparison_picker.close();
                    this.load(Read::Refresh, cx);
                }))
            }),
        )
    }

    fn comparison_trigger(
        &self,
        ready: bool,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Stateful<Div> {
        pill_parts(
            "paseo-changes-comparison",
            PillParts {
                label: Some(comparison_label(self.lang, self.mode).into()),
                caret: true,
                ..PillParts::default()
            },
            self.comparison_picker.is_open(),
            false,
            tokens,
        )
        .child(self.comparison_picker.anchor())
        .when(ready, |trigger| {
            trigger.on_click(cx.listener(|this, _event, window, cx| {
                if this.comparison_picker.is_open() {
                    this.comparison_picker.close_and_restore(window, cx);
                } else {
                    this.branch_picker.close();
                    this.comparison_picker.open(None, window, cx);
                }
                cx.notify();
            }))
        })
    }

    fn body(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> Div {
        let words = self.lang.workspace();
        let content = if self.workspace.is_none() {
            note_row(
                match self.lang {
                    Lang::En => "Select a workspace to view changes.",
                    Lang::Ko => "변경 사항을 보려면 작업 공간을 선택하세요.",
                }
                .to_owned(),
                tokens,
            )
            .into_any_element()
        } else {
            match &self.view {
                View::Loading => {
                    note_row(words.labels().loading.to_owned(), tokens).into_any_element()
                }
                View::Directory => note_row(words.labels().not_git_repository.to_owned(), tokens)
                    .into_any_element(),
                View::Failed(error)
                | View::Git {
                    diff: Err(error), ..
                } => note_row(error.clone(), tokens)
                    .text_color(tokens.neutral.destructive)
                    .into_any_element(),
                View::Git { diff: Ok(rows), .. }
                    if rows.files.is_empty() && !rows.omitted_paths =>
                {
                    let scope = match self.mode {
                        Comparison::Uncommitted => DiffScope::Uncommitted,
                        Comparison::Base | Comparison::All => DiffScope::Base { base: None },
                    };
                    note_row(words.scope_empty(&scope).to_owned(), tokens).into_any_element()
                }
                View::Git { diff: Ok(_), .. } => self
                    .list
                    .element(cx.processor(|this: &mut Self, index: usize, _window, cx| {
                        this.row(index, cx)
                    }))
                    .into_any_element(),
            }
        };
        let paths_omitted =
            matches!(&self.view, View::Git { diff: Ok(rows), .. } if rows.omitted_paths);
        div()
            .flex_1()
            .min_h(px(S0))
            .flex()
            .flex_col()
            .when(paths_omitted, |body| {
                body.child(note_row(
                    self.lang.git_labels().changes_more.to_owned(),
                    tokens,
                ))
            })
            .child(div().flex_1().min_h_0().child(content))
    }

    fn row(&self, index: usize, cx: &mut Context<'_, Self>) -> AnyElement {
        let View::Git { diff: Ok(rows), .. } = &self.view else {
            return div().into_any_element();
        };
        let Some(row) = rows.visible.get(index) else {
            return div().into_any_element();
        };
        let tokens = vessel_app_kit::tokens(cx);
        let words = self.lang.workspace();
        match row {
            ChangeRow::File { file, open } => rows.files.get(*file).map_or_else(
                || div().into_any_element(),
                |change| {
                    let path = change.path.clone();
                    file_header_frame(index, change, *open, words, &tokens)
                        .on_click(
                            cx.listener(move |this, _event, _window, cx| this.fold(&path, cx)),
                        )
                        .into_any_element()
                },
            ),
            ChangeRow::Diff { file, row, .. } => {
                let body = rows
                    .files
                    .get(*file)
                    .and_then(|file| rows.bodies.get(&file.path));
                let line = if let Some(FileState::Read(DiffBody::Rows { rows, .. })) = body {
                    rows.get(*row)
                } else {
                    None
                };
                line.map_or_else(
                    || div().into_any_element(),
                    |line| diff_row(line, false, &tokens),
                )
            }
            ChangeRow::Note { note, .. } => {
                note_row(words.file_note(note), &tokens).into_any_element()
            }
        }
    }

    fn branch_menu(
        &self,
        tokens: &Tokens,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) -> Option<AnyElement> {
        if !self.branch_picker.is_open() {
            return None;
        }
        let labels = self.lang.git_labels();
        let View::Git { status, .. } = &self.view else {
            return None;
        };
        let (rows, empty, shown) = match &self.branches {
            BranchList::Waiting => (Vec::new(), labels.reading_branches.into(), None),
            BranchList::Failed(error) => (Vec::new(), error.clone().into(), None),
            BranchList::Ready(branches) => {
                let rows = branches
                    .iter()
                    .map(|branch| ComboRow {
                        leading: Some(Leading::SmallGlyph(Glyph::Branch)),
                        checked: status.branch() == Some(branch),
                        ..ComboRow::new(branch.as_str().to_owned())
                    })
                    .collect();
                (
                    rows,
                    labels.empty_branches.into(),
                    Some(Rc::clone(branches)),
                )
            }
        };
        let header = ComboHeader {
            title: Some(labels.switch_title.into()),
            back: false,
            search: true,
            empty,
            note: None,
            side: Side::Below,
        };
        let handlers = ComboHandlers {
            state: |this: &mut Self| &mut this.branch_picker,
            chose: Rc::new(move |this, index, _window, cx| {
                if let Some(shown) = &shown {
                    this.choose_branch(shown, index, cx);
                }
            }),
            back: None,
        };
        combobox(
            "paseo-changes-branch-menu",
            &self.branch_picker,
            &header,
            &rows,
            &handlers,
            PICKER_WIDTH,
            tokens,
            window,
            cx,
        )
    }

    fn comparison_menu(
        &self,
        tokens: &Tokens,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) -> Option<AnyElement> {
        if !self.comparison_picker.is_open() {
            return None;
        }
        let rows: Vec<_> = COMPARISONS
            .iter()
            .map(|&mode| ComboRow {
                checked: self.mode == mode,
                ..ComboRow::new(comparison_label(self.lang, mode))
            })
            .collect();
        let header = ComboHeader {
            title: None,
            back: false,
            search: false,
            empty: "".into(),
            note: None,
            side: Side::Below,
        };
        let handlers = ComboHandlers {
            state: |this: &mut Self| &mut this.comparison_picker,
            chose: Rc::new(|this, index, _window, cx| {
                if let Some(&mode) = COMPARISONS.get(index) {
                    this.comparison(mode, cx);
                }
            }),
            back: None,
        };
        combobox(
            "paseo-changes-comparison-menu",
            &self.comparison_picker,
            &header,
            &rows,
            &handlers,
            PICKER_WIDTH,
            tokens,
            window,
            cx,
        )
    }
}

fn comparison_label(lang: Lang, mode: Comparison) -> &'static str {
    match (lang, mode) {
        (Lang::En, Comparison::Uncommitted) => "Uncommitted",
        (Lang::En, Comparison::Base) => "Committed",
        (Lang::En, Comparison::All) => "All changes",
        (Lang::Ko, Comparison::Uncommitted) => "커밋 안 됨",
        (Lang::Ko, Comparison::Base) => "커밋됨",
        (Lang::Ko, Comparison::All) => "모든 변경 사항",
    }
}
