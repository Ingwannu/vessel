//! Boundary tests for the two browser surfaces.

use super::{html, policy};

#[test]
fn local_browser_has_an_explicit_http_authority() {
    assert!(policy::web_address("http://127.0.0.1:8000/fixture").is_some());
    assert!(policy::web_address("https://example.test/guide?lang=en#top").is_some());
    for invalid in [
        "example.test",
        "//example.test",
        "https:///example.test",
        "https://@example.test",
        "https://user:password@example.test",
        "file:///home/user/fixture.html",
        "vessel-gpui://h/test/agent/id",
        r"https:\\example.test",
        "https://example.test/hello\nworld",
    ] {
        assert!(policy::web_address(invalid).is_none(), "{invalid}");
    }
}

#[test]
fn document_links_remain_in_a_workspace_until_explicitly_opened() {
    let source = policy::input_path("docs/index.html").unwrap();
    let guide = policy::input_path("guide.html").unwrap();
    assert_eq!(
        policy::document_link("../guide.html#start", &source.path),
        Some(policy::Link::Workspace(policy::Target {
            anchor: Some("start".to_owned()),
            ..guide
        }))
    );
    assert_eq!(
        policy::document_link("#details", &source.path),
        Some(policy::Link::Workspace(policy::Target {
            anchor: Some("details".to_owned()),
            ..source.clone()
        }))
    );
    assert!(matches!(
        policy::document_link("https://example.test/guide", &source.path),
        Some(policy::Link::Browser(_))
    ));
    for invalid in [
        "../../outside.html",
        "../.git/index.html",
        "//example.test/file.html",
        "file:///tmp/test.html",
        "other.json",
        "../%2e%2e/outside.html",
    ] {
        assert!(
            policy::document_link(invalid, &source.path).is_none(),
            "{invalid}"
        );
    }
}

#[test]
fn static_projection_drops_active_and_hidden_content() {
    let source = policy::input_path("docs/index.html").unwrap();
    let document = html::parse(
        r##"<!doctype html>
          <head><base href="https://fixture.test/"><title>head-only</title></head>
          <main id="begin">
            <h1>Fixture &amp; notes</h1>
            <script>script-only</script>
            <style>.fixture { display: block; } /* style-only */</style>
            <div hidden>hidden-only</div>
            <img src="https://fixture.test/image.png" alt="image-only">
            <iframe src="https://fixture.test/frame">frame-only</iframe>
            <form><button>form-only</button></form>
            <a href="#begin">Return to top</a>
            <a href="next.html">Project link</a>
            <a href="https://fixture.test/guide">External link</a>
          </main>"##,
        &source.path,
    );
    assert!(
        document
            .blocks
            .iter()
            .any(|block| block.text == "Fixture & notes")
    );
    assert!(
        document
            .blocks
            .iter()
            .any(|block| block.anchor.as_deref() == Some("begin"))
    );
    assert_eq!(
        document
            .blocks
            .iter()
            .filter(|block| block.link.is_some())
            .count(),
        3
    );
    for blocked in [
        "head-only",
        "script-only",
        "style-only",
        "hidden-only",
        "image-only",
        "frame-only",
        "form-only",
    ] {
        assert!(
            document
                .blocks
                .iter()
                .all(|block| !block.text.contains(blocked)),
            "{blocked}"
        );
    }
}
