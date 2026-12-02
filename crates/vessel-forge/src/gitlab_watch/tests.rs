//! A synthetic GitLab API on a bound loopback socket. The public links are
//! identities only: every request is made to this fixture.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use serde_json::{Value, json};
use vessel_proto::ChangeWatchId;
use vessel_proto::forge::{ChecksState, ForgeKind, RepoRef, ReviewDecision, ReviewState};

use super::{ForgeError, GitLabWatch};
use crate::Token;
use crate::change_watch::{ApprovalChange, ChangeEvent, ChangeWatch, WatchTarget, WatchUpdate};

const HOST: &str = "gitlab.example.test";
const TOKEN: &str = "synthetic-watch-token";
const CHECKOUT: &str = "/api/v4/projects/team%2Ffork";
const MR: &str = "/api/v4/projects/11/merge_requests/7";
const URL: &str = "https://gitlab.example.test/group/sub/target/-/merge_requests/7";
const DISCUSSIONS: &str = "/api/v4/projects/11/merge_requests/7/discussions?per_page=100&page=1";
const SECOND_PAGE: &str = "/api/v4/projects/11/merge_requests/7/discussions?per_page=100&page=2";
const APPROVALS: &str = "/api/v4/projects/11/merge_requests/7/approvals";
const PIPELINE: &str = "/api/v4/projects/22/pipelines/51";
const JOBS: &str = "/api/v4/projects/22/pipelines/51/jobs?per_page=100&page=1";
const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NEW_HEAD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const WHEN: &str = "2026-01-01T00:00:00Z";

type Canned = (StatusCode, HeaderMap, Value);
type Shared = Arc<Mutex<Stand>>;

#[derive(Default)]
struct Stand {
    replies: HashMap<String, VecDeque<Canned>>,
    asked: Vec<String>,
}

impl Stand {
    fn reads(&mut self, path: &str, values: impl IntoIterator<Item = Value>) {
        let _previous = self.replies.insert(
            path.to_owned(),
            values
                .into_iter()
                .map(|value| (StatusCode::OK, HeaderMap::new(), value))
                .collect(),
        );
    }

    fn answer(&mut self, path: &str, status: StatusCode, headers: HeaderMap, value: Value) {
        let _previous = self
            .replies
            .insert(path.to_owned(), VecDeque::from([(status, headers, value)]));
    }
}

async fn respond(
    State(shared): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    assert_eq!(method, Method::GET);
    assert_eq!(headers.get("private-token").unwrap(), TOKEN);
    assert!(!headers.contains_key("authorization"));
    let path = uri.path_and_query().unwrap().as_str();
    let mut stand = shared.lock().unwrap();
    stand.asked.push(path.to_owned());
    let response = stand.replies.get_mut(path).and_then(|answers| {
        if answers.len() > 1 {
            answers.pop_front()
        } else {
            answers.front().cloned()
        }
    });
    match response {
        Some((status, headers, value)) => (status, headers, axum::Json(value)).into_response(),
        None => panic!("unexpected synthetic GitLab read {path}"),
    }
}

async fn stand() -> (Shared, GitLabWatch, tokio::task::JoinHandle<()>) {
    let shared = Arc::new(Mutex::new(Stand::default()));
    let app = Router::new()
        .fallback(respond)
        .with_state(Arc::clone(&shared));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://{}/api/v4/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let client = GitLabWatch::new(HOST.parse().unwrap(), api, Token::new(TOKEN).unwrap()).unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (shared, client, server)
}

fn target(path: &str, link: &str) -> WatchTarget {
    let repo = RepoRef {
        kind: ForgeKind::Gitlab,
        host: HOST.parse().unwrap(),
        path: path.parse().unwrap(),
    };
    WatchTarget::resolve(&repo, &link.parse().unwrap()).unwrap()
}

fn checkout(id: u64) -> Value {
    json!({
        "id": id, "path_with_namespace": "team/fork",
        "forked_from_project": { "id": 11, "path_with_namespace": "group/sub/target" }
    })
}

fn pipeline() -> Value {
    json!({"id": 51, "project_id": 22, "sha": HEAD, "status": "failed"})
}

fn mr(source: u64, head: &str) -> Value {
    json!({
        "id": 701, "iid": 7, "project_id": 11, "target_project_id": 11,
        "source_project_id": source, "sha": head, "diff_refs": { "head_sha": head },
        "web_url": URL, "state": "opened", "title": "Fix fixture", "author": {"username": "dev"},
        "source_branch": "feature", "target_branch": "main",
        "created_at": WHEN, "updated_at": WHEN
    })
}

fn note(id: u64, system: bool, body: &str) -> Value {
    json!({"id": id, "created_at": WHEN, "system": system, "body": body, "author": {"username": "dev"}})
}

