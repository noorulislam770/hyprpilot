//! Live web browsing, weather lookup, and SSRF-safe HTTP page fetch for HyprPilot.
//!
//! Provides zero-API-key read-only web capabilities:
//! - [`get_weather`]: live weather & 3-day forecast via `wttr.in` with Open-Meteo fallback
//! - [`web_search`]: live web search via DuckDuckGo HTML with Wikipedia OpenSearch fallback
//! - [`web_fetch`]: SSRF-hardened HTTP(S) page fetcher converting HTML to readable Markdown

use anyhow::{Context, Result, bail};
use reqwest::header::{CONTENT_TYPE, LOCATION, USER_AGENT};
use serde_json::Value;
use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

const WEB_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) HyprPilot/0.21 Safari/537.36";
const MAX_FETCH_BYTES: usize = 1024 * 1024;
const MAX_REDIRECT_HOPS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

/// Percent-encodes a string for URL path/query parameters.
pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            other => {
                let _ = write!(out, "%{other:02X}");
            }
        }
    }
    out
}

/// Percent-decodes a query/URL component (`+` treated as space).
pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                    if let Ok(val) = u8::from_str_radix(hex, 16) {
                        out.push(val);
                        i += 3;
                        continue;
                    }
                }
                out.push(bytes[i]);
                i += 1;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            other => {
                out.push(other);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Returns `true` only when `ip` is globally routable (rejects loopback, private, link-local,
/// ULA, CGNAT, multicast, broadcast, documentation, and unspecified ranges).
pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public_ipv4(v4);
            }
            let seg0 = v6.segments()[0];
            let is_ula = (seg0 & 0xfe00) == 0xfc00;
            let is_link_local = (seg0 & 0xffc0) == 0xfe80;
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || is_ula
                || is_link_local)
        }
    }
}

fn is_public_ipv4(v4: Ipv4Addr) -> bool {
    let oct = v4.octets();
    let is_cgnat = oct[0] == 100 && (oct[1] & 0b1100_0000) == 64;
    let is_this_net = oct[0] == 0;
    !(v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        || v4.is_documentation()
        || is_cgnat
        || is_this_net)
}

/// Parses and validates that `raw` is a public `http://` or `https://` URL (SSRF preflight).
pub fn validate_public_url(raw: &str) -> Result<reqwest::Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("URL cannot be empty");
    }
    let parsed = reqwest::Url::parse(trimmed).context("invalid URL")?;
    match parsed.scheme() {
        "http" | "https" => {}
        other => bail!("unsupported URL scheme '{other}' (only http and https are allowed)"),
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("URL is missing a host"))?;
    let host_lc = host.trim_end_matches('.').to_ascii_lowercase();
    if host_lc.is_empty()
        || host_lc == "localhost"
        || host_lc.ends_with(".localhost")
        || host_lc.ends_with(".local")
        || host_lc.ends_with(".internal")
        || host_lc.ends_with(".localdomain")
        || host_lc.ends_with(".arpa")
        || !host_lc.contains('.') && host_lc.parse::<IpAddr>().is_err()
    {
        // Reject single-label internal hostnames and reserved local suffixes; literal IPs check below.
        if host_lc.trim_matches(['[', ']']).parse::<IpAddr>().is_err() {
            bail!("refusing internal or non-public hostname '{host}'");
        }
    }

    let bare = host.trim_matches(['[', ']']);
    if let Ok(ip) = bare.parse::<IpAddr>() {
        if !is_public_ip(ip) {
            bail!("refusing non-public IP address '{ip}'");
        }
    } else if let Ok(num) = bare.parse::<u32>() {
        let ip = IpAddr::V4(Ipv4Addr::from(num));
        if !is_public_ip(ip) {
            bail!("refusing non-public numeric IP host '{host}'");
        }
    }
    Ok(parsed)
}

