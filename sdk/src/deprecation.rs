use crate::datetime::DateTime;
use reqwest::header::HeaderMap;
use std::collections::HashMap;
use std::io::Write;
use std::sync::Mutex;

/// Dates and links advertised by an API operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeprecationNotice {
    pub operation_id: &'static str,
    pub deprecated_at: Option<DateTime>,
    pub sunset_at: Option<DateTime>,
    pub successor_version: Option<String>,
    pub documentation: Option<String>,
}

impl DeprecationNotice {
    fn parse(operation_id: &'static str, headers: &HeaderMap) -> Option<Self> {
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
            return None;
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
                    Some("rel=\"successor-version\"") => successor_version = Some(url.to_owned()),
                    Some("rel=\"deprecation\"") => documentation = Some(url.to_owned()),
                    _ => {}
                }
            }
        }
        Some(Self {
            operation_id,
            deprecated_at,
            sunset_at,
            successor_version,
            documentation,
        })
    }
}

pub(crate) struct Deprecations {
    last: Mutex<HashMap<&'static str, DeprecationNotice>>,
    handler: Box<dyn Fn(DeprecationNotice) + Send + Sync>,
}

impl std::fmt::Debug for Deprecations {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Deprecations").finish_non_exhaustive()
    }
}

impl Default for Deprecations {
    fn default() -> Self {
        Self::new(|notice| {
            let _ = writeln!(std::io::stderr(), "SumUp API deprecation: {notice:?}");
        })
    }
}

impl Deprecations {
    pub(crate) fn new(handler: impl Fn(DeprecationNotice) + Send + Sync + 'static) -> Self {
        Self {
            last: Mutex::default(),
            handler: Box::new(handler),
        }
    }

    pub(crate) fn report(&self, operation_id: &'static str, headers: &HeaderMap) {
        let Some(notice) = DeprecationNotice::parse(operation_id, headers) else {
            return;
        };
        {
            let Ok(mut last) = self.last.lock() else {
                return;
            };
            if last.get(operation_id) == Some(&notice) {
                return;
            }
            last.insert(operation_id, notice.clone());
        }
        // A diagnostic must not interrupt a payment or mask an API error.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.handler)(notice)));
    }
}
