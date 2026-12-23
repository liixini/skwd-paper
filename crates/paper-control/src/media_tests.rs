use super::*;

#[test]
fn video_ext_case_insensitive() {
    for extension in VIDEO_EXTS {
        assert!(is_video_path(&format!("/lib/clip.{extension}")), "{extension}");
        assert!(is_video_path(&format!("/lib/CLIP.{}", extension.to_uppercase())));
    }
    for path in ["/lib/a.png", "/lib/b.jpg", "/lib/c.webp", "/lib/noext", "/lib/mp4"] {
        assert!(!is_video_path(path), "{path}");
    }
}

#[test]
fn remote_urls_are_video_sources() {
    for url in [
        "http://127.0.0.1:8765/clip.mp4",
        "https://example.com/watch?v=abc",
        "HTTPS://example.com/live",
        "https://example.com/feed.m3u8",
        "rtsp://192.168.1.5:8554/cam",
        "RTMP://example.com/live/stream",
    ] {
        assert!(is_url(url), "{url}");
        assert!(is_remote_url(url), "{url}");
        assert!(is_video_path(url), "{url}");
    }
    for path in [
        "/lib/clip.mp4",
        "relative/path.mp4",
        "http://",
        "://example.com",
        "1http://example.com",
        "http:example.com",
        "/tmp/http://example.com",
        "my_scheme://example.com/video",
        "file:///tmp/clip.mp4",
    ] {
        assert!(!is_remote_url(path), "{path}");
    }
    let file_url = "file:///tmp/clip.mp4";
    assert!(is_url(file_url));
    assert!(is_video_path(file_url));
}

#[test]
fn remote_urls_in_embedded_commands_and_manifests() {
    for text in [
        "--audio-source https://example.com/audio.m4a",
        r#"[{"output":"DP-1","video":"http://127.0.0.1:8765/clip.mp4"}]"#,
        r#"{"assignments":[{"source":{"kind":"video","path":"https://example.com/v"}}]}"#,
        "url=rtsp://192.168.1.5:8554/cam",
    ] {
        assert!(contains_remote_url(text), "{text}");
    }
    for text in [
        r#"{"assignments":[{"source":{"kind":"video","path":"file:///tmp/clip.mp4"}}]}"#,
        "/tmp/http://example.com",
        "https://",
        r#"{"source":{"path":"my_scheme://example.com/video"}}"#,
        "/home/user/videos/clip.mp4",
    ] {
        assert!(!contains_remote_url(text), "{text}");
    }
}

#[test]
fn animated_gifs_use_video_but_single_frames_stay_static() {
    let directory = tempfile::tempdir().unwrap();
    for frames in [1, 2] {
        let path = directory.path().join(format!("{frames}.GIF"));
        let file = std::fs::File::create(&path).unwrap();
        let mut encoder = gif::Encoder::new(file, 2, 2, &[255, 0, 0, 0, 255, 0]).unwrap();
        for index in 0..frames {
            encoder
                .write_frame(&gif::Frame {
                    width: 2,
                    height: 2,
                    delay: 10,
                    buffer: std::borrow::Cow::Owned(vec![index; 4]),
                    ..Default::default()
                })
                .unwrap();
        }
        drop(encoder);
        assert_eq!(is_video_path(path.to_str().unwrap()), frames > 1);
    }
    let broken = directory.path().join("broken.gif");
    std::fs::write(&broken, b"GIF89a").unwrap();
    assert!(!is_video_path(broken.to_str().unwrap()));
}
