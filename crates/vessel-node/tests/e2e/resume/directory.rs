use std::fs;

#[cfg(unix)]
use vessel_proto::parking::{ParkSession, WakeSession};
use vessel_proto::reload::ReloadSession;
use vessel_proto::{Delivery, ErrorCode, EventSeq, Mark, SessionStatus};

use super::{running, said, text};
use crate::agents::code;
#[cfg(unix)]
use crate::support::prompt;
use crate::support::{Fixture, ask, read_all, structured_spec, within};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn saved_chats_stay_readable_until_their_launch_directory_returns() {
    within(async {
        let fixture = Fixture::new();
        let cwd = fixture.cwd().join("old-checkout");
        let moved = fixture.cwd().join("moved-checkout");
        fs::create_dir(&cwd).unwrap();
        let spec = structured_spec(&fixture, None).with_cwd(cwd.clone());
        let node = fixture.start().await;
        let client = fixture.connect(&node).await;
        let mut sessions = Vec::new();
        for archive in [false, true] {
            let id = running(&client, spec.clone()).await;
            let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
            assert!(
                ask(&client, &mut stream, &mut Vec::new(), id, "plain")
                    .await
                    .contains("echo: plain")
            );
            if archive {
                let marked = client.mark(id, Mark::Archive).await.unwrap();
                assert!(marked.marks.archived_at.is_some());
            }
            sessions.push((id, archive, read_all(&client, id).await));
        }
        node.stop().await.unwrap();

        fs::rename(&cwd, &moved).unwrap();
        let node = fixture.start().await;
        let client = fixture.connect(&node).await;
        let listed = client.sessions().await.unwrap().len();
        let mut saved = Vec::new();
        for (id, archive, original) in sessions {
            let before = client.session(id).await.unwrap();
            let history = read_all(&client, id).await;
            assert_eq!(before.id, id);
            assert_eq!(before.spec.cwd.as_deref(), Some(cwd.as_path()));
            assert_eq!(before.marks.archived_at.is_some(), archive);
            assert!(before.harness_session.is_some());
            assert!(said(&history).contains("echo: plain"));
            assert!(history.starts_with(&original));
            let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
            for expected in &history {
                assert_eq!(&stream.next().await.unwrap().unwrap(), expected);
            }

            assert_eq!(code(client.resume_session(id).await), ErrorCode::Conflict);
            assert_eq!(
                code(client.call(ReloadSession { session: id }).await),
                ErrorCode::InvalidRequest
            );
            assert_eq!(
                code(client.prompt(id, text("plain"), Delivery::Start).await),
                ErrorCode::Conflict
            );
            assert_eq!(client.session(id).await.unwrap(), before);
            assert_eq!(read_all(&client, id).await, history);
            saved.push((before, history));
        }
        assert_eq!(
            code(client.create_session(spec.clone()).await),
            ErrorCode::InvalidRequest
        );
        // An occupied path is also unusable as a working directory.
        fs::write(&cwd, "file instead of a directory").unwrap();
        assert_eq!(
            code(client.create_session(spec).await),
            ErrorCode::InvalidRequest
        );
        let (first, _) = saved.first().unwrap();
        assert_eq!(
            code(client.resume_session(first.id).await),
            ErrorCode::Conflict
        );
        assert_eq!(client.sessions().await.unwrap().len(), listed);
        fs::rename(&cwd, fixture.cwd().join("not-a-checkout")).unwrap();
        fs::rename(&moved, &cwd).unwrap();

        for (before, history) in saved {
            let id = before.id;
            let resumed = client.resume_session(id).await.unwrap();
            assert_eq!(resumed.id, id);
            assert_eq!(resumed.status, SessionStatus::Running);
            assert_eq!(resumed.harness_session, before.harness_session);
            assert_eq!(resumed.spec.cwd, before.spec.cwd);
            let mut stream = client.follow(id, resumed.next_seq).await.unwrap();
            assert_eq!(
                ask(&client, &mut stream, &mut Vec::new(), id, "loaded").await,
                format!("loaded {}", before.harness_session.unwrap())
            );
            assert!(read_all(&client, id).await.starts_with(&history));
        }
        node.stop().await.unwrap();
    })
    .await;
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_live_provider_cannot_accept_prompts_without_its_directory() {
    within(async {
        let fixture = Fixture::new();
        let cwd = fixture.cwd().join("live-checkout");
        let moved = fixture.cwd().join("moved-checkout");
        fs::create_dir(&cwd).unwrap();
        let node = fixture.start().await;
        let client = fixture.connect(&node).await;
        let id = running(
            &client,
            structured_spec(&fixture, None).with_cwd(cwd.clone()),
        )
        .await;
        let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
        let mut seen = Vec::new();
        assert!(
            ask(&client, &mut stream, &mut seen, id, "plain")
                .await
                .contains("echo: plain")
        );

        fs::rename(&cwd, &moved).unwrap();
        let history = read_all(&client, id).await;
        assert_eq!(
            code(client.prompt(id, text("plain"), Delivery::Start).await),
            ErrorCode::InvalidRequest
        );
        assert_eq!(
            code(client.send(id, prompt("plain")).await),
            ErrorCode::InvalidRequest
        );
        assert_eq!(read_all(&client, id).await, history);

        fs::rename(&moved, &cwd).unwrap();
        assert!(
            ask(&client, &mut stream, &mut seen, id, "plain")
                .await
                .contains("echo: plain")
        );

        let parked = client.call(ParkSession { session: id }).await.unwrap();
        assert!(parked.parked.is_some());
        fs::rename(&cwd, &moved).unwrap();
        let history = read_all(&client, id).await;
        assert_eq!(
            code(client.call(WakeSession { session: id }).await),
            ErrorCode::InvalidRequest
        );
        assert_eq!(
            code(client.prompt(id, text("plain"), Delivery::Start).await),
            ErrorCode::InvalidRequest
        );
        assert!(client.session(id).await.unwrap().parked.is_some());
        assert_eq!(read_all(&client, id).await, history);

        fs::rename(&moved, &cwd).unwrap();
        assert!(
            ask(&client, &mut stream, &mut seen, id, "loaded")
                .await
                .contains("loaded")
        );
        assert!(client.session(id).await.unwrap().parked.is_none());
        node.stop().await.unwrap();
    })
    .await;
}