/// Resolves DNS for `url` and confirms every returned IP address is public.
pub async fn validate_public_url_dns(url: &reqwest::Url) -> Result<()> {
    let host = url
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("URL missing host"))?;
    let bare = host.trim_matches(['[', ']']);
    if let Ok(ip) = bare.parse::<IpAddr>() {
        if !is_public_ip(ip) {
            bail!("refusing non-public IP address '{ip}'");
        }
        return Ok(());
    }
    let port = url.port_or_known_default().unwrap_or(443);
    let mut resolved = tokio::net::lookup_host((bare, port))
        .await
        .with_context(|| format!("DNS lookup failed for '{host}'"))?;
    let mut count = 0usize;
    for addr in &mut resolved {
        count += 1;
        if !is_public_ip(addr.ip()) {
            bail!(
                "refusing '{host}': resolves to non-public IP address {}",
                addr.ip()
            );
        }
    }
    if count == 0 {
        bail!("DNS returned no addresses for '{host}'");
    }
    Ok(())
}

/// Fetches live weather and a 3-day outlook for `location` (or auto-detected IP location when `None`).
pub async fn get_weather(client: &reqwest::Client, location: Option<&str>) -> Result<String> {
    let clean_loc = location.map(str::trim).filter(|s| {
        !s.is_empty()
            && !matches!(
                s.to_ascii_lowercase().as_str(),
                "auto" | "current" | "here" | "local" | "my location"
            )
    });

    let wttr_url = match clean_loc {
        Some(loc) => format!("https://wttr.in/{}?format=j1", percent_encode(loc)),
        None => "https://wttr.in/?format=j1".to_string(),
    };

    if let Ok(resp) = client
        .get(&wttr_url)
        .header(USER_AGENT, "curl/8.5.0")
        .timeout(Duration::from_secs(10))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(body) = resp.text().await {
                if let Ok(formatted) = format_wttr_json(&body, clean_loc) {
                    return Ok(formatted);
                }
            }
        }
    }

    if let Some(city) = clean_loc {
        if let Ok(formatted) = fetch_open_meteo_weather(client, city).await {
            return Ok(formatted);
        }
    }

    bail!(
        "Unable to fetch live weather right now (both wttr.in and fallback geocoding failed). \
         Check internet connectivity or specify a city name."
    )
}

/// Pure testable formatter for `wttr.in/?format=j1` payloads.
pub fn format_wttr_json(json_str: &str, requested_loc: Option<&str>) -> Result<String> {
    let root: Value = serde_json::from_str(json_str).context("invalid wttr.in JSON")?;
    let cur = root
        .get("current_condition")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .ok_or_else(|| anyhow::anyhow!("missing current_condition"))?;

    let area = root
        .get("nearest_area")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first());
    let area_name = area
        .and_then(|a| first_nested_value(a, "areaName"))
        .or_else(|| requested_loc.map(str::to_string))
        .unwrap_or_else(|| "Current Location".to_string());
    let country = area
        .and_then(|a| first_nested_value(a, "country"))
        .unwrap_or_default();
    let place = if country.is_empty() || area_name.eq_ignore_ascii_case(&country) {
        area_name
    } else {
        format!("{area_name}, {country}")
    };

    let temp_c = cur.get("temp_C").and_then(|v| v.as_str()).unwrap_or("?");
    let temp_f = cur.get("temp_F").and_then(|v| v.as_str()).unwrap_or("?");
    let feels_c = cur.get("FeelsLikeC").and_then(|v| v.as_str()).unwrap_or("?");
    let feels_f = cur.get("FeelsLikeF").and_then(|v| v.as_str()).unwrap_or("?");
    let desc = first_nested_value(cur, "weatherDesc").unwrap_or_else(|| "Unknown".to_string());
    let humidity = cur.get("humidity").and_then(|v| v.as_str()).unwrap_or("?");
    let wind_kph = cur
        .get("windspeedKmph")
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    let wind_dir = cur
        .get("winddir16Point")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let precip = cur.get("precipMM").and_then(|v| v.as_str()).unwrap_or("0.0");
    let obs_time = cur
        .get("localObsDateTime")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let mut out = String::new();
    let _ = writeln!(out, "Location: {place}");
    if !obs_time.is_empty() {
        let _ = writeln!(out, "Observed: {obs_time}");
    }
    let _ = writeln!(
        out,
        "Current: {desc} | {temp_c}°C ({temp_f}°F), feels like {feels_c}°C ({feels_f}°F)"
    );
    let _ = writeln!(
        out,
        "Details: Humidity {humidity}%, Wind {wind_kph} km/h {wind_dir}, Precip {precip} mm"
    );

    if let Some(days) = root.get("weather").and_then(|v| v.as_array()) {
        if !days.is_empty() {
            out.push_str("\nForecast:\n");
            for day in days.iter().take(3) {
                let date = day.get("date").and_then(|v| v.as_str()).unwrap_or("?");
                let min_c = day.get("mintempC").and_then(|v| v.as_str()).unwrap_or("?");
                let max_c = day.get("maxtempC").and_then(|v| v.as_str()).unwrap_or("?");
                let min_f = day.get("mintempF").and_then(|v| v.as_str()).unwrap_or("?");
                let max_f = day.get("maxtempF").and_then(|v| v.as_str()).unwrap_or("?");
                let midday_desc = day
                    .get("hourly")
                    .and_then(|h| h.as_array())
                    .and_then(|arr| arr.get(arr.len() / 2))
                    .and_then(|slot| first_nested_value(slot, "weatherDesc"))
                    .unwrap_or_default();
                if midday_desc.is_empty() {
                    let _ = writeln!(out, "- {date}: {min_c}..{max_c}°C ({min_f}..{max_f}°F)");
                } else {
                    let _ = writeln!(
                        out,
                        "- {date}: {midday_desc}, {min_c}..{max_c}°C ({min_f}..{max_f}°F)"
                    );
                }
            }
        }
    }

    Ok(out.trim().to_string())
}