fn notes(values: &[Value]) -> Value {
    json!([{ "id": "opaque-thread", "notes": values }])
}

#[tokio::test]
async fn fork_watch_delivers_paged_discussions_approval_changes_and_head_jobs() {
    let (stand, client, server) = stand().await;
    let target = target("team/fork", URL);
    let mut with_pipeline = mr(22, HEAD);
    with_pipeline["head_pipeline"] = pipeline();
    {
        let mut state = stand.lock().unwrap();
        state.reads(CHECKOUT, [checkout(22)]);
        state.reads(MR, [mr(22, HEAD), mr(22, HEAD), with_pipeline.clone()]);
        state.reads(DISCUSSIONS, [notes(&[note(1, false, "Existing comment")])]);
        state.reads(
            APPROVALS,
            [json!({"approvals_required": 1, "approvals_left": 1})],
        );
    }
    let baseline = client.snapshot(&target, None).await.unwrap();
    assert_eq!(
        baseline.pull().summary.review,
        ReviewDecision::ReviewRequired
    );
    let id = ChangeWatchId::random();
    let watch = ChangeWatch::start(id, &baseline, Utc::now()).unwrap();
    let mut watch = ChangeWatch::restore(id, watch.checkpoint().unwrap()).unwrap();
    {
        let mut state = stand.lock().unwrap();
        let mut headers = HeaderMap::new();
        let _previous = headers.insert("x-next-page", "2".parse().unwrap());
        state.answer(
            DISCUSSIONS,
            StatusCode::OK,
            headers,
            notes(&[
                note(1, false, "Existing comment"),
                note(2, false, "approved this merge request"),
            ]),
        );
        state.reads(
            SECOND_PAGE,
            [notes(&[
                note(3, true, "approved this merge request"),
                note(4, true, "removed approval"),
                note(5, true, "reset approvals from earlier versions"),
            ])],
        );
        state.reads(
            APPROVALS,
            [json!({"approvals_required": 1, "approvals_left": 0})],
        );
        state.reads(PIPELINE, [pipeline()]);
        state.reads(
            JOBS,
            [json!([
                {"id": 10, "name": "lint", "status": "failed"},
                {"id": 11, "name": "allowed", "status": "failed", "allow_failure": true}
            ])],
        );
    }
    let changed = client.snapshot(&target, watch.binding()).await.unwrap();
    assert_eq!(
        changed.pull().summary.repo.path.as_str(),
        "group/sub/target"
    );
    assert_eq!(changed.pull().summary.review, ReviewDecision::Approved);
    assert_eq!(changed.pull().checks.state, ChecksState::Failing);
    assert_eq!(
        (changed.pull().checks.failed, changed.pull().checks.passed),
        (1, 1)
    );
    let now = Instant::now();
    assert_eq!(watch.observe(id, &changed, now), WatchUpdate::Applied);
    let due = now.checked_add(Duration::from_secs(31)).unwrap();
    let (events, omitted) = watch.ready_digest(due).unwrap();
    assert!(!omitted);
    assert!(matches!(events, [
        ChangeEvent::CheckFailed { name, .. },
        ChangeEvent::Comment(comment),
        ChangeEvent::Review(approval, ReviewState::Approved),
        ChangeEvent::ApprovalChanged(removed, ApprovalChange::Removed),
        ChangeEvent::ApprovalChanged(reset, ApprovalChange::Reset),
    ] if name.as_str() == "lint" && comment.as_str() == "gitlab-note:2"
        && approval.as_str() == "gitlab-note:3" && removed.as_str() == "gitlab-note:4"
        && reset.as_str() == "gitlab-note:5"));
    assert!(
        stand
            .lock()
            .unwrap()
            .asked
            .iter()
            .any(|path| path == SECOND_PAGE)
    );
    server.abort();
    assert!(server.await.unwrap_err().is_cancelled());
}

