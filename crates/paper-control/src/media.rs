use std::path::Path;

pub const VIDEO_EXTS: &[&str] =
    &["mp4", "mkv", "webm", "mov", "avi", "m4v", "flv", "wmv", "h264", "ivf"];

pub fn is_remote_url(path: &str) -> bool {
    let Some((scheme, rest)) = path.split_once("://") else {
        return false;
    };
    !rest.is_empty()
        && scheme.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
}

pub fn is_video_path(path: &str) -> bool {
    if is_remote_url(path) {
        return true;
    }
    Path::new(path).extension().and_then(|extension| extension.to_str()).is_some_and(|extension| {
        VIDEO_EXTS.iter().any(|video_extension| extension.eq_ignore_ascii_case(video_extension))
            || (extension.eq_ignore_ascii_case("gif") && animated_gif(path).unwrap_or(false))
    })
}

fn animated_gif(path: &str) -> Result<bool, gif::DecodingError> {
    let file = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut options = gif::DecodeOptions::new();
    options.skip_frame_decoding(true);
    let mut decoder = options.read_info(file)?;
    Ok(decoder.read_next_frame()?.is_some() && decoder.read_next_frame()?.is_some())
}

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
