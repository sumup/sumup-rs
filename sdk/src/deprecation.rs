use crate::datetime::DateTime;
use reqwest::header::HeaderMap;

pub(crate) fn log_deprecation(headers: &HeaderMap) {
    let header = |name| headers.get(name)?.to_str().ok();
    let seconds = header("deprecation")
        .and_then(|value| value.strip_prefix('@'))
        .and_then(|value| value.parse::<i64>().ok());
    #[cfg(feature = "chrono")]
    let (deprecated_at, sunset_at) = (
        seconds.and_then(|s| DateTime::from_timestamp(s, 0)),
        header("sunset").and_then(|value| {
            chrono::DateTime::parse_from_rfc2822(value)
                .ok()
                .map(|d| d.to_utc())
        }),
    );
    #[cfg(feature = "jiff")]
    let (deprecated_at, sunset_at) = (
        seconds.and_then(|s| DateTime::from_second(s).ok()),
        header("sunset").and_then(|value| {
            jiff::fmt::rfc2822::DateTimeParser::new()
                .parse_timestamp(value)
                .ok()
        }),
    );
    if deprecated_at.is_none() && sunset_at.is_none() {
        return;
    }

    let mut successor_version = None;
    let mut documentation = None;
    for value in headers.get_all("link") {
        let Ok(value) = value.to_str() else { continue };
        for link in value.split('<').skip(1) {
            let Some((url, params)) = link.split_once('>') else {
                continue;
            };
            let relation = params.split([';', ',']).nth(1).map(str::trim);
            match relation {
                Some("rel=\"successor-version\"") => successor_version = Some(url),
                Some("rel=\"deprecation\"") => documentation = Some(url),
                _ => {}
            }
        }
    }
    // A logger failure must not mask an API error or interrupt a payment.
    let _ = std::panic::catch_unwind(|| {
        let mut message = String::from("SumUp API deprecation notice.");
        if let Some(date) = deprecated_at {
            message.push_str(&format!(" Deprecated as of {date:?}."));
        }
        if let Some(date) = sunset_at {
            message.push_str(&format!(" Scheduled for removal on {date:?}."));
        }
        if let Some(url) = successor_version {
            message.push_str(&format!(" Use {url} instead."));
        }
        if let Some(url) = documentation {
            message.push_str(&format!(" See {url}"));
        }
        log::warn!("{message}");
    });
}
