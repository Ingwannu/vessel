//! Interpret Paseo's structured Git diff without parsing patch text or
//! reconstructing file contents. The native row model supplies line numbers.

use serde::Deserialize;
use vessel_app_view::workspace::diff_rows::{DiffBody, diff_rows};
use vessel_proto::workspace::{ChangeStatus, DiffLine, FileChange, Hunk, LineKind};

use super::{ChangesError, CheckoutError};

/// Rows and file metadata from one daemon comparison.
#[derive(Debug)]
pub struct DiffSnapshot {
    /// Files in the daemon's order.
    pub files: Vec<ChangedFile>,
    /// Some daemon paths cannot be represented by the native path model.
    pub omitted_paths: bool,
}

/// Metadata and display content for one path in a comparison.
#[derive(Debug)]
pub struct ChangedFile {
    /// Shared native summary data.
    pub change: FileChange,
    /// Shared native row body or Paseo's size omission marker.
    pub body: FileBody,
}

/// What Paseo supplied for one changed file.
#[derive(Debug)]
pub enum FileBody {
    /// Rows are ready for the native virtual list, or the content is binary.
    Ready(DiffBody),
    /// Paseo left out the body without returning its original byte size.
    TooLarge,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DiffReply {
    pub(super) cwd: String,
    files: Vec<WireFile>,
    error: Option<CheckoutError>,
    #[serde(default)]
    diff_too_large: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireFile {
    path: String,
    old_path: Option<String>,
    is_new: bool,
    is_deleted: bool,
    additions: u32,
    deletions: u32,
    hunks: Vec<WireHunk>,
    #[serde(default)]
    status: WireFileStatus,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum WireFileStatus {
    #[default]
    Ok,
    TooLarge,
    Binary,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireHunk {
    old_start: u32,
    old_count: u32,
    new_start: u32,
    new_count: u32,
    lines: Vec<WireLine>,
}

#[derive(Debug, Deserialize)]
struct WireLine {
    #[serde(rename = "type")]
    kind: WireLineKind,
    content: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum WireLineKind {
    Add,
    Remove,
    Context,
    Header,
}

impl DiffReply {
    pub(super) fn snapshot(self) -> Result<DiffSnapshot, ChangesError> {
        if self.diff_too_large {
            return Err(ChangesError::DiffTooLarge);
        }
        if let Some(error) = self.error {
            return Err(ChangesError::Daemon(error.message));
        }
        let total = self.files.len();
        let files: Vec<_> = self
            .files
            .into_iter()
            .filter_map(WireFile::project)
            .collect();
        Ok(DiffSnapshot {
            omitted_paths: files.len() != total,
            files,
        })
    }
}

impl WireFile {
    fn project(self) -> Option<ChangedFile> {
        let path = self.path.parse::<vessel_proto::workspace::RelPath>().ok()?;
        if path.is_root() {
            return None;
        }
        let old_path = self
            .old_path
            .as_deref()
            .filter(|old| *old != self.path)
            .and_then(|old| old.parse().ok());
        let status = if self.is_new {
            ChangeStatus::Added
        } else if self.is_deleted {
            ChangeStatus::Deleted
        } else if old_path.is_some() {
            ChangeStatus::Renamed
        } else {
            ChangeStatus::Modified
        };
        let binary = matches!(self.status, WireFileStatus::Binary);
        let body = match self.status {
            WireFileStatus::Binary => FileBody::Ready(DiffBody::Binary),
            WireFileStatus::TooLarge => FileBody::TooLarge,
            WireFileStatus::Ok if self.hunks.is_empty() => FileBody::Ready(DiffBody::Unchanged),
            WireFileStatus::Ok => {
                let hunks: Vec<_> = self.hunks.into_iter().map(Hunk::from).collect();
                FileBody::Ready(DiffBody::Rows {
                    rows: diff_rows(&hunks, 0).into(),
                    more: None,
                })
            }
        };
        Some(ChangedFile {
            change: FileChange {
                path,
                old_path,
                status,
                additions: (!binary).then_some(self.additions),
                deletions: (!binary).then_some(self.deletions),
                binary,
            },
            body,
        })
    }
}

impl From<WireHunk> for Hunk {
    fn from(hunk: WireHunk) -> Self {
        Self {
            old_start: hunk.old_start,
            old_lines: hunk.old_count,
            new_start: hunk.new_start,
            new_lines: hunk.new_count,
            section: None,
            lines: hunk
                .lines
                .into_iter()
                .filter_map(WireLine::project)
                .collect(),
        }
    }
}

impl WireLine {
    fn project(self) -> Option<DiffLine> {
        let kind = match self.kind {
            WireLineKind::Add => LineKind::Added,
            WireLineKind::Remove => LineKind::Removed,
            WireLineKind::Context => LineKind::Context,
            // The native renderer builds the header from the typed hunk span.
            WireLineKind::Header => return None,
        };
        Some(DiffLine {
            kind,
            text: self.content,
            cut: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vessel_app_view::workspace::diff_rows::DiffRow;

    #[test]
    fn projects_renames_and_numbered_lines_from_the_paseo_snapshot() {
        let reply: DiffReply = serde_json::from_str(
            r#"{
              "cwd":"/repo","error":null,"files":[{
                "path":"new.txt","oldPath":"old.txt","isNew":false,"isDeleted":false,
                "additions":1,"deletions":1,"status":"ok",
                "hunks":[{"oldStart":6,"oldCount":1,"newStart":9,"newCount":1,"lines":[
                  {"type":"header","content":"@@ -6 +9 @@"},
                  {"type":"remove","content":"before"},
                  {"type":"add","content":"after"}
                ]}]
              }]
            }"#,
        )
        .unwrap();
        let snapshot = reply.snapshot().unwrap();
        let file = snapshot.files.first().unwrap();
        assert_eq!(file.change.status, ChangeStatus::Renamed);
        assert_eq!(file.change.old_path.as_ref().unwrap().as_str(), "old.txt");
        let FileBody::Ready(DiffBody::Rows { rows, more: None }) = &file.body else {
            panic!("Expected one complete text body");
        };
        assert!(matches!(
            rows.as_ref(),
            [
                DiffRow::Hunk { .. },
                DiffRow::Line {
                    line: LineKind::Removed,
                    old: Some(6),
                    new: None,
                    ..
                },
                DiffRow::Line {
                    line: LineKind::Added,
                    old: None,
                    new: Some(9),
                    ..
                }
            ]
        ));
    }

    #[test]
    fn distinguishes_binary_and_omitted_content_from_an_empty_comparison() {
        let reply: DiffReply = serde_json::from_str(
            r#"{
              "cwd":"/repo","error":null,"files":[
                {"path":"binary","isNew":true,"isDeleted":false,"additions":0,"deletions":0,"hunks":[],"status":"binary"},
                {"path":"large","isNew":false,"isDeleted":false,"additions":7,"deletions":0,"hunks":[],"status":"too_large"},
                {"path":"../invalid","isNew":false,"isDeleted":true,"additions":0,"deletions":9,"hunks":[]}
              ]
            }"#,
        ).unwrap();
        let snapshot = reply.snapshot().unwrap();
        assert!(snapshot.omitted_paths);
        let [binary, large] = snapshot.files.as_slice() else {
            panic!("Expected both representable paths");
        };
        assert!(matches!(binary.body, FileBody::Ready(DiffBody::Binary)));
        assert_eq!(binary.change.additions, None);
        assert!(matches!(large.body, FileBody::TooLarge));

        let oversized: DiffReply =
            serde_json::from_str(r#"{"cwd":"/repo","error":null,"files":[],"diffTooLarge":true}"#)
                .unwrap();
        assert!(matches!(
            oversized.snapshot(),
            Err(ChangesError::DiffTooLarge)
        ));
    }
}
