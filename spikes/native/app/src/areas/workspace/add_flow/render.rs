//! The Add project sheet drawn (the page's `add-project-results.tsx` and
//! `add-project-flow.tsx`): under the field, in Paseo's order, the new
//! directory's path, the progress while a call runs (nothing else then),
//! the page's error, the search's error, "Loading...", the rows, and the
//! page's empty words.

use std::collections::HashMap;

use vessel_app_kit::Tokens;
use vessel_app_kit::agent_mark::{Forge, Size, forge_mark};
use vessel_app_kit::assets::Glyph;
use vessel_app_kit::flow_sheet::{
    FlowHandlers, FlowHint, FlowRow, FlowSheetFrame, flow_error, flow_preview, flow_row,
    flow_sheet, flow_state,
};
use vessel_app_kit::glyph;
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement as _, SharedString,
    StatefulInteractiveElement as _, Window,
};
use vessel_app_view::workspace::add_flow::model::{Origin, Page, PageId, PageKind};
use vessel_app_view::workspace::add_flow::options::join_directory_path;
use vessel_app_view::workspace::add_flow::paths::shorten_path;
use vessel_app_view::workspace::add_flow::repositories::Searched;
use vessel_app_view::workspace::add_flow::rows::{
    Inputs, Row, RowAction, RowMark, RowNote, empty, rows,
};
use vessel_app_view::workspace::projects::ProjectsView;
use vessel_app_view::workspace::words::add_flow::{AddFlowWords, FileManager};

use super::repositories::shown;
use super::search::folder_query;
use super::{Open, reads_tilde, tabs};
use crate::shell::Shell;

/// What the field's folder search shows for the page as it is.
struct Search {
    paths: Vec<String>,
    shown: HashMap<String, String>,
    loading: bool,
    failed: bool,
}

/// The folders answer counts only for the machine and text it was asked
/// for (the page's `folders.ts`).
fn search(shell: &Shell, open: &Open) -> Search {
    let page = open.flow.page();
    let machine = page.kind.machine();
    let searches = open.host.is_some() && folder_query(shell, open).is_some();
    let answer = open
        .folders
        .get(&page.kind.id())
        .filter(|folders| searches && Some(folders.machine.as_str()) == machine);
    match answer {
        None => Search {
            paths: Vec::new(),
            shown: HashMap::new(),
            loading: searches,
            failed: false,
        },
        Some(folders) => {
            let found = folders.found.clone().unwrap_or_default();
            Search {
                paths: found.iter().map(|(path, _)| path.clone()).collect(),
                shown: found.into_iter().collect(),
                loading: folders.query.trim() != page.field.trim(),
                failed: folders.query.trim() == page.field.trim() && folders.found.is_none(),
            }
        }
    }
}

/// Whether the field's folders are still being asked for.
#[cfg(test)]
pub(super) fn loading(shell: &Shell, open: &Open) -> bool {
    search(shell, open).loading
}

