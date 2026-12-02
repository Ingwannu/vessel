//! Keep the file menu's visibility and grouping together so a filtered menu keeps its order.

use super::{Action, Target};

/// The menu's items for `target`, in Paseo's groups and order.
pub(in crate::areas::workspace::code) fn items_for(target: &Target) -> Vec<Action> {
    let mut items = Vec::new();
    if target.folder {
        items.extend([Action::NewFile, Action::NewFolder]);
        if target.open {
            items.push(Action::CollapseFolder);
        }
        if target.editor.is_some() {
            items.push(Action::OpenInEditor);
        }
    } else {
        items.push(Action::OpenFile);
    }
    items.extend([Action::CopyPath, Action::CopyRelativePath]);
    if target.manager.is_some() {
        items.push(Action::Reveal);
    }
    if target.panels && !target.folder {
        items.push(Action::Download);
    }
    items.extend([Action::AddToChat, Action::Rename]);
    if target.panels {
        items.push(Action::Duplicate);
    }
    items.push(Action::Delete);
    items
}

/// Paseo's group of an action (a hairline starts each group).
pub(in crate::areas::workspace::code) const fn group(action: Action) -> u8 {
    match action {
        Action::OpenFile | Action::CollapseFolder | Action::OpenInEditor => 0,
        Action::NewFile | Action::NewFolder => 1,
        Action::CopyPath
        | Action::CopyRelativePath
        | Action::Reveal
        | Action::Download
        | Action::AddToChat => 2,
        Action::Rename | Action::Duplicate => 3,
        Action::Delete => 4,
    }
}