fn first_nested_value(obj: &Value, key: &str) -> Option<String> {
    obj.get(key)?
        .as_array()?
        .first()?
        .get("value")?
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

async fn fetch_open_meteo_weather(client: &reqwest::Client, city: &str) -> Result<String> {
    let geo_url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&format=json",
        percent_encode(city)
    );
    let geo: Value = client
        .get(&geo_url)
        .timeout(Duration::from_secs(10))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let hit = geo
        .get("results")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .ok_or_else(|| anyhow::anyhow!("location '{city}' not found"))?;
    let lat = hit.get("latitude").and_then(|v| v.as_f64()).context("missing latitude")?;
    let lon = hit.get("longitude").and_then(|v| v.as_f64()).context("missing longitude")?;
    let name = hit.get("name").and_then(|v| v.as_str()).unwrap_or(city);
    let country = hit.get("country").and_then(|v| v.as_str()).unwrap_or("");

    let fc_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=temperature_2m,relative_humidity_2m,apparent_temperature,precipitation,weather_code,wind_speed_10m\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max\
         &forecast_days=3&timezone=auto"
    );
    let fc: Value = client
        .get(&fc_url)
        .timeout(Duration::from_secs(10))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let cur = fc.get("current").context("missing current weather")?;
    let temp = cur.get("temperature_2m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let feels = cur.get("apparent_temperature").and_then(|v| v.as_f64()).unwrap_or(temp);
    let hum = cur.get("relative_humidity_2m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let wind = cur.get("wind_speed_10m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let precip = cur.get("precipitation").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let code = cur.get("weather_code").and_then(|v| v.as_u64()).unwrap_or(0);
    let desc = wmo_weather_desc(code);

    let mut out = String::new();
    let place = if country.is_empty() {
        name.to_string()
    } else {
        format!("{name}, {country}")
    };
    let _ = writeln!(out, "Location: {place} (source: Open-Meteo)");
    let _ = writeln!(
        out,
        "Current: {desc} | {temp:.1}°C ({:.1}°F), feels like {feels:.1}°C",
        temp * 9.0 / 5.0 + 32.0
    );
    let _ = writeln!(
        out,
        "Details: Humidity {hum:.0}%, Wind {wind:.1} km/h, Precip {precip:.1} mm"
    );

    if let (Some(dates), Some(mins), Some(maxs), Some(codes)) = (
        fc.pointer("/daily/time").and_then(|v| v.as_array()),
        fc.pointer("/daily/temperature_2m_min").and_then(|v| v.as_array()),
        fc.pointer("/daily/temperature_2m_max").and_then(|v| v.as_array()),
        fc.pointer("/daily/weather_code").and_then(|v| v.as_array()),
    ) {
        out.push_str("\nForecast:\n");
        for i in 0..dates.len().min(3) {
            let d = dates[i].as_str().unwrap_or("?");
            let lo = mins.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let hi = maxs.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let dc = codes.get(i).and_then(|v| v.as_u64()).unwrap_or(0);
            let _ = writeln!(out, "- {d}: {}, {lo:.1}..{hi:.1}°C", wmo_weather_desc(dc));
        }
    }
    Ok(out.trim().to_string())
}

fn wmo_weather_desc(code: u64) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mainly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 | 53 | 55 | 56 | 57 => "Drizzle",
        61 | 63 | 65 | 66 | 67 => "Rain",
        71 | 73 | 75 | 77 => "Snow",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95 | 96 | 99 => "Thunderstorm",
        _ => "Variable conditions",
    }
}