fn recent(shell: &Shell, machine: Option<&str>) -> Vec<String> {
    machine
        .and_then(|machine| shell.areas.workspace.projects.get(machine))
        .and_then(ProjectsView::list)
        .map(|list| {
            list.projects
                .iter()
                .map(|project| project.root.display().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn visible_rows(shell: &Shell, open: &Open, found: &Search, github: &Searched) -> Vec<Row> {
    let page = open.flow.page();
    if page.submitting || (!open.tabbed && (found.loading || found.failed)) {
        return Vec::new();
    }
    let machine = page.kind.machine();
    let recent = recent(shell, machine);
    rows(&Inputs {
        page,
        machines: &open.flow.machines,
        machine: open.flow.machine(),
        recent: &recent,
        suggested: &found.paths,
        shown: &found.shown,
        last_clone_parent: open.host.as_ref().and_then(|host| {
            shell
                .areas
                .workspace
                .add_flow
                .last_clone_parent
                .get(&host.node())
                .map(String::as_str)
        }),
        tilde: machine.is_some_and(|machine| reads_tilde(shell.protocol_of(machine))),
        repositories: &github.repositories,
    })
}

/// Use the same visible rows for rendering and keyboard input. An
/// absolute directory typed during a search is not actionable until shown.
pub(super) fn action_rows(shell: &Shell) -> (Vec<Row>, usize, Option<usize>) {
    let Some(open) = &shell.areas.workspace.add_flow.open else {
        return (Vec::new(), 0, None);
    };
    let found = search(shell, open);
    let github = shown(open);
    let leading = [
        open.flow.page().error.is_some(),
        github.error.is_some(),
        found.loading || github.loading,
        found.failed,
    ]
    .into_iter()
    .filter(|shown| *shown)
    .count();
    let rows = visible_rows(shell, open, &found, &github);
    let active = active_row(open, &rows, found.loading || github.loading);
    (rows, leading, active)
}

fn active_row(open: &Open, rows: &[Row], pending: bool) -> Option<usize> {
    let page: &Page = open.flow.page();
    if !open.tabbed {
        return (!rows.is_empty()).then(|| page.active.min(rows.len().saturating_sub(1)));
    }
    if let Some(id) = &page.selected
        && let Some(selected) = rows.iter().position(|row| row.id == *id && !row.disabled)
    {
        return Some(selected);
    }
    rows.iter().position(|row| {
        let typed = row.note == Some(RowNote::OpenThisPath)
            || matches!(&row.action, RowAction::Repository(repository) if repository.origin == Origin::Typed);
        !row.disabled && (!pending || typed)
    })
}

#[cfg(test)]
pub(super) fn rows_of(shell: &Shell) -> Vec<Row> {
    action_rows(shell).0
}

const fn file_manager() -> FileManager {
    if cfg!(target_os = "macos") {
        FileManager::Finder
    } else if cfg!(target_os = "windows") {
        FileManager::FileExplorer
    } else {
        FileManager::Other
    }
}

fn mark(row: &Row, tokens: &Tokens) -> AnyElement {
    let color = tokens.neutral.foreground_muted;
    let which = match row.mark {
        RowMark::Github => {
            return forge_mark(Forge::GitHub, Size::Sixteen, tokens).into_any_element();
        }
        RowMark::Machine => Glyph::Monitor,
        RowMark::Plus => Glyph::Plus,
        RowMark::Search => Glyph::Search,
        RowMark::FolderPlus => Glyph::CommandAddProject,
        // No open-folder or hard-drive glyph: the folder (plan
        // difference 12).
        RowMark::FolderOpen | RowMark::Folder | RowMark::Drive => Glyph::Folder,
    };
    glyph(which, spacing::S4, color).into_any_element()
}

/// The footer's keys, as Paseo's `formatShortcut` writes them here.
fn hints(words: &AddFlowWords, depth: usize) -> Vec<FlowHint> {
    let arrows = if cfg!(target_os = "macos") {
        "\u{2191}\u{2193}"
    } else {
        "\u{2191}+\u{2193}"
    };
    vec![
        FlowHint {
            keys: arrows.into(),
            action: words.navigate.into(),
        },
        FlowHint {
            keys: "\u{23ce}".into(),
            action: words.select.into(),
        },
        FlowHint {
            keys: "Esc".into(),
            action: if depth > 1 { words.back } else { words.close }.into(),
        },
    ]
}

fn notice(id: &'static str, element: Div) -> AnyElement {
    element
        .id(id)
        .debug_selector(|| id.to_owned())
        .into_any_element()
}

fn results(
    shell: &Shell,
    open: &Open,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Vec<AnyElement> {
    let words = shell.t.lang.add_flow();
    let page = open.flow.page();
    let found = search(shell, open);
    let github = shown(open);
    let mut out: Vec<AnyElement> = Vec::new();
    if let PageKind::NewDirectoryName { parent, .. } = &page.kind
        && !page.field.trim().is_empty()
    {
        let path = join_directory_path(parent, page.field.trim());
        out.push(flow_preview(shorten_path(&path), tokens).into_any_element());
    }
    if page.submitting {
        out.push(notice(
            "add-flow-progress",
            flow_state(words.progress(page.kind.id()), tokens),
        ));
        return out;
    }
    if let Some(error) = &page.error {
        out.push(notice(
            "add-flow-page-error",
            flow_error(error.clone(), tokens),
        ));
    }
    if found.failed {
        out.push(notice(
            "add-flow-query-error",
            flow_error(words.search_failed, tokens),
        ));
        if !open.tabbed {
            return out;
        }
    }
    // Keep usable typed choices and earlier rows on the same host.
    if let Some(error) = github.error {
        out.push(notice(
            "add-flow-query-error",
            flow_error(words.search_error(error), tokens),
        ));
    }
    if found.loading || github.loading {
        out.push(notice(
            "add-flow-loading",
            flow_state(words.loading, tokens),
        ));
    }
    let listed = visible_rows(shell, open, &found, &github);
    let active = active_row(open, &listed, found.loading || github.loading);
    if listed.is_empty()
        && !found.loading
        && !found.failed
        && !github.loading
        && github.error.is_none()
        && page.kind.id() != PageId::NewDirectoryName
    {
        let said = words.empty(empty(page.kind.id(), open.flow.machine()));
        out.push(notice("add-flow-empty", flow_state(said, tokens)));
    }
    let manager = file_manager();
    for (index, row) in listed.into_iter().enumerate() {
        let drawn = flow_row(
            SharedString::from(format!("add-flow-row-{}", row.id)),
            FlowRow {
                mark: mark(&row, tokens),
                title: words.title(&row.title).into(),
                subtitle: row
                    .note
                    .as_ref()
                    .map(|note| words.note(note, manager).into()),
                active: Some(index) == active,
                disabled: row.disabled,
            },
            tokens,
        )
        .debug_selector(|| format!("add-flow-row-{}", row.id));
        let id = row.id;
        let action = row.action;
        let drawn = if row.disabled {
            drawn
        } else {
            drawn.on_click(cx.listener(move |shell, _event, window, cx| {
                shell.add_flow_pick_row(index, &id, action.clone(), window, cx);
            }))
        };
        out.push(drawn.into_any_element());
    }
    out
}

/// The sheet over the window, while it is open; a success's move is
/// deferred here, where there is a window.
pub(crate) fn render(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    if shell.areas.workspace.add_flow.after.is_some() {
        cx.defer_in(window, Shell::add_flow_after);
    }
    let sheet = &shell.areas.workspace.add_flow;
    let open = sheet.open.as_ref()?;
    if open.tabbed && open.tabs.current.is_none() && !open.flow.machines.is_empty() {
        cx.defer_in(window, Shell::add_flow_initial_host);
    }
    let words = shell.t.lang.add_flow();
    let page = open.flow.page();
    let field_shown = words.placeholder(page.kind.id()).is_some();
    let field = sheet.field.bare(tokens, cx);
    let frame = FlowSheetFrame {
        label: if open.tabbed {
            words.add_project.into()
        } else {
            words.sheet_label(page.kind.id()).into()
        },
        title: if open.tabbed {
            words.add_project
        } else {
            words.page_title(page.kind.id())
        }
        .into(),
        context: open
            .flow
            .machine()
            .map(|machine| machine.label.clone().into()),
        back: !open.tabbed && open.flow.depth() > 1,
        navigation: tabs::controls(open, words, tokens, cx),
        location: (open.tabbed && tabs::parent(open).is_some())
            .then(|| sheet.location.element(tokens, false, cx)),
        primary: tabs::primary(shell, open, words, tokens, cx),
        enter_editors: open.tabbed.then(|| {
            vec![
                sheet.field.focus_handle(cx),
                sheet.location.focus_handle(cx),
            ]
        }),
        field,
        field_shown,
        results: results(shell, open, tokens, cx),
        scroll: sheet.scroll.clone(),
        hints: hints(words, if open.tabbed { 1 } else { open.flow.depth() }),
    };
    Some(flow_sheet(
        frame,
        FlowHandlers {
            on_key: Shell::add_flow_key,
            on_shortcut: open.tabbed.then_some(Shell::add_flow_shortcut),
            back: Shell::add_flow_back,
            close: Shell::close_add_flow,
        },
        tokens,
        window,
        cx,
    ))
}
