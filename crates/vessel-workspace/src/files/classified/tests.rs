use std::io::{self, Write as _};

use vessel_proto::workspace::panel_files::ObservedFile;

use super::*;
use crate::files::{self, MAX_HASHED};
use crate::paths::Root;

struct CancelAfterBlock<'a> {
    cancel: &'a CancellationToken,
    read_sizes: Vec<usize>,
}

impl Read for CancelAfterBlock<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.read_sizes.push(bytes.len());
        bytes.fill(b'a');
        self.cancel.cancel();
        Ok(bytes.len())
    }
}

#[test]
fn whole_content_scan_checks_cancellation_between_blocks() {
    let cancel = CancellationToken::new();
    let mut reader = CancelAfterBlock {
        cancel: &cancel,
        read_sizes: Vec::new(),
    };
    let size = u64::try_from(BLOCK.checked_mul(2).unwrap()).unwrap();
    assert!(matches!(
        scan(&mut reader, size, &(0..4), false, &cancel),
        Err(FileError::Task)
    ));
    assert_eq!(reader.read_sizes, [BLOCK]);
}

#[test]
fn whole_content_scan_refuses_a_short_source() {
    let mut shortened = io::Cursor::new(b"abcd");
    assert!(
        scan(&mut shortened, 6, &(0..4), false, &CancellationToken::new())
            .unwrap()
            .is_none()
    );
}

fn write_large_fixture(root: &Root, path: &RelPath, tail: &[u8]) -> u64 {
    let file = root.path().join(path.as_str());
    let mut out = io::BufWriter::new(File::create(file).unwrap());
    let block = vec![b'a'; BLOCK];
    let block_size = u64::try_from(BLOCK).unwrap();
    let prefix = MAX_HASHED
        .checked_add(block_size)
        .unwrap()
        .checked_sub(1)
        .unwrap();
    for _ in 0..prefix.checked_div(block_size).unwrap() {
        out.write_all(&block).unwrap();
    }
    let width = usize::try_from(prefix.checked_rem(block_size).unwrap()).unwrap();
    out.write_all(&block[..width]).unwrap();
    out.write_all(tail).unwrap();
    out.flush().unwrap();
    prefix
}

#[tokio::test]
async fn a_large_page_and_disk_observation_share_the_exact_classified_revision() {
    let temp = tempfile::tempdir().unwrap();
    let root = Root::open(temp.path()).unwrap();
    let path = "large.txt".parse().unwrap();
    let offset = write_large_fixture(&root, &path, "가끝".as_bytes());
    let first = files::read(&root, &path, 0, Some(4)).await.unwrap();
    assert_eq!(
        first.content,
        FileContent::Text {
            text: "aaaa".to_owned(),
            next: Some(4),
        }
    );
    let near_end = files::read(&root, &path, offset, Some(4)).await.unwrap();
    assert_eq!(near_end.version, first.version);
    assert_eq!(
        near_end.content,
        FileContent::Text {
            text: "가".to_owned(),
            next: Some(offset.checked_add(3).unwrap()),
        }
    );
    assert!(matches!(
        files::read(&root, &path, offset.checked_add(1).unwrap(), None).await,
        Err(FileError::TextPage)
    ));
    let ObservedFile::Ready { revision } = files::binary::observed(&root, &path).await.unwrap()
    else {
        panic!("must observe the file");
    };
    assert_eq!(first.version.hash.as_ref(), Some(&revision.hash));

    for tail in [b"abcde\0".as_slice(), b"abcde\xff", b"abc\xf0\x9f\x98"] {
        assert_eq!(write_large_fixture(&root, &path, tail), offset);
        let page = files::read(&root, &path, 0, Some(4)).await.unwrap();
        assert_eq!(page.content, FileContent::Binary, "{tail:?}");
        assert_eq!(page.version.size, first.version.size);
        assert_ne!(page.version.hash, first.version.hash);
    }
}

#[tokio::test]
async fn workspace_page_refuses_oversize_and_respects_pinned_binary_kind() {
    let temp = tempfile::tempdir().unwrap();
    let root = Root::open(temp.path()).unwrap();
    let huge = "oversize.txt".parse().unwrap();
    File::create(root.path().join("oversize.txt"))
        .unwrap()
        .set_len(MAX_FILE_BYTES.checked_add(1).unwrap())
        .unwrap();
    assert!(matches!(
        files::read(&root, &huge, 0, None).await,
        Err(FileError::TransferTooLarge)
    ));
    for (name, bytes) in [
        ("plain.PDF", b"ascii payload".as_slice()),
        ("control.txt", b"abc\x01\x01"),
    ] {
        std::fs::write(root.path().join(name), bytes).unwrap();
        assert_eq!(
            files::read(&root, &name.parse().unwrap(), 0, None)
                .await
                .unwrap()
                .content,
            FileContent::Binary
        );
    }
}