/// Runs a live web search via DuckDuckGo HTML (with Wikipedia OpenSearch fallback).
pub async fn web_search(
    client: &reqwest::Client,
    query: &str,
    max_results: usize,
) -> Result<String> {
    let q = query.trim();
    if q.is_empty() {
        bail!("Search query cannot be empty");
    }
    let limit = max_results.clamp(1, 8);
    let ddg_url = format!("https://html.duckduckgo.com/html/?q={}", percent_encode(q));

    if let Ok(resp) = client
        .get(&ddg_url)
        .header(USER_AGENT, WEB_USER_AGENT)
        .header("Accept-Language", "en-US,en;q=0.9")
        .timeout(Duration::from_secs(12))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(html) = resp.text().await {
                let hits = parse_duckduckgo_html(&html, limit);
                if !hits.is_empty() {
                    return Ok(format_search_results(q, "DuckDuckGo", &hits));
                }
            }
        }
    }

    // Fallback: Wikipedia OpenSearch API
    let wiki_url = format!(
        "https://en.wikipedia.org/w/api.php?action=opensearch&search={}&limit={limit}&format=json",
        percent_encode(q)
    );
    let resp = client
        .get(&wiki_url)
        .header(USER_AGENT, WEB_USER_AGENT)
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .context("live web search failed")?
        .error_for_status()
        .context("search fallback returned error status")?;
    let val: Value = resp.json().await.context("invalid Wikipedia search JSON")?;
    let titles = val.get(1).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let descs = val.get(2).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let urls = val.get(3).and_then(|v| v.as_array()).cloned().unwrap_or_default();

    let mut hits = Vec::new();
    for i in 0..titles.len().min(limit) {
        let title = titles[i].as_str().unwrap_or("").trim().to_string();
        let url = urls.get(i).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let snippet = descs.get(i).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if !title.is_empty() && !url.is_empty() {
            hits.push(SearchResult { title, url, snippet });
        }
    }
    if hits.is_empty() {
        return Ok(format!("No web search results found for \"{q}\"."));
    }
    Ok(format_search_results(q, "Wikipedia OpenSearch", &hits))
}

fn format_search_results(query: &str, source: &str, hits: &[SearchResult]) -> String {
    let mut out = format!("Web search results for \"{query}\" ({source}):\n");
    for (idx, h) in hits.iter().enumerate() {
        let _ = writeln!(out, "\n{}. {}", idx + 1, h.title);
        let _ = writeln!(out, "   URL: {}", h.url);
        if !h.snippet.is_empty() {
            let _ = writeln!(out, "   {}", h.snippet);
        }
    }
    out.trim().to_string()
}

