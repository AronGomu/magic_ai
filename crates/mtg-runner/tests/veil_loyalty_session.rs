#[path = "common/veil_loyalty.rs"]
mod fixture;
use mtg_core::{ObjectId, Player, game::*};
use mtg_runner::{
    matches,
    session::{Control, Prompt, Response, Session, Status},
};
fn complete(human: Player, perturb: bool) -> (Vec<u8>, usize) {
    let defs = fixture::definitions();
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut s = Session::development(fixture::reference().config.clone(), &defs, controls).unwrap();
    let mut private = 0;
    for response in fixture::responses(human) {
        loop {
            match s.status() {
                Status::Decision {
                    actor,
                    control: Control::Human,
                } if actor == human => break,
                Status::Failed(e) => panic!("{e}"),
                Status::Finished(_) => panic!("early finish"),
                _ => {
                    s.advance().unwrap();
                }
            }
        }
        let frame = s.observe(human).unwrap();
        let rev = frame.revision;
        if matches!(
            frame.prompt,
            Some(Prompt::Resolution(
                ResolutionPrompt::DiscardHand { .. } | ResolutionPrompt::SearchLibrary { .. }
            ))
        ) {
            private += 1;
            let before = s.inspect().unwrap();
            if perturb {
                for r in [
                    Response::Game(Action::Resolve {
                        choice: ResolutionChoice::DiscardCards {
                            cards: vec![ObjectId(u64::MAX)],
                        },
                    }),
                    Response::Game(Action::Resolve {
                        choice: ResolutionChoice::SearchLibrary { card: None },
                    }),
                ] {
                    assert!(s.submit(rev, human, r).is_err());
                    assert_eq!(s.inspect().unwrap(), before);
                }
                assert!(s.submit(rev - 1, human, response.clone()).is_err());
                assert_eq!(s.inspect().unwrap(), before);
            }
        }
        s.submit(rev, human, response).unwrap();
        assert_eq!(s.observe(human).unwrap().revision, rev + 1);
    }
    for _ in 0..20000 {
        if matches!(s.status(), Status::Finished(_)) {
            break;
        }
        s.advance().unwrap();
    }
    let r = s.recording().unwrap();
    matches::verify(r, &defs).unwrap();
    (serde_json::to_vec(r).unwrap(), private)
}
#[test]
fn actual_liliana_private_decisions_are_ordinary_and_atomic_for_both_seats() {
    for p in [Player::One, Player::Two] {
        let (normal, n) = complete(p, false);
        let (noisy, m) = complete(p, true);
        assert!(n > 0 && m == n);
        assert_eq!(normal, noisy);
        if let Some(root) = std::env::var_os("MAGIC_VEIL_LOYALTY_SESSION_ARTIFACTS") {
            use std::io::Write;
            let dir = std::path::PathBuf::from(root).join(format!("{p:?}"));
            std::fs::create_dir_all(&dir).unwrap();
            for (name, bytes) in [("normal.json", &normal), ("rejected.json", &noisy)] {
                std::fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(dir.join(name))
                    .unwrap()
                    .write_all(bytes)
                    .unwrap();
            }
            std::fs::write(
                dir.join("counts.json"),
                format!("{{\"private_choices\":{n}}}"),
            )
            .unwrap();
        }
    }
}
