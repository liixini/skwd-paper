use super::*;
use clap::Parser;

#[test]
fn named_outputs_share_one_transaction_and_expose_idle_policy() {
    let cli = crate::cli::Cli::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1,DP-2",
        "/wall/a.png",
        "--transition",
        "--idle-seconds",
        "30",
        "--replace-all",
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    assert_eq!(request.assignments.len(), 1);
    assert_eq!(request.assignments[0].outputs, ["DP-1", "DP-2"]);
    assert_eq!(request.policy.unwrap().idle_seconds, Some(30));
    assert!(request.replace_all);
}

#[test]
fn output_shorthand_preserves_protocol_validation() {
    for (output, valid) in
        [("ALL", true), ("*", true), ("DP-1,DP-1", false), ("DP-1,", false), ("DP-1,ALL", false)]
    {
        let cli = crate::cli::Cli::try_parse_from(["skwd-paper", "apply", output, "/wall/a.png"])
            .unwrap();
        let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
        let request = apply_request(args);
        assert_eq!(request.is_ok(), valid, "{output}");
        if valid {
            assert_eq!(request.unwrap().assignments[0].outputs, ["*"]);
        }
    }
}

#[test]
fn relative_paths_are_resolved_before_contacting_the_controller() {
    let cli = crate::cli::Cli::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "next.png",
        "--transition-from",
        "old.png",
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    let current = std::env::current_dir().unwrap();
    assert_eq!(Path::new(&request.assignments[0].source.path), current.join("next.png"));
    assert_eq!(
        Path::new(request.assignments[0].transition.as_ref().unwrap().from.as_ref().unwrap()),
        current.join("old.png")
    );
}

#[test]
fn remote_urls_are_not_absolutized() {
    let cli = crate::cli::Cli::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "https://example.com/watch?v=1",
        "--audio-source",
        "https://example.com/audio.m4a",
        "--transition",
        "--transition-from",
        "https://example.com/previous.mp4",
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    assert_eq!(request.assignments[0].source.kind, paper_control::SourceKind::Video);
    assert_eq!(request.assignments[0].source.path, "https://example.com/watch?v=1");
    assert_eq!(
        request.assignments[0].audio_source.as_deref(),
        Some("https://example.com/audio.m4a")
    );
    assert_eq!(
        request.assignments[0].transition.as_ref().unwrap().from.as_deref(),
        Some("https://example.com/previous.mp4")
    );
}

#[test]
fn manifest_with_remote_urls_is_not_absolutized() {
    let json = r#"{"assignments":[{"outputs":["DP-1"],"source":{"kind":"video","path":"https://example.com/watch?v=7"},"audio_source":"https://example.com/audio.m4a"}]}"#;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("composition.json");
    std::fs::write(&path, json).unwrap();
    let cli = <crate::cli::Cli as Parser>::try_parse_from([
        "skwd-paper",
        "apply",
        "--manifest",
        &format!("@{}", path.display()),
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    assert_eq!(request.assignments[0].source.path, "https://example.com/watch?v=7");
    assert_eq!(
        request.assignments[0].audio_source.as_deref(),
        Some("https://example.com/audio.m4a")
    );
}

#[test]
fn url_source_with_local_audio_source_is_resolved() {
    let cli = crate::cli::Cli::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "https://example.com/watch?v=7",
        "--audio-source",
        "audio.m4a",
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    let current = std::env::current_dir().unwrap();
    assert_eq!(request.assignments[0].source.path, "https://example.com/watch?v=7");
    assert_eq!(
        Path::new(request.assignments[0].audio_source.as_deref().unwrap()),
        current.join("audio.m4a")
    );
}

#[test]
fn static_source_with_audio_source_is_refused() {
    let cli = crate::cli::Cli::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "/wall/a.png",
        "--audio-source",
        "/wall/a.ogg",
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let error = apply_request(args).unwrap_err().to_string();
    assert!(error.contains("audio source is not supported"), "{error}");
}

#[test]
fn manifest_literal_and_file() {
    let json =
        r#"{"assignments":[{"outputs":["DP-1"],"source":{"kind":"video","path":"/wall/a.mp4"}}]}"#;
    assert_eq!(read_manifest(json).unwrap(), json);

    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("composition.json");
    std::fs::write(&path, json).unwrap();
    let value = format!("@{}", path.display());
    assert_eq!(read_manifest(&value).unwrap(), json);

    let cli =
        <crate::cli::Cli as Parser>::try_parse_from(["skwd-paper", "apply", "--manifest", &value])
            .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    assert_eq!(request.assignments[0].source.path, "/wall/a.mp4");
}

#[test]
fn manifest_file_bounded() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("too-large.json");
    std::fs::write(&path, vec![b'x'; (MAX_MANIFEST + 1) as usize]).unwrap();
    assert!(read_manifest(&format!("@{}", path.display())).is_err());
}

#[test]
fn transition_policy() {
    let cli = <crate::cli::Cli as Parser>::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "/wall/a.mp4",
        "--transition",
        "--effect",
        "fade",
        "--duration-ms",
        "800",
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    let transition = request.assignments[0].transition.as_ref().unwrap();
    assert_eq!(transition.effect(), "fade");
    assert_eq!(transition.duration_ms(), 800);
}

#[test]
fn scene_properties_map() {
    let cli = <crate::cli::Cli as Parser>::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "/wall/workshop/431960/123",
        "--kind",
        "we",
        "--properties",
        r#"{"tint":"1 0 0","fade":0.5}"#,
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    let request = apply_request(args).unwrap();
    let properties = request.assignments[0].source.properties.as_ref().unwrap();
    assert_eq!(properties.get("tint").unwrap(), &serde_json::json!("1 0 0"));
    assert_eq!(properties.get("fade").unwrap(), &serde_json::json!(0.5));
}

#[test]
fn scene_properties_rejected() {
    let cli = <crate::cli::Cli as Parser>::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "/wall/item",
        "--kind",
        "we",
        "--properties",
        "[1,2]",
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    assert!(apply_request(args).is_err());

    let cli = <crate::cli::Cli as Parser>::try_parse_from([
        "skwd-paper",
        "apply",
        "DP-1",
        "/wall/a.mp4",
        "--kind",
        "video",
        "--properties",
        r#"{"tint":"1 0 0"}"#,
    ])
    .unwrap();
    let crate::cli::Command::Apply(args) = cli.command else { panic!("expected apply") };
    assert!(apply_request(args).is_err());
}