/// Parses DuckDuckGo HTML search results cleanly and unwraps `uddg=` redirect targets.
pub fn parse_duckduckgo_html(html: &str, max_results: usize) -> Vec<SearchResult> {
    let mut results = Vec::new();
    let mut pos = 0usize;

    while results.len() < max_results && pos < html.len() {
        let Some(rel_anchor) = html[pos..].find("class=\"result__a\"") else {
            break;
        };
        let anchor_marker = pos + rel_anchor;
        // Back up to '<a' tag start so href="..." before class="result__a" is captured too.
        let tag_start = html[..anchor_marker].rfind("<a").unwrap_or(anchor_marker);
        let Some(tag_end_rel) = html[tag_start..].find('>') else {
            break;
        };
        let open_tag = &html[tag_start..tag_start + tag_end_rel];
        let raw_href = extract_attr(open_tag, "href").unwrap_or_default();
        let url = unwrap_ddg_url(&raw_href);

        let text_start = tag_start + tag_end_rel + 1;
        let Some(close_rel) = html[text_start..].find("</a>") else {
            pos = text_start;
            continue;
        };
        let title = strip_html_tags(&html[text_start..text_start + close_rel]);
        pos = text_start + close_rel + 4;

        // Look ahead inside the current result block (until next result__a) for snippet.
        let next_result_rel = html[pos..]
            .find("class=\"result__a\"")
            .unwrap_or(html.len().saturating_sub(pos));
        let window = &html[pos..pos + next_result_rel];
        let snippet = extract_snippet(window);

        if !title.is_empty() && !url.is_empty() && (url.starts_with("http://") || url.starts_with("https://")) {
            results.push(SearchResult { title, url, snippet });
        }
    }
    results
}

fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    if let Some(start) = tag.find(&needle) {
        let rest = &tag[start + needle.len()..];
        if let Some(end) = rest.find('"') {
            return Some(decode_html_entities(&rest[..end]));
        }
    }
    let needle_sq = format!("{attr}='");
    if let Some(start) = tag.find(&needle_sq) {
        let rest = &tag[start + needle_sq.len()..];
        if let Some(end) = rest.find('\'') {
            return Some(decode_html_entities(&rest[..end]));
        }
    }
    None
}

fn unwrap_ddg_url(raw_href: &str) -> String {
    let href = raw_href.trim();
    let normalized = if href.starts_with("//") {
        format!("https:{href}")
    } else {
        href.to_string()
    };
    if let Some(q_idx) = normalized.find("uddg=") {
        let after = &normalized[q_idx + "uddg=".len()..];
        let encoded = after.split('&').next().unwrap_or(after);
        return percent_decode(encoded);
    }
    normalized
}

fn extract_snippet(window: &str) -> String {
    for marker in ["class=\"result__snippet\"", "class='result__snippet'"] {
        if let Some(m_idx) = window.find(marker) {
            if let Some(gt) = window[m_idx..].find('>') {
                let inner_start = m_idx + gt + 1;
                if let Some(end) = window[inner_start..].find("</a>").or_else(|| window[inner_start..].find("</div")) {
                    return strip_html_tags(&window[inner_start..inner_start + end]);
                }
            }
        }
    }
    String::new()
}

fn strip_html_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    decode_html_entities(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ")
}

