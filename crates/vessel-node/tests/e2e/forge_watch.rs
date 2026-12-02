//! The MCP tool and Background work calls share the same durable registration.

use std::sync::Arc;

use serde_json::{Value, json};
use vessel_client::{CallError, NodeClient};
use vessel_forge::fake::{Failure, FakeForge};
use vessel_node::{ForgeSetup, Node};
use vessel_proto::forge::{
    BackgroundWork, CHANGE_REQUEST_WATCH_PROTOCOL, ListBackgroundWork, StartChangeWatch,
    StopBackgroundWork,
};
use vessel_proto::workspace::SessionPlace;
use vessel_proto::{ChangeWatchId, ErrorCode, EventSeq, SessionId, WorktreeId};

use crate::across::Tools;
use crate::agents::{as_agent, code, credential, following, vessel_mcp};
use crate::forge::{git, project, pull};
use crate::support::{Fixture, structured_spec, within};
use crate::workspace::{lookup, new_worktree};

type FixtureError = Box<dyn std::error::Error + Send + Sync>;

async fn start(fixture: &Fixture, fake: &Arc<FakeForge>) -> Node {
    let shared = Arc::clone(fake);
    fixture
        .start_with(|config| {
            config.harness_lookup = lookup(fixture);
            config.vessel_mcp = Some(vessel_mcp(fixture));
            config.forge = ForgeSetup {
                custom: Some(shared),
                ..ForgeSetup::default()
            };
        })
        .await
}

async fn tools_in(
    owner: &NodeClient,
    fixture: &Fixture,
    worktree: WorktreeId,
) -> Result<(SessionId, Tools), CallError> {
    let mut spec = structured_spec(fixture, None).with_place(SessionPlace::Worktree { worktree });
    spec.cwd = None;
    let session = owner.create_session(spec).await?.id;
    let mut running = following(owner, session, EventSeq::ZERO).await;
    let (_program, socket, auth) = credential(owner, &mut running).await;
    let agent = as_agent(&socket, &auth).await;
    Ok((session, Tools::serve_for(agent, Some(session)).await))
}

async fn visible_watch(
    owner: &NodeClient,
    session: SessionId,
) -> Result<ChangeWatchId, FixtureError> {
    let work = owner
        .call(ListBackgroundWork {
            session,
            known: None,
        })
        .await?;
    let row = work
        .monitors
        .first()
        .ok_or_else(|| std::io::Error::other("the chat has no visible monitor"))?;
    Ok(row.watch)
}

async fn unsubscribe_while_reading(
    owner: &NodeClient,
    tools: &mut Tools,
    session: SessionId,
    link: &str,
) -> Result<(BackgroundWork, Value), FixtureError> {
    let before_stop = owner
        .call(ListBackgroundWork {
            session,
            known: None,
        })
        .await?;
    let follow = ListBackgroundWork {
        session,
        known: Some(before_stop.monitors),
    };
    let stopped = tools.call("unsubscribe_change_request", json!({ "url": link }));
    let read = tokio::time::timeout(std::time::Duration::from_secs(5), owner.call(follow));
    let (updated, removed) = tokio::join!(read, stopped);
    Ok((updated??, removed?))
}

async fn stops_with_wrong_identity(
    owner: &NodeClient,
    session: SessionId,
    first: ChangeWatchId,
    replacement: ChangeWatchId,
) -> Result<(bool, bool), CallError> {
    let old = owner
        .call(StopBackgroundWork {
            session,
            watch: first,
        })
        .await?;
    let wrong_chat = owner
        .call(StopBackgroundWork {
            session: SessionId::random(),
            watch: replacement,
        })
        .await?;
    Ok((old.removed, wrong_chat.removed))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn agent_watch_survives_restart_and_only_its_monitor_instance_stops() {
    // The writer allocates its first version as part of the combined gate.
    if CHANGE_REQUEST_WATCH_PROTOCOL.is_none() {
        return;
    }
    within(async {
        let fixture = Fixture::new();
        let fake = FakeForge::new();
        let node = start(&fixture, &fake).await;
        let owner = fixture.connect(&node).await;
        let (_folder, project) = project(&owner).await;
        let worktree = new_worktree(&owner, project.id).await;
        let head = git(&worktree.path, &["rev-parse", "HEAD"]).parse().unwrap();
        let read = pull(7, &worktree, &head, false);
        fake.put(worktree.branch.clone().unwrap(), read);
        let (session, mut tools) = tools_in(&owner, &fixture, worktree.id).await.unwrap();
        let link = "https://github.com/owner/name/pull/7";
        let list = || ListBackgroundWork {
            session,
            known: None,
        };

        let outside = tools
            .call(
                "subscribe_change_request",
                json!({
                    "url": "https://github.com/owner/another/pull/7"
                }),
            )
            .await;
        assert!(outside.is_err());
        assert_eq!(
            code(
                owner
                    .call(StartChangeWatch {
                        url: link.parse().unwrap()
                    })
                    .await
            ),
            ErrorCode::Forbidden
        );
        let started = tools
            .call("subscribe_change_request", json!({ "url": link }))
            .await
            .unwrap();
        assert_eq!(started["url"], link);
        assert_eq!(started["pull"]["head_commit"], head.as_str());
        assert_eq!(started["subscribed"], json!(true));
        let first = visible_watch(&owner, session).await.unwrap();

        fake.fail(Some(Failure::Down));
        let stale = tools
            .call("subscribe_change_request", json!({ "url": link }))
            .await
            .unwrap();
        assert_eq!(stale["subscribed"], json!(true));
        assert_eq!(stale["stale"], json!(true));
        assert_eq!(stale["pull"]["head_commit"], head.as_str());
        fake.fail(None);

        let (updated, removed) = unsubscribe_while_reading(&owner, &mut tools, session, link)
            .await
            .expect("the known list must wake after successful Unsubscribe");
        assert_eq!(removed.get("removed"), Some(&json!(true)));
        assert!(updated.monitors.is_empty());
        let restarted = tools
            .call("subscribe_change_request", json!({ "url": link }))
            .await
            .unwrap();
        assert_eq!(restarted["subscribed"], json!(true));
        let replacement = visible_watch(&owner, session).await.unwrap();
        assert_ne!(first, replacement);
        let refused = stops_with_wrong_identity(&owner, session, first, replacement)
            .await
            .unwrap();
        assert_eq!(refused, (false, false));

        drop(tools);
        drop(owner);
        node.stop().await.unwrap();
        let node = start(&fixture, &fake).await;
        let owner = fixture.connect(&node).await;
        assert_eq!(visible_watch(&owner, session).await.unwrap(), replacement);
        let stopped = owner
            .call(StopBackgroundWork {
                session,
                watch: replacement,
            })
            .await
            .unwrap();
        assert!(stopped.removed);
        assert!(owner.call(list()).await.unwrap().monitors.is_empty());
        node.stop().await.unwrap();
    })
    .await;
}
