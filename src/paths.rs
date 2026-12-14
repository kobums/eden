//! eden이 홈 디렉터리 아래에 두는 파일의 위치.
//!
//! 설정은 `~/.config/eden/config`, 나머지(mux 소켓·셸 통합 스크립트·
//! `layout.json`·`panic.log`)는 `~/.cache/eden/` 아래에 둔다. 경로 문자열과
//! `HOME` 조회가 모듈마다 흩어져 있으면 한 곳만 바뀌어 어긋나기 쉬워 여기
//! 모았다. 데몬·GUI·CLI가 같은 규칙으로 계산해야 서로를 찾는다.

use std::path::PathBuf;

/// 홈 기준 캐시 디렉터리.
const CACHE_DIR: &str = ".cache/eden";
/// 홈 기준 설정 파일.
const CONFIG_FILE: &str = ".config/eden/config";

/// `$HOME`. 없거나 UTF-8이 아니면 None.
pub fn home() -> Option<String> {
    std::env::var("HOME").ok()
}

/// `$HOME`, 없으면 `/tmp` — 경로가 반드시 있어야 하는 곳(mux 소켓·레이아웃)용.
pub fn home_or_tmp() -> String {
    home().unwrap_or_else(|| "/tmp".into())
}

/// `<home>/.cache/eden/<rel>`.
pub fn cache_path_in(home: &str, rel: &str) -> PathBuf {
    PathBuf::from(home).join(CACHE_DIR).join(rel)
}

/// `~/.cache/eden/<rel>`. HOME이 없으면 None.
pub fn cache_path(rel: &str) -> Option<PathBuf> {
    home().map(|home| cache_path_in(&home, rel))
}

/// `~/.config/eden/config`. HOME이 없으면 None.
pub fn config_path() -> Option<PathBuf> {
    home().map(|home| PathBuf::from(home).join(CONFIG_FILE))
}

/// `/Users/me/x` → `~/x`. 홈 자체는 `~`. 경로 경계에서만 줄인다 —
/// 홈이 `/Users/me`일 때 `/Users/meow`는 그대로 둔다.
pub fn abbreviate_home(path: &str, home: &str) -> String {
    if home.is_empty() {
        return path.to_string();
    }
    match path.strip_prefix(home) {
        Some("") => "~".to_string(),
        Some(rest) if rest.starts_with('/') => format!("~{rest}"),
        _ => path.to_string(),
    }
}

/// 경로 맨 앞의 `~/`를 홈 디렉터리로 푼다. HOME이 없으면 그대로.
pub fn expand_home(path: &str) -> String {
    match (path.strip_prefix("~/"), home()) {
        (Some(rest), Some(home)) => format!("{home}/{rest}"),
        _ => path.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_path_is_under_dot_cache_eden() {
        assert_eq!(
            cache_path_in("/Users/me", "mux/control.sock"),
            PathBuf::from("/Users/me/.cache/eden/mux/control.sock")
        );
        assert_eq!(
            cache_path_in("/Users/me", "layout.json"),
            PathBuf::from("/Users/me/.cache/eden/layout.json")
        );
    }

    #[test]
    fn home_abbreviation_only_matches_path_boundary() {
        assert_eq!(abbreviate_home("/Users/me", "/Users/me"), "~");
        assert_eq!(abbreviate_home("/Users/me/x", "/Users/me"), "~/x");
        assert_eq!(abbreviate_home("/Users/meow", "/Users/me"), "/Users/meow");
        assert_eq!(abbreviate_home("/tmp", ""), "/tmp");
    }
}
