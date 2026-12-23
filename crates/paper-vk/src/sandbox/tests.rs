#[test]
fn filter_length_bounds() {
    let filter = paper_runtime::seccomp::deny_filter(super::BLOCKED);
    assert!(filter.len() >= 8);
    assert!(filter.len() < u16::MAX as usize);
}

#[test]
fn blocked_deny_set() {
    assert_eq!(super::BLOCKED.len(), 22);
    assert!(super::BLOCKED.contains(&libc::SYS_execve));
    assert!(super::BLOCKED.contains(&libc::SYS_ptrace));
    assert!(super::BLOCKED.contains(&libc::SYS_bpf));
}

#[test]
fn network_is_allowed_only_for_remote_url_arguments() {
    let remote =
        vec!["skwd-wall-vk".to_string(), "*".to_string(), "https://example.com/video".to_string()];
    assert!(super::arguments_use_network(&remote));
    let audio = vec![
        "skwd-wall-vk".to_string(),
        "*".to_string(),
        "/tmp/video.mp4".to_string(),
        "--audio-source".to_string(),
        "https://example.com/audio.m4a".to_string(),
    ];
    assert!(super::arguments_use_network(&audio));
    let local = vec!["skwd-wall-vk".to_string(), "*".to_string(), "/tmp/video.mp4".to_string()];
    assert!(!super::arguments_use_network(&local));
    let multi = vec![
        "skwd-wall-vk".to_string(),
        "--multi-json".to_string(),
        r#"[{"output":"DP-1","video":"https://example.com/video.mp4"}]"#.to_string(),
    ];
    assert!(super::arguments_use_network(&multi));
    let multi_local = vec![
        "skwd-wall-vk".to_string(),
        "--multi-json".to_string(),
        r#"[{"output":"DP-1","video":"file:///tmp/video.mp4"}]"#.to_string(),
    ];
    assert!(!super::arguments_use_network(&multi_local));
}

#[test]
fn reexec_unarmed() {
    assert_eq!(super::reexec(Vec::new()), "reexec thread not armed");
}