#[tokio::test]
async fn fork_watch_refuses_unrelated_projects_and_reused_ids_before_activity() {
    let (stand, client, server) = stand().await;
    let selected = target("team/fork", URL);
    let unrelated = target(
        "team/fork",
        "https://gitlab.example.test/other/group/-/merge_requests/7",
    );
    {
        let mut state = stand.lock().unwrap();
        state.reads(CHECKOUT, [checkout(22)]);
        state.reads(MR, [mr(23, HEAD)]);
    }
    assert!(matches!(
        client.snapshot(&unrelated, None).await,
        Err(ForgeError::Refused { .. })
    ));
    assert!(matches!(
        client.snapshot(&selected, None).await,
        Err(ForgeError::Refused { .. })
    ));
    assert_eq!(stand.lock().unwrap().asked, [CHECKOUT, CHECKOUT, MR]);
    {
        let mut state = stand.lock().unwrap();
        state.reads(MR, [mr(22, HEAD)]);
        state.reads(DISCUSSIONS, [notes(&[])]);
        state.answer(
            APPROVALS,
            StatusCode::NOT_FOUND,
            HeaderMap::new(),
            Value::Null,
        );
    }
    let accepted = client.snapshot(&selected, None).await.unwrap();
    assert_eq!(accepted.pull().summary.review, ReviewDecision::Unknown);
    {
        let mut state = stand.lock().unwrap();
        let mut recreated = mr(22, HEAD);
        recreated["id"] = json!(702);
        state.reads(MR, [recreated]);
        state.asked.clear();
    }
    assert!(matches!(
        client.snapshot(&selected, accepted.binding()).await,
        Err(ForgeError::Refused { .. })
    ));
    assert_eq!(stand.lock().unwrap().asked, [CHECKOUT, MR]);
    server.abort();
    assert!(server.await.unwrap_err().is_cancelled());
}

#[tokio::test]
async fn watch_refuses_head_switch_and_looped_pages() {
    let (stand, client, server) = stand().await;
    let target = target("team/fork", URL);
    {
        let mut state = stand.lock().unwrap();
        state.reads(CHECKOUT, [checkout(22)]);
        state.reads(MR, [mr(22, HEAD), mr(22, NEW_HEAD)]);
        state.reads(DISCUSSIONS, [notes(&[])]);
        state.reads(APPROVALS, [json!({})]);
    }
    assert!(matches!(
        client.snapshot(&target, None).await,
        Err(ForgeError::Unexpected {
            what: "GitLab merge request changed during observation"
        })
    ));
    {
        let mut state = stand.lock().unwrap();
        let mut headers = HeaderMap::new();
        let _previous = headers.insert("x-next-page", "1".parse().unwrap());
        state.answer(DISCUSSIONS, StatusCode::OK, headers, notes(&[]));
        state.asked.clear();
    }
    assert!(matches!(
        client.snapshot(&target, None).await,
        Err(ForgeError::Unexpected {
            what: "GitLab next page"
        })
    ));
    assert_eq!(stand.lock().unwrap().asked, [CHECKOUT, MR, DISCUSSIONS]);
    server.abort();
    assert!(server.await.unwrap_err().is_cancelled());
}

#[tokio::test]
async fn gitlab_watch_authentication_does_not_follow_redirects() {
    let (stand, client, server) = stand().await;
    let target = target("team/fork", URL);
    {
        let mut state = stand.lock().unwrap();
        let mut headers = HeaderMap::new();
        let _previous = headers.insert("location", "/api/v4/forbidden".parse().unwrap());
        state.answer(CHECKOUT, StatusCode::FOUND, headers, Value::Null);
    }
    assert!(matches!(
        client.snapshot(&target, None).await,
        Err(ForgeError::Unexpected {
            what: "GitLab API status"
        })
    ));
    assert_eq!(stand.lock().unwrap().asked, [CHECKOUT]);
    server.abort();
    assert!(server.await.unwrap_err().is_cancelled());
}

#[tokio::test]
async fn same_project_watch_keeps_mr_status_when_pipeline_details_are_private() {
    let (stand, client, server) = stand().await;
    let selected = target("group/sub/target", URL);
    let mut merge_request = mr(11, HEAD);
    merge_request["head_pipeline"] =
        json!({"id": 51, "project_id": 11, "sha": HEAD, "status": "failed"});
    {
        let mut state = stand.lock().unwrap();
        state.reads(
            "/api/v4/projects/group%2Fsub%2Ftarget",
            [json!({
                "id": 11, "path_with_namespace": "group/sub/target"
            })],
        );
        state.reads(MR, [merge_request]);
        state.reads(DISCUSSIONS, [notes(&[note(9, false, "A human comment")])]);
        state.reads(
            APPROVALS,
            [json!({"approvals_required": 1, "approvals_left": 0})],
        );
        state.answer(
            "/api/v4/projects/11/pipelines/51",
            StatusCode::FORBIDDEN,
            HeaderMap::new(),
            Value::Null,
        );
    }
    let read = client.snapshot(&selected, None).await.unwrap();
    assert_eq!(read.pull().summary.review, ReviewDecision::Approved);
    assert_eq!(read.pull().checks.state, ChecksState::Failing);
    assert_eq!(
        read.pull().checks.failing.first().unwrap().name.as_str(),
        "Pipeline 51"
    );
    assert!(read.is_complete());
    server.abort();
    assert!(server.await.unwrap_err().is_cancelled());
}
