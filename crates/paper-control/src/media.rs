use std::path::Path;

pub const VIDEO_EXTS: &[&str] =
    &["mp4", "mkv", "webm", "mov", "avi", "m4v", "flv", "wmv", "h264", "ivf"];

const NETWORK_SCHEMES: &[&str] = &[
    "http", "https", "rtsp", "rtsps", "rtmp", "rtmpe", "rtmps", "rtmpt", "rtmpte", "rtmpts", "tcp",
    "tls", "udp", "ftp", "ftps", "sftp", "srt",
];

fn url_parts(path: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = path.split_once("://")?;
    (!rest.is_empty()
        && scheme.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')))
    .then_some((scheme, rest))
}

fn is_network_scheme(scheme: &str) -> bool {
    NETWORK_SCHEMES.iter().any(|known| known.eq_ignore_ascii_case(scheme))
}

pub fn is_url(path: &str) -> bool {
    url_parts(path).is_some()
}

pub fn is_remote_url(path: &str) -> bool {
    url_parts(path).is_some_and(|(scheme, _)| is_network_scheme(scheme))
}

pub fn contains_remote_url(text: &str) -> bool {
    text.match_indices("://").any(|(end, _)| {
        let before = &text[..end];
        let start = before
            .rfind(|character: char| {
                !(character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.'))
            })
            .map_or(0, |index| index + before[index..].chars().next().map_or(1, char::len_utf8));
        let scheme = &before[start..];
        let boundary = start == 0
            || matches!(
                before.as_bytes()[start - 1],
                b'"' | b'\''
                    | b':'
                    | b'='
                    | b','
                    | b'['
                    | b'{'
                    | b'('
                    | b' '
                    | b'\t'
                    | b'\n'
                    | b'\r'
            );
        boundary
            && !scheme.is_empty()
            && scheme.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && is_network_scheme(scheme)
            && !text[end + 3..].is_empty()
    })
}

pub fn is_video_path(path: &str) -> bool {
    if is_url(path) {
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
