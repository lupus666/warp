use super::*;

#[test]
fn test_parse_posix_locale_chinese() {
    assert_eq!(parse_posix_locale("zh_CN.UTF-8"), Some("zh-CN".into()));
    assert_eq!(parse_posix_locale("zh_TW.UTF-8"), Some("zh-TW".into()));
    assert_eq!(parse_posix_locale("zh_CN"), Some("zh-CN".into()));
}

#[test]
fn test_parse_posix_locale_japanese() {
    assert_eq!(parse_posix_locale("ja_JP.UTF-8"), Some("ja-JP".into()));
    assert_eq!(parse_posix_locale("ja_JP.EUC-JP"), Some("ja-JP".into()));
}

#[test]
fn test_parse_posix_locale_korean() {
    assert_eq!(parse_posix_locale("ko_KR.UTF-8"), Some("ko-KR".into()));
    assert_eq!(parse_posix_locale("ko_KR"), Some("ko-KR".into()));
}

#[test]
fn test_parse_posix_locale_english() {
    assert_eq!(parse_posix_locale("en_US.UTF-8"), Some("en-US".into()));
    assert_eq!(parse_posix_locale("en_GB.UTF-8"), Some("en-GB".into()));
}

#[test]
fn test_parse_posix_locale_with_modifier() {
    assert_eq!(parse_posix_locale("sr_RS@latin"), Some("sr-RS".into()));
    assert_eq!(
        parse_posix_locale("zh_CN.UTF-8@pinyin"),
        Some("zh-CN".into())
    );
}

#[test]
fn test_parse_posix_locale_invalid() {
    assert_eq!(parse_posix_locale("C"), None);
    assert_eq!(parse_posix_locale("POSIX"), None);
    assert_eq!(parse_posix_locale(""), None);
}

#[test]
fn test_parse_posix_locale_simple() {
    // Some systems use just the language code
    assert_eq!(parse_posix_locale("zh"), Some("zh".into()));
    assert_eq!(parse_posix_locale("en"), Some("en".into()));
}