/// Fetches a public HTTP(S) page cleanly (SSRF + DNS rebinding guarded on every redirect hop)
/// and converts HTML content into concise readable text.
pub async fn web_fetch(url: &str, max_chars: usize) -> Result<String> {
    let char_limit = max_chars.clamp(500, 20_000);
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(WEB_USER_AGENT)
        .timeout(Duration::from_secs(12))
        .build()
        .context("failed to build HTTP fetch client")?;

    let mut current = validate_public_url(url)?;
    let mut resp = None;
    for _hop in 0..=MAX_REDIRECT_HOPS {
        validate_public_url_dns(&current).await?;
        let r = client
            .get(current.clone())
            .send()
            .await
            .with_context(|| format!("failed to fetch {current}"))?;
        if r.status().is_redirection() {
            let loc = r
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| anyhow::anyhow!("redirect missing Location header"))?;
            current = current.join(loc).context("invalid redirect target URL")?;
            current = validate_public_url(current.as_str())?;
            continue;
        }
        resp = Some(r);
        break;
    }

    let mut r = resp.ok_or_else(|| anyhow::anyhow!("too many HTTP redirects"))?;
    if !r.status().is_success() {
        bail!("HTTP {} fetching {}", r.status(), current);
    }

    let content_type = r
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !content_type.is_empty()
        && !content_type.contains("text/")
        && !content_type.contains("html")
        && !content_type.contains("json")
        && !content_type.contains("xml")
    {
        bail!("unsupported binary content type '{content_type}' at {current}");
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = r.chunk().await.context("failed reading HTTP response")? {
        let take = chunk.len().min(MAX_FETCH_BYTES.saturating_sub(bytes.len()));
        bytes.extend_from_slice(&chunk[..take]);
        if bytes.len() >= MAX_FETCH_BYTES {
            break;
        }
    }

    let text = String::from_utf8_lossy(&bytes).into_owned();
    let readable = if content_type.contains("html")
        || text.trim_start().to_ascii_lowercase().starts_with('<')
    {
        crate::preview::html_to_readable_markdown(&text)
    } else {
        text
    };

    let mut clipped: String = readable.chars().take(char_limit).collect();
    if readable.chars().count() > char_limit {
        clipped.push_str("\n\n...(truncated)");
    }
    Ok(format!("Fetched {current}:\n\n{clipped}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssrf_blocks_loopback_private_and_metadata_urls() {
        for bad in [
            "http://127.0.0.1:8080/secret",
            "http://localhost/admin",
            "http://[::1]/",
            "http://10.0.0.1/status",
            "http://172.16.5.4/",
            "http://192.168.1.1/",
            "http://169.254.169.254/latest/meta-data/",
            "http://100.64.0.1/",
            "file:///etc/passwd",
            "ftp://example.com/",
            "http://printer.local/",
        ] {
            assert!(
                validate_public_url(bad).is_err(),
                "expected SSRF guard to reject {bad}"
            );
        }
        assert!(validate_public_url("https://wttr.in/London?format=j1").is_ok());
        assert!(validate_public_url("https://example.com/docs").is_ok());
    }

    #[test]
    fn parses_duckduckgo_html_and_unwraps_uddg_urls() {
        let html = r##"
        <div class="result">
          <h2 class="result__title">
            <a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fhyprland.org%2F&amp;rut=abc">Hyprland <b>Wiki</b> &amp; Docs</a>
          </h2>
          <a class="result__snippet" href="#">Dynamic tiling Wayland compositor &amp; configuration reference.</a>
        </div>
        <div class="result">
          <h2 class="result__title">
            <a class="result__a" href="https://example.org/weather">Weather Report</a>
          </h2>
          <div class="result__snippet">Sunny with mild breeze today.</div>
        </div>
        "##;
        let hits = parse_duckduckgo_html(html, 5);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].title, "Hyprland Wiki & Docs");
        assert_eq!(hits[0].url, "https://hyprland.org/");
        assert!(hits[0].snippet.contains("Wayland compositor"));
        assert_eq!(hits[1].url, "https://example.org/weather");
        assert_eq!(hits[1].snippet, "Sunny with mild breeze today.");
    }

    #[test]
    fn formats_wttr_json_weather_cleanly() {
        let sample = r#"{
          "current_condition": [{
            "temp_C": "21",
            "temp_F": "70",
            "FeelsLikeC": "20",
            "FeelsLikeF": "68",
            "humidity": "55",
            "windspeedKmph": "12",
            "winddir16Point": "NW",
            "precipMM": "0.0",
            "localObsDateTime": "2026-12-12 03:00 AM",
            "weatherDesc": [{"value": "Partly cloudy"}]
          }],
          "nearest_area": [{
            "areaName": [{"value": "Lahore"}],
            "country": [{"value": "Pakistan"}]
          }],
          "weather": [{
            "date": "2026-12-12",
            "mintempC": "11",
            "maxtempC": "23",
            "mintempF": "52",
            "maxtempF": "73",
            "hourly": [
              {"weatherDesc": [{"value": "Sunny"}]},
              {"weatherDesc": [{"value": "Sunny"}]}
            ]
          }]
        }"#;
        let out = format_wttr_json(sample, Some("Lahore")).unwrap();
        assert!(out.contains("Lahore, Pakistan"), "got:\n{out}");
        assert!(out.contains("Partly cloudy | 21°C (70°F)"), "got:\n{out}");
        assert!(out.contains("2026-12-12: Sunny, 11..23°C"), "got:\n{out}");
    }
}
